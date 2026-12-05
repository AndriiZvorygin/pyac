use super::*;

#[path = "programlet_execute/conditional.rs"]
mod conditional;
use conditional::{ConditionalSelection, select_conditional_sentence};

#[path = "programlet_execute/entry.rs"]
mod entry;
use super::dependency_execution::{
    DependencyActionExecutor, DependencyExecutionScratch, execute_scheduled_local_actions,
    execute_scheduled_local_actions_with_executor, supported_local_action_prefix_end,
};
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage;
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage;
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration;
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor;
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch;
pub use entry::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors;
pub use entry::plan_parallel_programlet_loop;
use entry::{MoodClass, mood_class};

fn execute_numeric_programlet_at_with_directory_view(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    directory_entry_count: usize,
    directory_signature_used: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    loop_iteration: Option<u32>,
    mut dependency_scratch: Option<&mut DependencyExecutionScratch>,
    mut dependency_executor: Option<&mut dyn DependencyActionExecutor>,
    mut lane_executor: Option<&mut dyn ProgramletLaneExecutor>,
) -> CoreResult {
    let mut symbol_used = match initialize_numeric_programlet(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        symbol_words,
        frames,
        routine_directory_words,
        directory_offset,
        directory_entry_count,
        directory_signature_used,
        &*working_storage,
        storage,
        loop_iteration,
    ) {
        Ok(used) => used,
        Err(error) => return CoreResult::failure(error, 0),
    };
    let initial_frame = array_at!(frames.controls, 0);
    if initial_frame.loop_active != 0 && initial_frame.loop_remaining == 0 {
        let initial_arguments = array_at!(frames.arguments, 0);
        let output = argument_value(initial_arguments, ACCUSATIVE);
        let (value, kind) = if output.kind != 0 {
            if !number_kind_matches(initial_frame.expected_kind, output.kind) {
                return CoreResult::failure(ERROR_UNSUPPORTED_PROGRAM, 0);
            }
            (output.bits, output.kind)
        } else if initial_frame.expected_kind == VALUE_BOOLEAN {
            (0, VALUE_BOOLEAN)
        } else {
            (0, VALUE_UNSIGNED)
        };
        return CoreResult::scalar(kind, value, 0, codelet_count as u32);
    }

    let mut depth = 1usize;
    let mut steps = 0u32;
    let mut fe_layout_checked = [false; MAX_PROGRAMLET_CALL_DEPTH];
    let mut fe_layout_valid = [false; MAX_PROGRAMLET_CALL_DEPTH];
    let mut fe_layout_start = [0u32; MAX_PROGRAMLET_CALL_DEPTH];
    let mut fe_layout_end = [0u32; MAX_PROGRAMLET_CALL_DEPTH];
    while depth > 0 {
        if steps >= step_budget {
            return CoreResult::failure(ERROR_STEP_BUDGET, steps);
        }
        let frame_index = depth - 1;
        let mut frame = array_at!(frames.controls, frame_index);
        let pc = frame.program_counter as usize;
        if pc >= frame.routine_end as usize {
            return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
        }
        let routine_has_v1_return = if frame.state == 1 && dependency_scratch.is_some() {
            let routine_start = frame.routine_start;
            let routine_end = frame.routine_end;
            let layout_valid = if !fe_layout_checked[frame_index]
                || fe_layout_start[frame_index] != routine_start
                || fe_layout_end[frame_index] != routine_end
            {
                fe_layout_start[frame_index] = routine_start;
                fe_layout_end[frame_index] = routine_end;
                match super::programlet_effects::validate_v1_terminal_fe_layout(
                    words,
                    base_codelet,
                    codelet_count,
                    routine_start as usize,
                    routine_end as usize,
                ) {
                    Ok(()) => fe_layout_valid[frame_index] = true,
                    Err(error) => return CoreResult::failure(error, steps),
                }
                fe_layout_checked[frame_index] = true;
                fe_layout_valid[frame_index]
            } else {
                fe_layout_valid[frame_index]
            };
            layout_valid
        } else {
            false
        };
        if frame.state == 1
            && routine_has_v1_return
            && let Some(scratch) = dependency_scratch.as_mut()
        {
            let prefix_end = match supported_local_action_prefix_end(
                words,
                base_codelet,
                codelet_count,
                pc,
                frame.routine_end as usize,
            ) {
                Ok(end) => end,
                Err(error) => return CoreResult::failure(error, steps),
            };
            if prefix_end > pc {
                let scheduled = if let Some(executor) = dependency_executor.as_deref_mut() {
                    execute_scheduled_local_actions_with_executor(
                        words,
                        base_codelet,
                        codelet_count,
                        pc,
                        prefix_end,
                        frame_index as u32,
                        frame_index,
                        step_budget.saturating_sub(steps),
                        symbol_words,
                        frames,
                        scratch,
                        executor,
                    )
                } else {
                    execute_scheduled_local_actions(
                        words,
                        base_codelet,
                        codelet_count,
                        pc,
                        prefix_end,
                        frame_index as u32,
                        frame_index,
                        step_budget.saturating_sub(steps),
                        symbol_words,
                        frames,
                        scratch,
                    )
                };
                match scheduled {
                    Ok(Some(shape)) => {
                        steps = steps.saturating_add(shape.step_count);
                        frame.program_counter = prefix_end as u32;
                        frame.action_started = 1;
                        array_put!(&mut frames.controls, frame_index, frame);
                        continue;
                    }
                    Ok(None) => {}
                    Err(error) => return CoreResult::failure(error, steps),
                }
            }
        }
        let (token_count, next_codelet) = match collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            pc,
        ) {
            Ok(group) => group,
            Err(error) => return CoreResult::failure(error, steps),
        };
        let sentence_view = SentenceView::new(words, base_codelet + pc, token_count);
        frame.program_counter = next_codelet as u32;
        let sentence = if contains_marked_token(&sentence_view, CONDITIONAL) {
            match select_conditional_sentence(
                &sentence_view,
                frames,
                &mut frame,
                frame_index,
                symbol_words,
                &mut steps,
                step_budget,
            ) {
                ConditionalSelection::Selected(action) => action,
                ConditionalSelection::Skip => {
                    array_put!(&mut frames.controls, frame_index, frame);
                    continue;
                }
                ConditionalSelection::Failed(error) => {
                    return CoreResult::failure(error, steps);
                }
            }
        } else {
            let mut sentence = ParsedSentence::empty();
            let parse_error = parse_sentence(&sentence_view, &mut sentence);
            if parse_error != 0 {
                return CoreResult::failure(parse_error, steps);
            }
            steps += 1;
            sentence
        };

        match (frame.state, mood_class(sentence.mood)) {
            (1, MoodClass::Static) => {
                if is_programlet_vector_declaration(&sentence, &sentence_view) {
                    let (_, length) = match mutable_vector_declaration(
                        words,
                        base_codelet + pc,
                        next_codelet - pc,
                    ) {
                        Ok(declaration) => declaration,
                        Err(error) => return CoreResult::failure(error, steps),
                    };
                    let mut vector_slots = array_at!(frames.vector_slots, frame_index);
                    if let Err(error) = declare_programlet_vector_local(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &mut symbol_used,
                        &mut vector_slots,
                        &mut frames.vector_values,
                        frame_index,
                        length,
                        working_storage,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                    array_put!(&mut frames.vector_slots, frame_index, vector_slots);
                } else if sentence.verb_length == 1
                    && matches!(
                        sentence_at!(sentence_view, sentence.verb_start),
                        NUMBER_VERB | BOOLEAN_VERB
                    )
                {
                    let arguments = array_at!(frames.arguments, frame_index);
                    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &frames.slots,
                        frame_index,
                    ) {
                        return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
                    }
                    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &mut frames.slots,
                        frame_index,
                    );
                    if let Err(error) = declare_programlet_local(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &mut symbol_used,
                        &mut frame,
                        &arguments,
                        slots,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else {
                    return CoreResult::failure(ERROR_UNSUPPORTED_PROGRAM, steps);
                }
            }
            (1, MoodClass::Execute) => {
                if is_programlet_composition_action(&sentence, &sentence_view) {
                    frame.action_started = 1;
                    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &frames.slots,
                        frame_index,
                    ) {
                        return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
                    }
                    let arguments = array_at!(frames.arguments, frame_index);
                    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &mut frames.slots,
                        frame_index,
                    );
                    let vector_slots = array_at!(frames.vector_slots, frame_index);
                    if let Err(error) = apply_programlet_composition_action(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &mut symbol_used,
                        &arguments,
                        frame_index,
                        slots,
                        &vector_slots,
                        &mut frames.vector_values,
                        working_storage,
                        storage,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else if is_programlet_vector_select(
                    &sentence,
                    &sentence_view,
                    symbol_words,
                    &array_at!(frames.arguments, frame_index),
                    &array_at!(frames.vector_slots, frame_index),
                ) {
                    frame.action_started = 1;
                    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &frames.slots,
                        frame_index,
                    ) {
                        return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
                    }
                    let arguments = array_at!(frames.arguments, frame_index);
                    let vector_slots = array_at!(frames.vector_slots, frame_index);
                    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &mut frames.slots,
                        frame_index,
                    );
                    if let Err(error) = apply_programlet_vector_select(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &mut symbol_used,
                        &arguments,
                        frame_index,
                        slots,
                        &vector_slots,
                        &frames.vector_values,
                        &*working_storage,
                        storage,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else if is_programlet_embedding_lookup(
                    words,
                    base_codelet + pc,
                    next_codelet - pc,
                ) {
                    frame.action_started = 1;
                    let vector_slots = array_at!(frames.vector_slots, frame_index);
                    if let Err(error) = apply_programlet_embedding_lookup(
                        words,
                        base_codelet + pc,
                        next_codelet - pc,
                        &sentence_view,
                        storage,
                        symbol_words,
                        &vector_slots,
                        &mut frames.vector_values,
                        frame_index,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else if is_programlet_vector_action(
                    &sentence,
                    &sentence_view,
                    symbol_words,
                    &array_at!(frames.arguments, frame_index),
                    &array_at!(frames.vector_slots, frame_index),
                ) {
                    frame.action_started = 1;
                    let arguments = array_at!(frames.arguments, frame_index);
                    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &frames.slots,
                        frame_index,
                    ) {
                        return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
                    }
                    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &mut frames.slots,
                        frame_index,
                    );
                    let mut vector_slots = array_at!(frames.vector_slots, frame_index);
                    if let Err(error) = apply_programlet_vector_action(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &mut symbol_used,
                        &arguments,
                        frame_index,
                        slots,
                        &mut vector_slots,
                        &mut frames.vector_values,
                        working_storage,
                        storage,
                        lane_executor
                            .as_mut()
                            .map(|executor| &mut **executor as &mut dyn ProgramletLaneExecutor),
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                    array_put!(&mut frames.vector_slots, frame_index, vector_slots);
                } else if sentence.verb_length == 1
                    && matches!(
                        sentence_at!(sentence_view, sentence.verb_start),
                        PLUS | SUBTRACT | MULTIPLY | DIVIDE | EXPONENTIAL | XOR | REMAINS | INVERT
                    )
                {
                    frame.action_started = 1;
                    if let Err(error) = apply_programlet_number_action(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        frames,
                        frame_index,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else if sentence.verb_length == 1
                    && sentence_at!(sentence_view, sentence.verb_start) == BOOLEAN_VERB
                {
                    frame.action_started = 1;
                    let arguments = array_at!(frames.arguments, frame_index);
                    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &frames.slots,
                        frame_index,
                    ) {
                        return CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps);
                    }
                    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(
                        &mut frames.slots,
                        frame_index,
                    );
                    if let Err(error) = apply_programlet_boolean_action(
                        &sentence,
                        &sentence_view,
                        symbol_words,
                        &arguments,
                        slots,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                } else {
                    array_put!(&mut frames.controls, frame_index, frame);
                    if let Err(error) = execute_programlet_call(
                        &sentence,
                        words,
                        base_codelet,
                        codelet_count,
                        &sentence_view,
                        symbol_words,
                        routine_directory_words,
                        directory_offset,
                        directory_entry_count,
                        directory_signature_used,
                        &mut symbol_used,
                        &*working_storage,
                        storage,
                        frames,
                        frame_index,
                        &mut depth,
                    ) {
                        return CoreResult::failure(error, steps);
                    }
                    continue;
                }
            }
            (1, MoodClass::Return) => {
                array_put!(&mut frames.controls, frame_index, frame);
                if let Err(error) = execute_programlet_return(
                    &sentence,
                    words,
                    base_codelet,
                    codelet_count,
                    next_codelet,
                    &sentence_view,
                    symbol_words,
                    &*working_storage,
                    storage,
                    frames,
                    frame_index,
                ) {
                    return CoreResult::failure(error, steps);
                }
                continue;
            }
            (2, MoodClass::Close) => {
                array_put!(&mut frames.controls, frame_index, frame);
                let mut result = CoreResult::empty();
                let close_status = close_programlet_paragraph(
                    &sentence,
                    symbol_words,
                    working_storage,
                    frames,
                    frame_index,
                    &mut depth,
                    codelet_count,
                    &mut result,
                );
                if close_status == PROGRAMLET_EXECUTION_COMPLETE {
                    return result;
                }
                if close_status != 0 {
                    return CoreResult::failure(close_status, steps);
                }
                continue;
            }
            _ => return CoreResult::failure(ERROR_UNSUPPORTED_PROGRAM, steps),
        }
        array_put!(&mut frames.controls, frame_index, frame);
    }
    CoreResult::failure(ERROR_MALFORMED_PROGRAM, steps)
}
