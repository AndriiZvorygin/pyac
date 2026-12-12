//! Vector lane-worker dispatch: binary-action and scalar-action programs that
//! must match sequential execution, the dispatch guard that keeps scalar
//! signatures out of vector dispatch, and the float64 lane worker.

use super::*;

use super::counting_lane_executor::{CountingLaneExecutor, run_with_counting_lane_executor};

fn append_vector_binary(words: &mut std::vec::Vec<u32>, left: &[f32], right: &[f32], verb: &[u32]) {
    let routine = SOFTMAX_NAME;
    let left_name = LOGITS_NAME;
    let right_name = WEIGHT_WORD;
    let output_name = ANSWER_NAME;
    let mut definition = std::vec![NAME_TYPE, routine[0], routine[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[left_name]));
    definition.push(SOURCE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[right_name]));
    definition.push(COMITATIVE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut add = std::vec![NAME_TYPE, left_name, SOURCE];
    add.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[right_name]));
    add.push(COMITATIVE);
    add.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    add.push(DESTINATION);
    add.extend_from_slice(verb);
    add.push(DEONTIC);
    append_auto(words, &add);

    append_auto(words, &[NAME_TYPE, output_name, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = f32_quote(left);
    invocation.push(SOURCE);
    invocation.extend(f32_quote(right));
    invocation.push(COMITATIVE);
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    invocation.extend([DESTINATION, routine[0], routine[1], DEONTIC]);
    append_auto(words, &invocation);
}

fn append_vector_action(
    words: &mut std::vec::Vec<u32>,
    input: &[f32],
    scalar: Option<f32>,
    verb: u32,
) {
    let routine = SOFTMAX_NAME;
    let mut definition = std::vec![NAME_TYPE, routine[0], routine[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if let Some(scalar) = scalar {
        action.extend([0xd01d, scalar.to_bits() & 0xffff, scalar.to_bits() >> 16]);
        action.push(COMITATIVE);
    }
    action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    action.extend([DESTINATION, verb, DEONTIC]);
    append_auto(words, &action);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = f32_quote(input);
    invocation.push(SOURCE);
    if let Some(scalar) = scalar {
        invocation.extend([0xd01d, scalar.to_bits() & 0xffff, scalar.to_bits() >> 16]);
        invocation.push(COMITATIVE);
    }
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, routine[0], routine[1], DEONTIC]);
    append_auto(words, &invocation);
}

#[cfg(feature = "shader-f64")]
fn append_f64_vector_operation(
    words: &mut std::vec::Vec<u32>,
    input: &[f64],
    other_vector: Option<&[f64]>,
    scalar: Option<f64>,
    verb: &[u32],
) {
    let mut definition = std::vec![NAME_TYPE, SOFTMAX_NAME[0], SOFTMAX_NAME[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if other_vector.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    } else if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if other_vector.is_some() {
        action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[WEIGHT_WORD]));
        action.push(COMITATIVE);
    } else if let Some(scalar) = scalar {
        let bits = scalar.to_bits();
        action.extend([
            0xd81d,
            bits as u16 as u32,
            (bits >> 16) as u16 as u32,
            (bits >> 32) as u16 as u32,
            (bits >> 48) as u16 as u32,
            COMITATIVE,
        ]);
    }
    action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    action.extend([DESTINATION, verb[0]]);
    if verb.len() == 2 {
        action.push(verb[1]);
    }
    action.push(DEONTIC);
    append_auto(words, &action);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = f64_quote(input);
    invocation.push(SOURCE);
    if let Some(other) = other_vector {
        invocation.extend(f64_quote(other));
        invocation.push(COMITATIVE);
    } else if let Some(scalar) = scalar {
        let bits = scalar.to_bits();
        invocation.extend([
            0xd81d,
            bits as u16 as u32,
            (bits >> 16) as u16 as u32,
            (bits >> 32) as u16 as u32,
            (bits >> 48) as u16 as u32,
            COMITATIVE,
        ]);
    }
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, SOFTMAX_NAME[0], SOFTMAX_NAME[1], DEONTIC]);
    append_auto(words, &invocation);
}

#[test]
fn scalar_subtraction_signature_does_not_enter_vector_dispatch() {
    let tokens = [
        0xd01d,
        0,
        0x3f80,
        SOURCE,
        0xd01d,
        0,
        0x4000,
        COMITATIVE,
        FLOAT_CLASS,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
        0xabd2,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_auto(&mut words, &tokens);
    let (token_count, _) = collect_sentence(&words, 1, 0).unwrap();
    let sentence_view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&sentence_view, &mut sentence), 0);
    assert!(!is_programlet_vector_action(
        &sentence,
        &sentence_view,
        &[0; MAX_PROGRAMLET_SYMBOL_WORDS],
        &[ProgramletArgument::EMPTY; MAX_PROGRAMLET_ARGUMENTS],
        &[ProgramletVectorSlot::EMPTY; 8],
    ));
}

#[test]
fn parallel_vector_add_worker_matches_sequential_programlet_result() {
    let left = [
        1.0, -2.0, 0.5, 8.0, 2.0, 4.0, -3.0, 0.125, 9.0, -5.0, 6.0, 7.0, -8.0, 10.0, 11.0, 12.0,
    ];
    let right = [
        3.0, 4.0, -0.25, 2.0, -2.0, 1.0, 3.0, 0.375, -1.0, 5.0, 2.0, -7.0, 8.0, 10.0, -11.0, 0.5,
    ];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[PLUS]);
}

