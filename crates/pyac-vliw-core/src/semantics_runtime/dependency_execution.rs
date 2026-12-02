use super::dependency_normalizer::{
    MAX_DEPENDENCY_PROGRAMLET_BINDINGS, MAX_DEPENDENCY_PROGRAMLET_IDENTITIES,
    MAX_DEPENDENCY_PROGRAMLET_NODES, is_supported_local_action,
};
use super::programlet_actions::{
    PROGRAMLET_DEPENDENCY_ACTION_VECTOR, programlet_vector_dependency_is_inline,
    programlet_vector_slot_at,
};
use super::programlet_vector_values::write_local_vector_values;
use super::*;

/// Executes captured dependency actions. Synchronous workers receive a whole
/// ready wave and return its results together. Pipelined workers may opt into
/// bounded submissions and report each node completion independently; the
/// interpreter commits each successful node before releasing its successors.
pub trait DependencyActionExecutor {
    fn execute_wave(
        &mut self,
        actions: &[ProgramletDependencyAction],
        results: &mut [ProgramletDependencyActionResult],
    ) -> Result<(), u32>;

    /// Maximum number of actions this worker can keep in flight. A positive
    /// value selects completion-driven scheduling; zero keeps the synchronous
    /// ready-wave path.
    fn max_in_flight(&self) -> usize {
        0
    }

    /// Submit one captured action. Implementations with a positive
    /// `max_in_flight` copy the action before returning.
    fn submit_action(
        &mut self,
        _node_index: u32,
        _action: ProgramletDependencyAction,
    ) -> Result<(), u32> {
        Err(ERROR_UNSUPPORTED)
    }

    /// Wait for any one submitted action and return its node id and result.
    fn wait_completion(&mut self, _completion: &mut DependencyActionCompletion) -> Result<(), u32> {
        Err(ERROR_UNSUPPORTED)
    }

    /// Stop or drain submitted actions after a scheduling or semantic error.
    fn cancel_pending(&mut self) {}

    /// Report the normalized graph's static topological depth for worker
    /// diagnostics. Completion-driven execution may use fewer host barriers.
    fn record_dependency_waves(&mut self, _wave_count: usize) {}
}

/// Completion record returned by a pipelined dependency worker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DependencyActionCompletion {
    pub node_index: u32,
    pub result: ProgramletDependencyActionResult,
}

impl DependencyActionCompletion {
    pub const EMPTY: Self = Self {
        node_index: 0,
        result: ProgramletDependencyActionResult::EMPTY,
    };
}

/// Deterministic CPU reference executor used by the ordinary interpreter and
/// by sequential-equivalence tests.
pub struct SequentialDependencyActionExecutor;

impl DependencyActionExecutor for SequentialDependencyActionExecutor {
    fn execute_wave(
        &mut self,
        actions: &[ProgramletDependencyAction],
        results: &mut [ProgramletDependencyActionResult],
    ) -> Result<(), u32> {
        if actions.len() != results.len() {
            return Err(ERROR_MALFORMED);
        }
        for (action, result) in actions.iter().zip(results.iter_mut()) {
            *result = evaluate_programlet_dependency_action(*action);
        }
        Ok(())
    }
}

