//! Wide mutable output vectors: the named storage reference return, and the
//! wide vector-action map over success and error paths.

use super::*;

use super::counting_lane_executor::CountingLaneExecutor;
use std::vec::Vec;

fn append_wide_vector_action_program(
    words: &mut std::vec::Vec<u32>,
    left_quote: std::vec::Vec<u32>,
    right_vector_quote: Option<std::vec::Vec<u32>>,
    scalar: Option<f32>,
    verb: &[u32],
    lanes: usize,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]));
    definition.push(SOURCE);
    if right_vector_quote.is_some() {
        definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    } else if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, EXPONENTIALS_NAME, lanes as u32);
    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if right_vector_quote.is_some() {
        action.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHT_WORD]));
        action.push(COMITATIVE);
    } else if scalar.is_some() {
        action.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        action.push(COMITATIVE);
    }
    action.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[EXPONENTIALS_NAME]));
    action.push(DESTINATION);
    action.extend_from_slice(verb);
    action.push(DEONTIC);
    append_auto(words, &action);
    append_auto(
        words,
        &[NAME_TYPE, EXPONENTIALS_NAME, NOMINATIVE, MOOD_RETURN],
    );
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = left_quote;
    invocation.push(SOURCE);
    if let Some(right_quote) = right_vector_quote {
        invocation.extend(right_quote);
        invocation.push(COMITATIVE);
    } else if let Some(value) = scalar {
        let bits = value.to_bits();
        invocation.extend([0xd01d, bits & 0xffff, bits >> 16, COMITATIVE]);
    }
    invocation.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

#[test]
fn programlet_returns_wide_mutable_output_as_a_named_storage_reference() {
    const WIDTH: usize = 17;
    const OUTPUT: u32 = ANSWER_NAME;

    let mut words = std::vec::Vec::new();
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[OUTPUT]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(&mut words, &definition);

    append_mutable_output_vector(&mut words, OUTPUT, WIDTH as u32);

    let left = std::vec![3.0f32; WIDTH];
    let right = std::vec![2.0f32; WIDTH];
    let mut dot = f32_quote(&left);
    dot.push(ACCUSATIVE);
    dot.extend(f32_quote(&right));
    dot.extend([
        INSTRUMENTAL,
        NAME_TYPE,
        OUTPUT,
        DESTINATION,
        NUMBER_QUOTE,
        16,
        LOCATIVE,
    ]);
    dot.extend([0x0d62, 0x8944, DEONTIC]);
    append_auto(&mut words, &dot);
    append_auto(&mut words, &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN]);
    append_auto(&mut words, &[MOOD_PARAGRAPH]);
    append_auto(
        &mut words,
        &[
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            ANSWER_ROUTINE,
            DEONTIC,
        ],
    );

    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    assert_eq!(binding_count, 1);
    assert_eq!(name_count, 1);
    assert_eq!(payload_words, WIDTH);

    let mut payload = [0; WIDTH];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut payload[..payload_words],
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                256,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(working.read_float32(0, 16), Some(102.0f32.to_bits()));
        result
    };

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.length, 1);
    assert_eq!(result.values[0], 0);
    assert_eq!(result.values[1], WIDTH as u32);
}

#[test]
fn wide_working_storage_maps_preserve_each_vector_operation() {
    const LANES: usize = MAX_VECTOR_LANES + 1;
    let left = (0..LANES)
        .map(|lane| lane as f32 / 4.0 - 2.0)
        .collect::<std::vec::Vec<_>>();
    let right = (0..LANES)
        .map(|lane| 1.5 - lane as f32 / 8.0)
        .collect::<std::vec::Vec<_>>();
    let cases = [
        (
            &[PLUS][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| a + b)
                .collect::<Vec<_>>(),
        ),
        (
            &[0xa9b2, 0xa831][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| if b > a { *b } else { *a })
                .collect::<Vec<_>>(),
        ),
        (
            &[0xeb44, 0xa831][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| if b < a { *b } else { *a })
                .collect::<Vec<_>>(),
        ),
        (
            &[MULTIPLY][..],
            None,
            Some(0.5),
            left.iter().map(|value| value * 0.5).collect::<Vec<_>>(),
        ),
        (
            &[SUBTRACT][..],
            None,
            Some(0.25),
            left.iter().map(|value| value - 0.25).collect::<Vec<_>>(),
        ),
        (
            &[DIVIDE][..],
            None,
            Some(2.0),
            left.iter().map(|value| value / 2.0).collect::<Vec<_>>(),
        ),
        (
            &[EXPONENTIAL][..],
            None,
            None,
            left.iter()
                .map(|value| programlet_exponential_f32(*value).expect("finite exponential"))
                .collect::<Vec<_>>(),
        ),
    ];

    for (verb, right_quote, scalar, expected_values) in cases {
        let mut words = std::vec::Vec::new();
        append_wide_vector_action_program(
            &mut words,
            f32_quote(&left),
            right_quote,
            scalar,
            verb,
            LANES,
        );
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

        let mut expected_payload = std::vec![0; payload_words];
        let expected = {
            let mut working = WorkingStorageView::new(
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
                &mut working,
                &mut symbols,
                &mut frames,
            )
        };
        assert_eq!(
            expected.error, 0,
            "sequential action {verb:?}: {expected:?}"
        );
        let direct_expected = expected_values
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>();
        assert_eq!(expected_payload, direct_expected, "operation {verb:?}");

        let mut actual_payload = std::vec![0; payload_words];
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
        let actual = {
            let mut working = WorkingStorageView::new(
                &bindings[..binding_count],
                &names[..name_count],
                &mut actual_payload,
            );
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut working,
                &mut symbols,
                &mut frames,
                &mut scratch,
                &mut dependency_executor,
                &mut lane_executor,
            )
        };
        assert_eq!(
            actual.error, expected.error,
            "worker action {verb:?}: {actual:?}"
        );
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values, expected.values);
        assert_eq!(
            actual_payload, expected_payload,
            "worker operation {verb:?}"
        );
        assert_eq!(lane_executor.wide_calls, 1, "operation {verb:?}");
        assert_eq!(lane_executor.wide_lanes, LANES, "operation {verb:?}");
    }
}

#[test]
fn wide_working_storage_map_errors_leave_the_output_unchanged() {
    const LANES: usize = MAX_VECTOR_LANES + 1;
    let mut values = std::vec![0.0f32; LANES];
    values[LANES - 1] = 1000.0;
    let mut words = std::vec::Vec::new();
    append_wide_vector_action_program(
        &mut words,
        f32_quote(&values),
        None,
        None,
        &[EXPONENTIAL],
        LANES,
    );
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working-storage declaration");
    let mut expected_payload = std::vec![0; payload_words];
    let expected = {
        let mut working = WorkingStorageView::new(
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
            &mut working,
            &mut symbols,
            &mut frames,
        )
    };
    assert_eq!(expected.error, ERROR_FLOAT_DOMAIN);
    assert!(expected_payload.iter().all(|bits| *bits == 0));

    let mut actual_payload = std::vec![0; payload_words];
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
    let actual = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut actual_payload,
        );
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working,
            &mut symbols,
            &mut frames,
            &mut scratch,
            &mut dependency_executor,
            &mut lane_executor,
        )
    };
    assert_eq!(actual.error, expected.error);
    assert_eq!(actual_payload, expected_payload);
    assert_eq!(lane_executor.wide_calls, 1);
    assert_eq!(lane_executor.wide_lanes, LANES);
}