fn assert_parallel_vector_binary_action_matches_sequential(
    left: &[f32],
    right: &[f32],
    verb: &[u32],
) {
    let mut words = std::vec::Vec::new();
    append_vector_binary(&mut words, left, right, verb);
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(
        has_programlet_vector_lane_candidate(&words, 0, codelet_count),
        "source and comitative cases should admit a lane worker"
    );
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

    assert_eq!(actual.error, 0, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.length, expected.length);
    assert_eq!(
        &actual.values[..actual.length as usize],
        &expected.values[..expected.length as usize]
    );
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, left.len());
}

#[test]
fn parallel_vector_maximum_worker_matches_sequential_case_semantics() {
    let left = [-1.0, 2.0, 0.0, 4.0, -3.0, 5.0, 8.0, -0.5];
    let right = [0.0, 2.0, -0.0, 3.0, -2.0, 5.0, 7.0, 0.5];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[0xa9b2, 0xa831]);
}

#[test]
fn parallel_vector_minimum_worker_matches_sequential_case_semantics() {
    let left = [-1.0, 2.0, 0.0, 4.0, -3.0, 5.0, 8.0, -0.5];
    let right = [0.0, 2.0, -0.0, 3.0, -2.0, 5.0, 7.0, 0.5];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[0xeb44, 0xa831]);
}

fn assert_parallel_vector_action_matches_sequential(
    input: &[f32],
    scalar: Option<f32>,
    verb: u32,
    expected_error: u32,
) {
    let mut words = std::vec::Vec::new();
    append_vector_action(&mut words, input, scalar, verb);
    let expected = run(&words);
    assert_eq!(expected.error, expected_error, "{expected:?}");

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(
        has_programlet_vector_lane_candidate(&words, 0, codelet_count),
        "the source cases should admit a lane worker"
    );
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
    if expected.error == 0 {
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.length, expected.length);
        assert_eq!(
            &actual.values[..actual.length as usize],
            &expected.values[..expected.length as usize]
        );
    }
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, input.len());
}

#[test]
fn parallel_vector_scalar_arithmetic_matches_sequential_case_semantics() {
    let input = [1.0, -2.0, 0.5, 8.0, 2.0, 4.0, -3.0, 0.125];
    assert_parallel_vector_action_matches_sequential(&input, Some(2.5), MULTIPLY, 0);
    assert_parallel_vector_action_matches_sequential(&input, Some(2.5), 0xabd2, 0);
    assert_parallel_vector_action_matches_sequential(&input, Some(2.0), 0x8893, 0);
    assert_parallel_vector_action_matches_sequential(
        &input,
        Some(0.0),
        0x8893,
        ERROR_DIVISION_BY_ZERO,
    );
}

#[test]
fn parallel_vector_exponential_worker_matches_sequential_case_semantics() {
    let input = [-2.0, -0.5, 0.0, 1.5, 4.0];
    assert_parallel_vector_action_matches_sequential(&input, None, 0x8c29, 0);
    assert_parallel_vector_action_matches_sequential(&[89.0], None, 0x8c29, ERROR_FLOAT_DOMAIN);
}

#[cfg(feature = "shader-f64")]
#[test]
fn float64_vector_operations_use_the_lane_worker_and_match_sequential_semantics() {
    const ADD: &[u32] = &[PLUS];
    const MAXIMUM: &[u32] = &[0xa9b2, 0xa831];
    const MINIMUM: &[u32] = &[0xeb44, 0xa831];
    const VECTOR_MULTIPLY: &[u32] = &[MULTIPLY];
    const SUBTRACT: &[u32] = &[0xabd2];
    const DIVIDE: &[u32] = &[0x8893];
    const EXPONENTIAL: &[u32] = &[0x8c29];

    let left = [1.25, -3.5, 0.0];
    let right = [2.0, -4.0, 1.0];
    let cases: [(&[u32], Option<&[f64]>, Option<f64>, &[f64]); 7] = [
        (ADD, Some(&right), None, &left),
        (MAXIMUM, Some(&right), None, &left),
        (MINIMUM, Some(&right), None, &left),
        (VECTOR_MULTIPLY, None, Some(2.0), &left),
        (SUBTRACT, None, Some(2.0), &left),
        (DIVIDE, None, Some(2.0), &left),
        (EXPONENTIAL, None, None, &left),
    ];

    for (verb, other_vector, scalar, input) in cases {
        let mut words = std::vec::Vec::new();
        append_f64_vector_operation(&mut words, input, other_vector, scalar, verb);
        let expected = run(&words);
        assert_eq!(expected.error, 0, "verb {verb:?}: {expected:?}");

        let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
        assert_eq!(actual.error, expected.error, "verb {verb:?}: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.length, expected.length);
        assert_eq!(actual.values, expected.values, "verb {verb:?}");
        assert_eq!(calls, 1, "verb {verb:?} bypassed the lane worker");
        assert_eq!(lanes, input.len(), "verb {verb:?}");
    }
}
