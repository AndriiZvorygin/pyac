//! Maximum and minimum reductions at ordinary widths: first-tie and
//! signed-zero semantics, output types, comitative rejection, and lane-worker
//! equivalence.

use super::*;

use super::counting_lane_executor::{CountingLaneExecutor, run_with_counting_lane_executor};

#[test]
fn maximum_with_unsigned_output_returns_the_first_maximum_index() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f32_quote(&[1.0, 2.0, 2.0, 0.0]));
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);

    let mut last_lane_words = std::vec::Vec::new();
    append_argmax_program(
        &mut last_lane_words,
        f32_quote(&[
            0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
        ]),
    );
    let last_lane = run(&last_lane_words);
    assert_eq!(last_lane.error, 0, "{last_lane:?}");
    assert_eq!(last_lane.value_kind, VALUE_UNSIGNED);
    assert_eq!(last_lane.values[0], 15);

    let mut empty_words = std::vec::Vec::new();
    append_argmax_program(&mut empty_words, f32_quote(&[]));
    assert_eq!(run(&empty_words).error, ERROR_VECTOR_WIDTH);
}

#[test]
fn minimum_with_unsigned_output_returns_the_first_minimum_index() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), NUMBER_TYPE);
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);
}

#[test]
fn minimum_with_float_output_returns_the_minimum_value() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), FLOAT_CLASS);
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(result.values[0]), -2.0);
}

#[test]
fn minimum_reduction_program_is_a_parallel_lane_candidate() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), NUMBER_TYPE);
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        words.len() / CODELET_WORDS
    ));
}

#[test]
fn minimum_reduction_rejects_a_comitative_operand() {
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program_with_comitative(
        &mut words,
        f32_quote(&[1.0, -1.0]),
        FLOAT_CLASS,
        &[0xeb44, 0xa831],
        Some(1.0),
    );

    assert_eq!(run(&words).error, ERROR_MALFORMED_VECTOR);
}

#[test]
fn parallel_minimum_worker_matches_sequential_first_tie_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![1.0f32; 128];
    values[63] = -100.0;
    values[64] = -100.0;
    append_minimum_reduction_program(&mut words, f32_quote(&values), NUMBER_TYPE);

    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 63);

    let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(calls, 1);
    assert_eq!(lanes, 128);
}

#[test]
fn parallel_minimum_value_worker_matches_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![1.0f32; 128];
    values[63] = -100.0;
    values[64] = -100.0;
    append_minimum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);

    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(expected.values[0]), -100.0);

    let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(calls, 1);
    assert_eq!(lanes, 128);
}

#[test]
fn parallel_minimum_preserves_the_first_signed_zero_tie() {
    for values in [[0.0f32, -0.0], [-0.0, 0.0]] {
        let mut words = std::vec::Vec::new();
        append_minimum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);
        let expected = run(&words);
        assert_eq!(expected.error, 0, "{expected:?}");
        let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
        assert_eq!(actual.error, expected.error, "{actual:?}");
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(actual.values[0], values[0].to_bits());
        assert_eq!(calls, 1);
        assert_eq!(lanes, 2);
    }
}

#[test]
fn maximum_index_program_is_a_parallel_lane_candidate() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(
        &mut words,
        f32_quote(&[
            -0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
        ]),
    );
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        words.len() / CODELET_WORDS
    ));
}

#[test]
fn parallel_maximum_index_worker_matches_first_tie_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![-1.0f32; 128];
    values[63] = 100.0;
    values[64] = 100.0;
    append_argmax_program(&mut words, f32_quote(&values));
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 63);

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        codelet_count
    ));
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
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
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, 128);
}

#[test]
fn parallel_maximum_value_worker_matches_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![-1.0f32; 128];
    values[63] = 100.0;
    values[64] = 100.0;
    append_maximum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(expected.values[0]), 100.0);

    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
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
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, 128);
}

#[test]
#[cfg(feature = "shader-f64")]
fn maximum_with_unsigned_output_supports_float64_and_first_tie() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f64_quote(&[4.0, 9.0, 9.0, -2.0]));
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);
}
