use super::*;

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
    nodes: &mut [DependencyNode],
    identities: &mut [VersionedBinding],
    initially_fulfilled: &mut [u32],
    versions: &mut [u32],
    order: &mut [u32],
    wave_offsets: &mut [u32],
    edge_matrix: &mut [u8],
    pending: &mut [u32],
    scheduled: &mut [bool],
) -> Result<Option<DependencyGraphShape>, u32> {
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH || step_budget == 0 {
        return Err(if step_budget == 0 {
            ERROR_STEP_BUDGET
        } else {
            ERROR_MALFORMED
        });
    }
    let mut bindings = [NamedDependencyBinding::default();
        MAX_PROGRAMLET_LOCAL_SLOTS + MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS + MAX_PROGRAMLET_ARGUMENTS];
    let binding_count =
        collect_programlet_dependency_bindings(frames, frame_index, frame_depth, &mut bindings)?;
    let Some(shape) = normalize_programlet_dependency_nodes(
        words,
        base_codelet,
        codelet_count,
        routine_start,
        routine_end,
        frame_depth,
        names,
        &bindings[..binding_count],
        nodes,
        identities,
        initially_fulfilled,
        versions,
    )?
    else {
        return Ok(None);
    };
    if shape.node_count == 0 || shape.node_count as u32 > step_budget {
        return Ok(None);
    }
    if nodes[..shape.node_count].iter().any(|node| node.opaque) {
        return Ok(None);
    }
    let wave_count = match build_dependency_waves(
        &nodes[..shape.node_count],
        &identities[..shape.identity_count],
        &[],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        order,
        wave_offsets,
        edge_matrix,
        pending,
        scheduled,
    ) {
        Ok(waves) => waves,
        Err(ERROR_MALFORMED | ERROR_FRAME_CAPACITY) => return Ok(None),
        Err(error) => return Err(error),
    };

    let mut wave = 0usize;
    while wave < wave_count {
        let start = wave_offsets[wave] as usize;
        let end = wave_offsets[wave + 1] as usize;
        let mut position = start;
        while position < end {
            let node_index = order[position] as usize;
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
