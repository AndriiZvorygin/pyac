//! Full-width operations over counted storage vectors and external float64
//! storage: maximum and minimum reductions with and without working storage.

use super::*;

use super::counting_lane_executor::CountingLaneExecutor;

#[test]
fn counted_storage_vectors_support_maximum_and_minimum_reductions() {
    const LANES: usize = MAX_U16 as usize;
    let mut values = std::vec![1.0f32; LANES];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let payload = values
        .iter()
        .map(|value| value.to_bits())
        .collect::<std::vec::Vec<_>>();
    let descriptors = [
        1,
        0,
        1,
        0,
        (LANES * 4) as u32,
        4,
        LANES as u32,
        FLOAT_CLASS,
        1,
        LANES as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let storage_names = [LOGITS_NAME];
    let storage = StorageView::new(&descriptors, &storage_names, &payload);

    for (verb, output_type, expected_kind, expected_value) in [
        (&[0xa9b2, 0xa831][..], NUMBER_TYPE, VALUE_UNSIGNED, 65_533),
        (
            &[0xeb44, 0xa831][..],
            FLOAT_CLASS,
            VALUE_FLOAT32,
            1.0f32.to_bits(),
        ),
    ] {
        let mut words = std::vec::Vec::new();
        append_extremum_reduction_program(
            &mut words,
            typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]),
            output_type,
            verb,
        );
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = [];
        let mut sequential_working = WorkingStorageView::new(&[], &[], &mut sequential_payload);
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(
            expected.error, 0,
            "sequential storage reduction: {expected:?}"
        );
        assert_eq!(expected.value_kind, expected_kind);
        assert_eq!(expected.values[0], expected_value);

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = [];
        let mut parallel_working = WorkingStorageView::new(&[], &[], &mut parallel_payload);
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}

#[test]
fn counted_working_storage_vectors_support_maximum_and_minimum_reductions() {
    const LANES: usize = MAX_U16 as usize;
    for (verb, output_type, expected_kind, expected_value) in [
        (&[0xa9b2, 0xa831][..], NUMBER_TYPE, VALUE_UNSIGNED, 0),
        (
            &[0xeb44, 0xa831][..],
            FLOAT_CLASS,
            VALUE_FLOAT32,
            0.0f32.to_bits(),
        ),
    ] {
        let mut words = std::vec::Vec::new();
        let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
        definition.extend(typed_name(&[output_type], &[ANSWER_NAME]));
        definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
        append_auto(&mut words, &definition);
        append_mutable_output_vector(&mut words, LOGITS_NAME, LANES as u32);
        let mut extremum = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
        extremum.extend(typed_name(&[output_type], &[ANSWER_NAME]));
        extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
        append_auto(&mut words, &extremum);
        append_auto(
            &mut words,
            &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN],
        );
        append_auto(&mut words, &[MOOD_PARAGRAPH]);
        let mut invocation = typed_name(&[output_type], &[ANSWER_NAME]);
        invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
        append_auto(&mut words, &invocation);
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");
        let mut bindings = [WorkingStorageBinding::EMPTY; 1];
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let (binding_count, name_count, payload_words) = discover_programlet_working_storage(
            &words,
            0,
            codelet_count,
            &mut bindings,
            &mut names,
        )
        .expect("working-storage declaration");
        assert_eq!(payload_words, LANES);

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = std::vec![0; payload_words];
        let mut sequential_working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut sequential_payload,
        );
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(expected.error, 0, "sequential working vector: {expected:?}");
        assert_eq!(expected.value_kind, expected_kind);
        assert_eq!(expected.values[0], expected_value);

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = std::vec![0; payload_words];
        let mut parallel_working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut parallel_payload,
        );
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_external_float64_storage_supports_minimum_value_and_first_argmin() {
    const LANES: usize = MAX_U16 as usize;
    let mut values = std::vec![1.0f64; LANES];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let payload = values
        .iter()
        .flat_map(|value| {
            let bits = value.to_bits();
            [bits as u32, (bits >> 32) as u32]
        })
        .collect::<std::vec::Vec<_>>();
    let descriptors = [
        1,
        0,
        1,
        0,
        (LANES * 8) as u32,
        8,
        LANES as u32,
        FLOAT_CLASS,
        1,
        LANES as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let storage_names = [LOGITS_NAME];
    let storage = StorageView::new(&descriptors, &storage_names, &payload);

    for (output_type, expected_kind, expected_value) in [
        (NUMBER_TYPE, VALUE_UNSIGNED, 65_533),
        (FLOAT_CLASS, VALUE_FLOAT64, (-100.0f64).to_bits() as u32),
    ] {
        let mut words = std::vec::Vec::new();
        let input_type = [FLOAT_CLASS, 0x6b57, VECTOR_GRAMMAR];
        append_extremum_reduction_program(
            &mut words,
            typed_name(&input_type, &[LOGITS_NAME]),
            output_type,
            &[0xeb44, 0xa831],
        );
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = [];
        let mut sequential_working = WorkingStorageView::new(&[], &[], &mut sequential_payload);
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(expected.error, 0, "sequential f64 storage: {expected:?}");
        assert_eq!(expected.value_kind, expected_kind);
        if expected_kind == VALUE_FLOAT64 {
            assert_eq!(expected.values[0], expected_value);
            assert_eq!(expected.values[1], (values[65_533].to_bits() >> 32) as u32);
        } else {
            assert_eq!(expected.values[0], expected_value);
        }

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = [];
        let mut parallel_working = WorkingStorageView::new(&[], &[], &mut parallel_payload);
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values, expected.values);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}
