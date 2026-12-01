use super::dependency_normalizer::{
    MAX_DEPENDENCY_PROGRAMLET_BINDINGS, MAX_DEPENDENCY_PROGRAMLET_IDENTITIES,
    MAX_DEPENDENCY_PROGRAMLET_NODES, is_supported_local_action,
};
use super::*;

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
    pub edge_matrix: [u8; MAX_DEPENDENCY_PROGRAMLET_NODES * MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub pending: [u32; MAX_DEPENDENCY_PROGRAMLET_NODES],
    pub scheduled: [bool; MAX_DEPENDENCY_PROGRAMLET_NODES],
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
        edge_matrix: [0; MAX_DEPENDENCY_PROGRAMLET_NODES * MAX_DEPENDENCY_PROGRAMLET_NODES],
        pending: [0; MAX_DEPENDENCY_PROGRAMLET_NODES],
        scheduled: [false; MAX_DEPENDENCY_PROGRAMLET_NODES],
    };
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
        let parse_error = parse_sentence(&tokens, &mut sentence);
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
    if shape.node_count == 0 || shape.node_count as u32 > step_budget {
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
        &[],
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

    let mut wave = 0usize;
    while wave < wave_count {
        let start = scratch.wave_offsets[wave] as usize;
        let end = scratch.wave_offsets[wave + 1] as usize;
        let mut position = start;
        while position < end {
            let node_index = scratch.order[position] as usize;
            let sentence_start = sentence_start_for_ordinal(
                words,
                base_codelet,
                codelet_count,
                routine_start,
                routine_end,
                node_index,
            )?;
            if !execute_local_action(
                words,
                base_codelet,
                codelet_count,
                sentence_start,
                names,
                frames,
                frame_index,
            )? {
                return Ok(None);
            }
            position += 1;
        }
        wave += 1;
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

fn execute_local_action(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    sentence_start: usize,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    frame_index: usize,
) -> Result<bool, u32> {
    let (token_count, _) = collect_sentence_at(
        words,
        base_codelet + codelet_count,
        base_codelet,
        codelet_count,
        sentence_start,
    )?;
    let sentence_view = SentenceView::new(words, base_codelet + sentence_start, token_count);
    let mut sentence = ParsedSentence::empty();
    let parse_error = parse_sentence(&sentence_view, &mut sentence);
    if parse_error != 0 {
        return Err(parse_error);
    }
    if sentence.verb_length != 1 {
        return Ok(false);
    }
    let verb = sentence_at!(sentence_view, sentence.verb_start);
    if verb == BOOLEAN_VERB {
        if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index) {
            return Err(ERROR_MALFORMED);
        }
        let arguments = array_at!(frames.arguments, frame_index);
        let slots =
            frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
        apply_programlet_boolean_action(&sentence, &sentence_view, names, &arguments, slots)?;
    } else {
        apply_programlet_number_action(&sentence, &sentence_view, names, frames, frame_index)?;
    }
    Ok(true)
}
