//! Wide-storage matrix projection: the projection program, its storage
//! fixture, and the loop plans and aliasing gate over them.

use super::*;

const PROJECTION_INPUT_WORD: u32 = 0x4ac6;

fn append_projection_program(words: &mut std::vec::Vec<u32>, width: u32) {
    const INPUT: u32 = PROJECTION_INPUT_WORD;
    const WEIGHTS: u32 = 0x6844;
    let mut definition = std::vec![NAME_TYPE];
    definition.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[INPUT]));
    definition.push(SOURCE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHTS]));
    definition.push(INSTRUMENTAL);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, ANSWER_NAME, width);
    let dot = [
        NAME_TYPE,
        INPUT,
        ACCUSATIVE,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
        THIS_WORD,
        GENITIVE_CASE,
        FROM_INDEX,
        GENITIVE_CASE,
        NUMBER_TYPE,
        LOCATIVE,
        NAME_TYPE,
        WEIGHTS,
        INSTRUMENTAL,
        0x0d62,
        0x8944,
        DEONTIC,
    ];
    append_sentence(words, &dot, &[2, 5, 11, 14, 17]);
    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);
    let mut invocation = std::vec![
        NAME_TYPE,
        INPUT,
        SOURCE,
        NAME_TYPE,
        WEIGHTS,
        INSTRUMENTAL,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        width,
        TO_INDEX,
        FLOAT_CLASS,
        PLURAL_WIDTH,
        0x2ede,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
    ];
    invocation.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    invocation.push(DEONTIC);
    append_auto(words, &invocation);
}

fn projection_storage(
    width: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    const INPUT: u32 = PROJECTION_INPUT_WORD;
    const WEIGHTS: u32 = 0x6844;
    let mut payload = std::vec::Vec::new();
    for _ in 0..width + width * width {
        payload.push(1.0f32.to_bits());
    }
    let descriptors = [
        2,
        0,
        1,
        0,
        (width * 4) as u32,
        4,
        width as u32,
        FLOAT_CLASS,
        1,
        width as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        1,
        (width * 4) as u32,
        (width * width * 4) as u32,
        4,
        (width * width) as u32,
        FLOAT_CLASS,
        2,
        width as u32,
        width as u32,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    (descriptors.to_vec(), std::vec![INPUT, WEIGHTS], payload)
}

#[test]
fn programlet_loop_writes_each_wide_storage_matrix_projection_row() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    assert_eq!(storage.section_count(), 2);
    assert_eq!(storage.name_word(0), Some(PROJECTION_INPUT_WORD));
    assert_eq!(storage.name_word(1), Some(0x6844));
    assert_eq!(storage.descriptor(1, 5), Some((WIDTH * WIDTH) as u32));
    assert_eq!(storage.shape(1, 0), Some(WIDTH as u32));
    assert_eq!(storage.shape(1, 1), Some(WIDTH as u32));
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut payload,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(
            result.error,
            0,
            "{result:?}; frame={:?}; args={:?}; vectors={:?}",
            frames.controls[0],
            &frames.arguments[..MAX_PROGRAMLET_ARGUMENTS],
            &frames.vector_slots[..MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS]
        );
        assert_eq!(
            working.payload_words(),
            std::vec![(WIDTH as f32).to_bits(); WIDTH]
        );
        result
    };

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.values[1], WIDTH as u32);
}

#[test]
fn isolated_projection_loop_iterations_match_the_sequential_loop_result() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");

    let mut planning_payload = std::vec![0; payload_words];
    let planning_view = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut planning_payload,
    );
    assert_eq!(
        plan_parallel_programlet_loop(
            &words,
            0,
            codelet_count,
            &directory,
            0,
            &storage,
            &planning_view,
        ),
        Ok(Some(ProgramletLoopPlan {
            start_index: 0,
            end_index: WIDTH as u32,
            output_width: WIDTH as u32,
        }))
    );

    let mut sequential_payload = std::vec![0; payload_words];
    {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut sequential_payload,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(result.error, 0, "{result:?}");
    }

    let mut split_payload = std::vec![0; payload_words];
    for loop_iteration in 0..WIDTH as u32 {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut split_payload,
        );
        let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut working,
            &mut symbols,
            &mut frames,
            loop_iteration,
        );
        assert_eq!(result.error, 0, "iteration {loop_iteration}: {result:?}");
    }

    assert_eq!(split_payload, sequential_payload);
}

#[test]
fn parallel_projection_plan_rejects_a_read_that_aliases_its_output() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;

    let mut cursor = 0;
    let mut replaced = false;
    while cursor < codelet_count {
        let (token_count, next_codelet) =
            collect_sentence_at(&words, codelet_count, 0, codelet_count, cursor)
                .expect("well-formed fixture sentence");
        let view = SentenceView::new(&words, cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        if is_programlet_dot_product_store(&sentence, &view) {
            let input = sentence.field(ACCUSATIVE).expect("dot input");
            let word_index = view.word_index(input.start);
            words[word_index] = ANSWER_NAME;
            replaced = true;
            break;
        }
        cursor = next_codelet;
    }
    assert!(replaced, "projection action was found");

    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let working = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut payload,
    );

    assert_eq!(
        plan_parallel_programlet_loop(&words, 0, codelet_count, &directory, 0, &storage, &working,),
        Ok(None),
        "an input/output alias must use sequential execution"
    );
}