/// Fixed caller-owned buffers for dependency normalization and scheduling.
/// CUDA stores one instance beside each invocation frame so the interpreter
/// keeps its device stack bounded. The host can use the same layout in tests
/// and opt-in execution entry points.
pub struct DependencyExecutionScratch {
    pub bindings: [NamedDependencyBinding; MAX_DEPENDENCY_PROGRAMLET_BINDINGS],
    pub nodes: [DependencyNode; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub identities: [VersionedBinding; MAX_DEPENDENCY_PROGRAMLET_IDENTITIES],
    pub initially_fulfilled: [u32; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1],
    pub versions: [u32; MAX_DEPENDENCY_PROGRAMLET_BINDINGS],
    pub order: [u32; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub wave_offsets: [u32; MAX_DEPENDENCY_PROGRAMLET_NODES + 1],
    /// Transient queue output for the wave currently being dispatched. The
    /// validated topological `order` remains available for diagnostics.
    pub ready: [u32; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub edge_matrix: [u8; MAX_DEPENDENCY_PROGRAMLET_NODES * MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub pending: [u32; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub scheduled: [bool; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub completed: [bool; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub actions: [ProgramletDependencyAction; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub results: [ProgramletDependencyActionResult; MAX_DEPENDENCY_PROGRAMLET_NODES],
}

impl DependencyExecutionScratch {
    pub const EMPTY: Self = Self {
        bindings: [NamedDependencyBinding::EMPTY; MAX_DEPENDENCY_PROGRAMLET_BINDINGS],
        nodes: [DependencyNode::EMPTY; MAX_DEPENDENCY_PROGRAMLET_NODES],
        identities: [VersionedBinding {
            binding: BindingIdentity {
                frame_depth: 0,
                storage_kind: 0,
                slot_index: 0,
            },
            version: 0,
        }; MAX_DEPENDENCY_PROGRAMLET_IDENTITIES],
        initially_fulfilled: [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1],
        versions: [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS],
        order: [0; MAX_DEPENDENCY_PROGRAMLET_NODES],
        wave_offsets: [0; MAX_DEPENDENCY_PROGRAMLET_NODES + 1],
        ready: [0; MAX_DEPENDENCY_PROGRAMLET_NODES],
        edge_matrix: [0; MAX_DEPENDENCY_PROGRAMLET_NODES * MAX_DEPENDENCY_PROGRAMLET_NODES],
        pending: [0; MAX_DEPENDENCY_PROGRAMLET_NODES],
        scheduled: [false; MAX_DEPENDENCY_PROGRAMLET_NODES],
        completed: [false; MAX_DEPENDENCY_PROGRAMLET_NODES],
        actions: [ProgramletDependencyAction::EMPTY; MAX_DEPENDENCY_PROGRAMLET_NODES],
        results: [ProgramletDependencyActionResult::EMPTY; MAX_DEPENDENCY_PROGRAMLET_NODES],
    };
}

/// Cheap syntax-only prefilter for host/device wave offload. It never claims a
/// region is executable by itself; runtime bindings and cases are still
/// validated by the normalizer before any action is dispatched.
pub fn has_dependency_action_run(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
) -> bool {
    if base_codelet > words.len() / CODELET_WORDS
        || codelet_count > words.len() / CODELET_WORDS - base_codelet
    {
        return false;
    }
    let mut cursor = 0usize;
    let mut consecutive = 0usize;
    while cursor < codelet_count {
        let Ok((token_count, next_codelet)) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        ) else {
            return false;
        };
        if next_codelet <= cursor || next_codelet > codelet_count {
            return false;
        }
        let tokens = SentenceView::new(words, base_codelet + cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        if parse_programlet_dependency_sentence(&tokens, &mut sentence) != 0 {
            return false;
        }
        if sentence.mood == DEONTIC && is_supported_local_action(&sentence, &tokens) {
            consecutive += 1;
            if consecutive >= 2 {
                return true;
            }
        } else {
            consecutive = 0;
        }
        cursor = next_codelet;
    }
    false
}

/// Find the maximal leading run of at least two supported local scalar or
/// inline-vector actions. The ordinary interpreter retains all other sentences.
pub(super) fn supported_local_action_prefix_end(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    start: usize,
    end: usize,
) -> Result<usize, u32> {
    let mut cursor = start;
    let mut count = 0usize;
    while cursor < end {
        let (token_count, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        )?;
        if next_codelet > end {
            return Err(ERROR_MALFORMED);
        }
        let tokens = SentenceView::new(words, base_codelet + cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        let parse_error = parse_programlet_dependency_sentence(&tokens, &mut sentence);
        if parse_error != 0 {
            return Err(parse_error);
        }
        if sentence.mood != DEONTIC || !is_supported_local_action(&sentence, &tokens) {
            break;
        }
        count += 1;
        cursor = next_codelet;
    }
    Ok(if count >= 2 { cursor } else { start })
}

/// Execute a bounded scalar or inline-vector action region in dependency-wave
/// order. The caller owns planner buffers so host and device integrations can
/// choose their scratch placement. Unsupported effects return `Ok(None)` and
/// leave the frame unchanged for the interpreter to handle.
#[allow(clippy::too_many_arguments)]
pub fn execute_scheduled_local_actions(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
    frame_depth: u32,
    frame_index: usize,
    step_budget: u32,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    scratch: &mut DependencyExecutionScratch,
) -> Result<Option<DependencyGraphShape>, u32> {
    let mut executor = SequentialDependencyActionExecutor;
    execute_scheduled_local_actions_with_executor(
        words,
        base_codelet,
        codelet_count,
        routine_start,
        routine_end,
        frame_depth,
        frame_index,
        step_budget,
        names,
        frames,
        scratch,
        &mut executor,
    )
}

/// Schedule a bounded scalar or inline-vector action region through the
/// caller's worker. A synchronous worker receives ready waves; a pipelined
/// worker can keep actions in flight and release successors as each completes.
#[allow(clippy::too_many_arguments)]
pub fn execute_scheduled_local_actions_with_executor(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
    frame_depth: u32,
    frame_index: usize,
    step_budget: u32,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    scratch: &mut DependencyExecutionScratch,
    executor: &mut (impl DependencyActionExecutor + ?Sized),
) -> Result<Option<DependencyGraphShape>, u32> {
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH || step_budget == 0 {
        return Err(if step_budget == 0 {
            ERROR_STEP_BUDGET
        } else {
            ERROR_MALFORMED
        });
    }
    let binding_count = collect_programlet_dependency_bindings(
        frames,
        frame_index,
        frame_depth,
        &mut scratch.bindings,
    )?;
    let Some(shape) = normalize_programlet_dependency_nodes(
        words,
        base_codelet,
        codelet_count,
        routine_start,
        routine_end,
        frame_depth,
        names,
        &scratch.bindings[..binding_count],
        &mut scratch.nodes,
        &mut scratch.identities,
        &mut scratch.initially_fulfilled,
        &mut scratch.versions,
    )?
    else {
        return Ok(None);
    };
    if shape.node_count == 0 || shape.step_count > step_budget {
        return Ok(None);
    }
    if scratch.nodes[..shape.node_count]
        .iter()
        .any(|node| node.opaque)
    {
        return Ok(None);
    }
    let mut vector_preflight_index = 0usize;
    let mut vector_node_count = 0usize;
    let mut vector_nodes = [false; MAX_DEPENDENCY_PROGRAMLET_NODES];
    while vector_preflight_index < shape.node_count {
        let sentence_start = sentence_start_for_ordinal(
            words,
            base_codelet,
            codelet_count,
            routine_start,
            routine_end,
            vector_preflight_index,
        )?;
        let (token_count, _) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            sentence_start,
        )?;
        let tokens = SentenceView::new(words, base_codelet + sentence_start, token_count);
        let mut sentence = ParsedSentence::empty();
        let parse_error = parse_programlet_dependency_sentence(&tokens, &mut sentence);
        if parse_error != 0 {
            return Err(parse_error);
        }
        let is_vector_action = sentence.field(DESTINATION).is_some_and(|destination| {
            let mut name = NameSpan::EMPTY;
            let mut kind = 0;
            typed_name_span(&tokens, destination, &mut name, &mut kind) == 0
                && kind == VALUE_VECTOR_FLOAT
        });
        if is_vector_action {
            if !programlet_vector_dependency_is_inline(
                &sentence,
                &tokens,
                names,
                frames,
                frame_index,
            ) {
                return Ok(None);
            }
            vector_nodes[vector_preflight_index] = true;
            vector_node_count += 1;
        }
        vector_preflight_index += 1;
    }
    if vector_node_count != 0
        && (vector_node_count < 2
            || !vector_actions_have_distinct_destinations(
                &scratch.nodes[..shape.node_count],
                &scratch.identities[..shape.identity_count],
                &vector_nodes[..shape.node_count],
            ))
    {
        return Ok(None);
    }
    let wave_count = match build_dependency_waves(
        &scratch.nodes[..shape.node_count],
        &scratch.identities[..shape.identity_count],
        &scratch.initially_fulfilled[..shape.initially_fulfilled_count],
        &scratch.initially_fulfilled[..shape.initially_fulfilled_count],
        &mut scratch.order,
        &mut scratch.wave_offsets,
        &mut scratch.edge_matrix,
        &mut scratch.pending,
        &mut scratch.scheduled,
    ) {
        Ok(waves) => waves,
        Err(ERROR_MALFORMED | ERROR_FRAME_CAPACITY) => return Ok(None),
        Err(error) => return Err(error),
    };
    if wave_count == 0 {
        return Ok(None);
    }
    executor.record_dependency_waves(wave_count);

    // Validate the complete graph above before mutating the frame. Dispatch
    // then advances the ready queue one successful wave at a time.
    initialize_dependency_ready_queue(
        shape.node_count,
        &scratch.edge_matrix,
        &mut scratch.pending,
        &mut scratch.scheduled,
    )?;
    scratch.completed[..shape.node_count].fill(false);
    let max_in_flight = executor.max_in_flight().min(shape.node_count);
    if max_in_flight != 0 {
        let result = execute_pipelined_local_actions(
            words,
            base_codelet,
            codelet_count,
            routine_start,
            routine_end,
            frame_index,
            names,
            frames,
            scratch,
            executor,
            max_in_flight,
            shape.node_count,
        );
        if let Err(error) = result {
            executor.cancel_pending();
            return Err(error);
        }
        let mut frame = array_at!(frames.controls, frame_index);
        frame.action_started = 1;
        array_put!(&mut frames.controls, frame_index, frame);
        return Ok(Some(shape));
    }
    let mut completed_nodes = 0usize;
    while completed_nodes < shape.node_count {
        let ready_count = take_dependency_ready_wave(
            shape.node_count,
            &scratch.pending,
            &mut scratch.scheduled,
            &mut scratch.ready,
        )?;
        if ready_count == 0 {
            return Err(ERROR_MALFORMED);
        }
        let mut position = 0usize;
        while position < ready_count {
            let node_index = scratch.ready[position] as usize;
            let sentence_start = sentence_start_for_ordinal(
                words,
                base_codelet,
                codelet_count,
                routine_start,
                routine_end,
                node_index,
            )?;
            let (token_count, _) = collect_sentence_at(
                words,
                base_codelet + codelet_count,
                base_codelet,
                codelet_count,
                sentence_start,
            )?;
            let sentence_view =
                SentenceView::new(words, base_codelet + sentence_start, token_count);
            let mut sentence = ParsedSentence::empty();
            let parse_error = parse_programlet_dependency_sentence(&sentence_view, &mut sentence);
            if parse_error != 0 {
                return Err(parse_error);
            }
            scratch.actions[position] = prepare_programlet_dependency_action(
                &sentence,
                &sentence_view,
                names,
                frames,
                frame_index,
            )?;
            position += 1;
        }
        let wave_actions = &scratch.actions[..ready_count];
        let wave_results = &mut scratch.results[..ready_count];
        executor.execute_wave(wave_actions, wave_results)?;
        if let Some(error) = wave_results.iter().find(|result| result.error != 0) {
            return Err(error.error);
        }
        if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index) {
            return Err(ERROR_MALFORMED);
        }
        for (action, result) in wave_actions.iter().zip(wave_results.iter()) {
            validate_dependency_action_result(action, result, frames, frame_index)?;
        }
        for (action, result) in wave_actions.iter().zip(wave_results.iter()) {
            commit_dependency_action_result(action, result, frames, frame_index)?;
        }
        position = 0;
        while position < ready_count {
            complete_dependency_node(
                shape.node_count,
                &scratch.edge_matrix,
                &mut scratch.pending,
                &scratch.scheduled,
                &mut scratch.completed,
                scratch.ready[position],
            )?;
            position += 1;
        }
        completed_nodes += ready_count;
    }
    let mut frame = array_at!(frames.controls, frame_index);
    frame.action_started = 1;
    array_put!(&mut frames.controls, frame_index, frame);
    Ok(Some(shape))
}

#[allow(clippy::too_many_arguments)]
fn execute_pipelined_local_actions(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
    frame_index: usize,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    scratch: &mut DependencyExecutionScratch,
    executor: &mut (impl DependencyActionExecutor + ?Sized),
    max_in_flight: usize,
    node_count: usize,
) -> Result<(), u32> {
    let mut completed_nodes = 0usize;
    let mut in_flight = 0usize;
    while completed_nodes < node_count {
        while in_flight < max_in_flight {
            let Some(node_index) =
                take_dependency_ready_node(node_count, &scratch.pending, &mut scratch.scheduled)?
            else {
                break;
            };
            let node_index = node_index as usize;
            let sentence_start = sentence_start_for_ordinal(
                words,
                base_codelet,
                codelet_count,
                routine_start,
                routine_end,
                node_index,
            )?;
            let (token_count, _) = collect_sentence_at(
                words,
                base_codelet + codelet_count,
                base_codelet,
                codelet_count,
                sentence_start,
            )?;
            let sentence_view =
                SentenceView::new(words, base_codelet + sentence_start, token_count);
            let mut sentence = ParsedSentence::empty();
            let parse_error = parse_programlet_dependency_sentence(&sentence_view, &mut sentence);
            if parse_error != 0 {
                return Err(parse_error);
            }
            let action = prepare_programlet_dependency_action(
                &sentence,
                &sentence_view,
                names,
                frames,
                frame_index,
            )?;
            scratch.actions[node_index] = action;
            executor.submit_action(node_index as u32, action)?;
            in_flight += 1;
        }

        if in_flight == 0 {
            return Err(ERROR_MALFORMED);
        }
        let mut completion = DependencyActionCompletion::EMPTY;
        executor.wait_completion(&mut completion)?;
        let node_index = completion.node_index as usize;
        if node_index >= node_count
            || !scratch.scheduled[node_index]
            || scratch.completed[node_index]
        {
            return Err(ERROR_MALFORMED);
        }
        if completion.result.error != 0 {
            return Err(completion.result.error);
        }
        let action = scratch.actions[node_index];
        validate_dependency_action_result(&action, &completion.result, frames, frame_index)?;
        commit_dependency_action_result(&action, &completion.result, frames, frame_index)?;
        complete_dependency_node(
            node_count,
            &scratch.edge_matrix,
            &mut scratch.pending,
            &scratch.scheduled,
            &mut scratch.completed,
            node_index as u32,
        )?;
        completed_nodes += 1;
        in_flight -= 1;
    }
    Ok(())
}

fn validate_dependency_action_result(
    action: &ProgramletDependencyAction,
    result: &ProgramletDependencyActionResult,
    frames: &ProgramletStack,
    frame_index: usize,
) -> Result<(), u32> {
    if action.kind == PROGRAMLET_DEPENDENCY_ACTION_VECTOR {
        if frame_index >= MAX_PROGRAMLET_CALL_DEPTH {
            return Err(ERROR_MALFORMED);
        }
        let slot_index = action.target_slot as usize;
        if slot_index >= MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS {
            return Err(ERROR_MALFORMED);
        }
        let vector_slot_offset = frame_index * MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS + slot_index;
        let slot = programlet_vector_slot_at(frames, vector_slot_offset);
        if slot.storage_binding != 0
            || slot.value_kind != action.vector_kind
            || slot.length != action.vector_length
            || result.vector_kind != action.vector_kind
            || result.vector_length != action.vector_length
            || result.vector_length == 0
            || result.vector_length as usize > MAX_VECTOR_LANES
        {
            return Err(ERROR_UNSUPPORTED);
        }
        return Ok(());
    }
    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index)
        || action.target_slot as usize >= MAX_PROGRAMLET_LOCAL_SLOTS
    {
        return Err(ERROR_MALFORMED);
    }
    Ok(())
}

fn vector_actions_have_distinct_destinations(
    nodes: &[DependencyNode],
    identities: &[VersionedBinding],
    vector_nodes: &[bool],
) -> bool {
    if nodes.len() != vector_nodes.len() {
        return false;
    }
    let mut node_index = 0usize;
    while node_index < nodes.len() {
        if vector_nodes[node_index] {
            let node = nodes[node_index];
            if node.write_count != 1 {
                return false;
            }
            let identity_id = node.writes[0];
            let Some(identity) = identity_id
                .checked_sub(1)
                .and_then(|index| identities.get(index as usize))
            else {
                return false;
            };
            let mut previous = 0usize;
            while previous < node_index {
                if vector_nodes[previous] {
                    let prior = nodes[previous];
                    if prior.write_count != 1 {
                        return false;
                    }
                    let prior_id = prior.writes[0];
                    let Some(prior_identity) = prior_id
                        .checked_sub(1)
                        .and_then(|index| identities.get(index as usize))
                    else {
                        return false;
                    };
                    if prior_identity.binding == identity.binding {
                        return false;
                    }
                }
                previous += 1;
            }
        }
        node_index += 1;
    }
    true
}

fn commit_dependency_action_result(
    action: &ProgramletDependencyAction,
    result: &ProgramletDependencyActionResult,
    frames: &mut ProgramletStack,
    frame_index: usize,
) -> Result<(), u32> {
    if action.kind == PROGRAMLET_DEPENDENCY_ACTION_VECTOR {
        write_local_vector_values(
            &mut frames.vector_values,
            frame_index,
            action.target_slot as usize,
            &result.vector_values,
        );
        return Ok(());
    }
    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
    let mut slot = array_at!(*slots, action.target_slot as usize);
    slot.value = result.value;
    slot.value_kind = result.value_kind;
    array_put!(slots, action.target_slot as usize, slot);
    Ok(())
}

fn sentence_start_for_ordinal(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
    ordinal: usize,
) -> Result<usize, u32> {
    let mut cursor = routine_start;
    let mut index = 0usize;
    while cursor < routine_end {
        let (_, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        )?;
        if index == ordinal {
            return Ok(cursor);
        }
        cursor = next_codelet;
        index += 1;
    }
    Err(ERROR_MALFORMED)
}
