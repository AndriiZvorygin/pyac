//! Full-width operations driven by counted quotes: the 768-lane dot product,
//! sum, exponential, the float64 quote variants, and the full-lane-count
//! limits of the minimum and maximum reductions.

use super::*;

use super::counting_lane_executor::{CountingLaneExecutor, run_with_counting_lane_executor};

const SECOND_EXPONENTIALS_NAME: u32 = WEIGHT_WORD;

fn append_wide_exponential_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    lanes: usize,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]));
    definition.push(SOURCE);
    definition.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, EXPONENTIALS_NAME, lanes as u32);
    append_mutable_output_vector(words, SECOND_EXPONENTIALS_NAME, lanes as u32);
    let mut exponential = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    exponential.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[EXPONENTIALS_NAME]));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_auto(words, &exponential);

    let mut second_exponential = std::vec![NAME_TYPE, EXPONENTIALS_NAME, SOURCE];
    second_exponential.extend(typed_name(
        &FLOAT32_VECTOR_GRAMMAR,
        &[SECOND_EXPONENTIALS_NAME],
    ));
    second_exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_auto(words, &second_exponential);

    let mut maximum_index = std::vec![NAME_TYPE, SECOND_EXPONENTIALS_NAME, SOURCE];
    maximum_index.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    maximum_index.extend([DESTINATION, 0xa9b2, 0xa831, DEONTIC]);
    append_auto(words, &maximum_index);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = quote;
    invocation.push(SOURCE);
    invocation.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

#[test]
fn programlet_dot_product_consumes_768_lane_counted_quote_arguments() {
    const LANES: usize = 768;
    let left_values = (1..=LANES)
        .map(|lane| lane as f32)
        .collect::<std::vec::Vec<_>>();
    let right_values = std::vec![2.0f32; LANES];
    let expected = left_values.iter().map(|value| value * 2.0).sum::<f32>();
    let mut tokens = f32_quote(&left_values);
    let left_case = tokens.len();
    tokens.push(ACCUSATIVE);
    tokens.extend(f32_quote(&right_values));
    let right_case = tokens.len();
    tokens.push(INSTRUMENTAL);
    tokens.extend([FLOAT_CLASS, NAME_TYPE, ANSWER_NAME]);
    let destination_case = tokens.len();
    tokens.extend([DESTINATION, 0x0d62, 0x8944, DEONTIC]);
    let mood = tokens.len() - 1;

    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &tokens,
        &[left_case, right_case, destination_case, mood],
    );
    let (token_count, _) = collect_sentence(&words, words.len() / CODELET_WORDS, 0).unwrap();
    let view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut symbol_used = 0;
    let arguments = [ProgramletArgument::EMPTY; MAX_PROGRAMLET_ARGUMENTS];
    let vector_slots = [ProgramletVectorSlot::EMPTY; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS];
    let mut vector_values = [0; MAX_PROGRAMLET_VECTOR_VALUE_WORDS];
    let mut slots = [NumericLocalSlot::EMPTY; MAX_PROGRAMLET_LOCAL_SLOTS];
    let mut working_storage = WorkingStorageView::new(&[], &[], &mut []);
    super::super::super::programlet_vector_composition::apply_programlet_dot_product_store(
        &sentence,
        &view,
        &mut symbols,
        &mut symbol_used,
        &arguments,
        0,
        &mut slots,
        &vector_slots,
        &mut vector_values,
        &mut working_storage,
        &StorageView::EMPTY,
    )
    .expect("wide programlet dot product");

    assert_eq!(f32::from_bits(slots[0].value), expected);
}

#[test]
fn counted_minimum_quote_accepts_the_full_u16_lane_count() {
    let mut values = std::vec![1.0f32; MAX_U16 as usize];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&values), NUMBER_TYPE);

    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
fn counted_quote_sum_supports_full_width_sequentially() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|lane| (lane % 4) as f32 / 4.0 - 0.25)
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS, &[0xbc8a]);

    let result = run(&words);
    let expected = values
        .iter()
        .copied()
        .skip(1)
        .fold(values[0], |sum, value| sum + value);
    assert_eq!(result.error, 0, "wide sequential sum: {result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT32);
    assert_eq!(result.values[0], expected.to_bits());
    assert_eq!(expected, 8191.5);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_sum_supports_full_width_sequentially() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|lane| (lane % 4) as f64 / 4.0 - 0.25)
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program(&mut words, f64_quote(&values), FLOAT_CLASS, &[0xbc8a]);

    let result = run(&words);
    let expected = values
        .iter()
        .copied()
        .skip(1)
        .fold(values[0], |sum, value| sum + value);
    assert_eq!(result.error, 0, "wide float64 sequential sum: {result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT64);
    let actual = f64::from_bits(u64::from(result.values[0]) | (u64::from(result.values[1]) << 32));
    assert_eq!(actual, expected);
    assert_eq!(expected, 8191.5);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_argmax_supports_full_width_and_first_tie() {
    let mut values = std::vec![-1.0f64; MAX_U16 as usize];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f64_quote(&values));

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 argmax: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_argmin_supports_full_width_and_first_tie() {
    let mut values = std::vec![1.0f64; MAX_U16 as usize];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f64_quote(&values), NUMBER_TYPE);

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 argmin: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_minimum_value_supports_full_width() {
    let mut values = (0..MAX_U16 as usize)
        .map(|lane| (lane % 13) as f64)
        .collect::<std::vec::Vec<_>>();
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f64_quote(&values), FLOAT_CLASS);

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 minimum: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_FLOAT64);
    let actual = f64::from_bits(u64::from(result.values[0]) | (u64::from(result.values[1]) << 32));
    assert_eq!(actual, -100.0);
}

#[test]
fn counted_quote_exponential_maps_to_working_storage_at_full_width() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|index| if index + 1 == LANES { 0.0 } else { -1.0 })
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_wide_exponential_program(&mut words, f32_quote(&values), LANES);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 2];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working-storage declaration");
    assert_eq!(payload_words, LANES * 2);

    let mut expected_payload = std::vec![0; payload_words];
    let expected = {
        let mut working_storage = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut expected_payload,
        );
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
        )
    };
    assert_eq!(expected.error, 0, "sequential wide map: {expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 65_534);

    let mut actual_payload = std::vec![0; payload_words];
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = {
        let mut working_storage = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut actual_payload,
        );
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut scratch = DependencyExecutionScratch::EMPTY;
        let mut dependency_executor = SequentialDependencyActionExecutor;
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
            &mut scratch,
            &mut dependency_executor,
            &mut lane_executor,
        )
    };
    assert_eq!(actual.error, expected.error, "wide lane worker: {actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values, expected.values);
    assert_eq!(actual_payload, expected_payload);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, LANES);
    assert_eq!(lane_executor.wide_calls, 2);
    assert_eq!(lane_executor.wide_lanes, LANES * 2);
}

#[test]
fn counted_maximum_quote_accepts_the_full_u16_lane_count() {
    let mut values = std::vec![-1.0f32; MAX_U16 as usize];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f32_quote(&values));

    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}
