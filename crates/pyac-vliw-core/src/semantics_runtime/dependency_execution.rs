use super::dependency_normalizer::{
    MAX_DEPENDENCY_PROGRAMLET_BINDINGS, MAX_DEPENDENCY_PROGRAMLET_IDENTITIES,
    MAX_DEPENDENCY_PROGRAMLET_NODES, is_supported_local_action,
};
use super::*;

/// Evaluates every action from one already-claimed dependency wave. The
/// executor must not commit results into the caller's frame; the interpreter
/// commits the whole wave only after all results are available.
pub trait DependencyActionExecutor {
    fn execute_wave(
        &mut self,
        actions: &[ProgramletDependencyAction],
        results: &mut [ProgramletDependencyActionResult],
    ) -> Result<(), u32>;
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

/// Find the maximal leading run of at least two supported local scalar
/// actions. The ordinary interpreter retains control of every other sentence.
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

/// Execute a bounded scalar-action region in dependency-wave order. The caller
/// owns the planner buffers so host and device integrations can choose their
/// own scratch placement. Unsupported effects return `Ok(None)` and leave the
/// frame unchanged for the sequential interpreter to handle.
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

/// Schedule a bounded scalar-action region and hand each ready wave to the
/// caller's worker. Inputs are captured from the same pre-wave frame snapshot;
/// results are committed together after the worker returns.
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

    // Validate the complete graph above before mutating the frame. Dispatch
    // then advances the ready queue one successful wave at a time.
    initialize_dependency_ready_queue(
        shape.node_count,
        &scratch.edge_matrix,
        &mut scratch.pending,
        &mut scratch.scheduled,
    )?;
    scratch.completed[..shape.node_count].fill(false);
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
        let slots =
            frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
        for (action, result) in wave_actions.iter().zip(wave_results.iter()) {
            let slot_index = action.target_slot as usize;
            if slot_index >= MAX_PROGRAMLET_LOCAL_SLOTS {
                return Err(ERROR_MALFORMED);
            }
            let mut slot = array_at!(*slots, slot_index);
            slot.value = result.value;
            slot.value_kind = result.value_kind;
            array_put!(slots, slot_index, slot);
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
