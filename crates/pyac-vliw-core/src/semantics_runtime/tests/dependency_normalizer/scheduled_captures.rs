//! Scheduled execution captures the same results as source-order sequential execution for each scalar operator, boolean copies, case-resolved reads, and repeated accumulator writes.

use super::*;

#[test]
fn scheduled_action_captures_match_source_order_for_each_scalar_operator() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;

    fn append_accumulator_pair(words: &mut std::vec::Vec<u32>, operator: u32) {
        for (name, operand) in [(X, 3), (Y, 4)] {
            append_sentence(
                words,
                &[
                    NUMBER_QUOTE,
                    operand,
                    ACCUSATIVE,
                    NUMBER_TYPE,
                    NAME_TYPE,
                    name,
                    DESTINATION,
                    operator,
                    DEONTIC,
                ],
                &[2, 6, 8],
            );
        }
    }

    fn append_binary_pair(
        words: &mut std::vec::Vec<u32>,
        operator: u32,
        first_case: u32,
        second_case: u32,
        first_operands: (u32, u32),
        second_operands: (u32, u32),
    ) {
        for (name, (left, right)) in [(X, first_operands), (Y, second_operands)] {
            append_sentence(
                words,
                &[
                    NUMBER_QUOTE,
                    left,
                    first_case,
                    NUMBER_QUOTE,
                    right,
                    second_case,
                    NUMBER_TYPE,
                    NAME_TYPE,
                    name,
                    DESTINATION,
                    operator,
                    DEONTIC,
                ],
                &[2, 5, 9, 11],
            );
        }
    }

    fn check_pair(words: &[u32], expected: (u32, u32), kinds: (u32, u32)) {
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        names[..2].copy_from_slice(&[X, Y]);
        let mut sequential = initial_numeric_frame();
        sequential.slots[0][2].value = 10;
        sequential.slots[0][7].value = 20;
        for sentence_index in [0, 1] {
            execute_action(words, sentence_index, &names, &mut sequential);
        }

        let mut scheduled = initial_numeric_frame();
        scheduled.slots[0][2].value = 10;
        scheduled.slots[0][7].value = 20;
        let mut scratch = DependencyExecutionScratch::EMPTY;
        let shape = execute_scheduled_local_actions(
            words,
            0,
            2,
            0,
            2,
            0,
            0,
            32,
            &names,
            &mut scheduled,
            &mut scratch,
        )
        .expect("action capture succeeds")
        .expect("independent local actions form a wave");

        assert_eq!(shape.node_count, 2);
        assert_eq!(&scratch.wave_offsets[..2], &[0, 2]);
        for (slot, expected, kind) in [(2, expected.0, kinds.0), (7, expected.1, kinds.1)] {
            assert_eq!(
                scheduled.slots[0][slot].value,
                sequential.slots[0][slot].value
            );
            assert_eq!(
                scheduled.slots[0][slot].value_kind,
                sequential.slots[0][slot].value_kind
            );
            assert_eq!(
                scheduled.slots[0][slot].value, expected,
                "slot={} sequential={} scheduled={}",
                slot, sequential.slots[0][slot].value, scheduled.slots[0][slot].value
            );
            assert_eq!(scheduled.slots[0][slot].value_kind, kind);
        }
    }

    let mut words = std::vec::Vec::new();
    append_accumulator_pair(&mut words, PLUS);
    check_pair(&words, (13, 24), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, PLUS, ACCUSATIVE, SOURCE, (3, 5), (4, 6));
    check_pair(&words, (8, 10), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_accumulator_pair(&mut words, SUBTRACT);
    check_pair(&words, (7, 16), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, SUBTRACT, ACCUSATIVE, SOURCE, (2, 9), (5, 14));
    check_pair(&words, (7, 9), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(
        &mut words,
        MULTIPLY,
        ACCUSATIVE,
        INSTRUMENTAL,
        (3, 4),
        (5, 6),
    );
    check_pair(&words, (12, 30), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(
        &mut words,
        DIVIDE,
        ACCUSATIVE,
        INSTRUMENTAL,
        (20, 4),
        (35, 5),
    );
    check_pair(&words, (5, 7), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, EXPONENTIAL, ACCUSATIVE, SOURCE, (2, 4), (3, 3));
    check_pair(&words, (16, 27), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, XOR, ACCUSATIVE, SOURCE, (5, 3), (12, 10));
    check_pair(&words, (6, 6), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, REMAINS, ACCUSATIVE, SOURCE, (17, 5), (23, 7));
    check_pair(&words, (2, 2), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, MULTIPLY, SOURCE, COMITATIVE, (3, 4), (5, 6));
    check_pair(&words, (12, 30), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, DIVIDE, SOURCE, COMITATIVE, (20, 4), (35, 5));
    check_pair(&words, (5, 7), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(
        &mut words,
        EXPONENTIAL,
        ACCUSATIVE,
        INSTRUMENTAL,
        (2, 4),
        (3, 3),
    );
    check_pair(&words, (16, 27), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(&mut words, XOR, ACCUSATIVE, COMITATIVE, (5, 3), (12, 10));
    check_pair(&words, (6, 6), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    append_binary_pair(
        &mut words,
        REMAINS,
        ACCUSATIVE,
        INSTRUMENTAL,
        (17, 5),
        (23, 7),
    );
    check_pair(&words, (2, 2), (VALUE_UNSIGNED, VALUE_UNSIGNED));

    let mut words = std::vec::Vec::new();
    for (name, operand) in [(X, 7), (Y, 9)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                operand,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                INVERT,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }
    check_pair(
        &words,
        ((-7i32) as u32, (-9i32) as u32),
        (VALUE_SIGNED, VALUE_SIGNED),
    );
}

#[test]
fn scheduled_boolean_copies_match_source_order_for_truth_and_lie() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, literal) in [(X, TRUTH), (Y, LIE)] {
        append_sentence(
            &mut words,
            &[
                literal,
                ACCUSATIVE,
                BOOLEAN_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                BOOLEAN_VERB,
                DEONTIC,
            ],
            &[1, 5, 7],
        );
    }

    fn initial_boolean_frame() -> ProgramletStack {
        let mut frames = ProgramletStack::EMPTY;
        frames.slots[0][2] = NumericLocalSlot {
            name_offset: 0,
            name_length: 1,
            value: 0,
            kind: 3,
            value_kind: VALUE_BOOLEAN,
            ..NumericLocalSlot::EMPTY
        };
        frames.slots[0][7] = NumericLocalSlot {
            name_offset: 1,
            name_length: 1,
            value: 1,
            kind: 3,
            value_kind: VALUE_BOOLEAN,
            ..NumericLocalSlot::EMPTY
        };
        frames
    }

    let names = {
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        names[..2].copy_from_slice(&[X, Y]);
        names
    };
    let mut sequential = initial_boolean_frame();
    for sentence_index in 0..2 {
        let codelet_count = words.len() / CODELET_WORDS;
        let (token_count, _) =
            collect_sentence_at(&words, codelet_count, 0, codelet_count, sentence_index)
                .expect("boolean action sentence boundaries");
        let view = SentenceView::new(&words, sentence_index, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        let arguments = array_at!(sequential.arguments, 0);
        apply_programlet_boolean_action(
            &sentence,
            &view,
            &names,
            &arguments,
            &mut sequential.slots[0],
        )
        .expect("boolean action executes in source order");
    }

    let mut scheduled = initial_boolean_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
    )
    .expect("boolean actions capture successfully")
    .expect("independent boolean copies form one wave");

    assert_eq!(shape.node_count, 2);
    assert_eq!(&scratch.wave_offsets[..2], &[0, 2]);
    for (slot, expected) in [(2, 1), (7, 0)] {
        assert_eq!(
            scheduled.slots[0][slot].value,
            sequential.slots[0][slot].value
        );
        assert_eq!(scheduled.slots[0][slot].value, expected);
        assert_eq!(scheduled.slots[0][slot].value_kind, VALUE_BOOLEAN);
    }
}

#[test]
fn scheduled_source_and_comitative_reads_wait_for_their_writers() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    const Z: u32 = 0x6844;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 3), (Y, 4)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                value,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }
    append_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            COMITATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Z,
            DESTINATION,
            MULTIPLY,
            DEONTIC,
        ],
        &[3, 7, 11, 13],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[X, Y, Z]);
    let mut sequential = initial_numeric_frame();
    sequential.slots[0][9] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
        ..NumericLocalSlot::EMPTY
    };
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }

    let mut scheduled = initial_numeric_frame();
    scheduled.slots[0][9] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
        ..NumericLocalSlot::EMPTY
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
    )
    .expect("the case-resolved dependency graph is valid")
    .expect("all three numeric actions are schedulable");

    assert_eq!(shape.node_count, 3);
    assert_eq!(&scratch.wave_offsets[..3], &[0, 2, 3]);
    assert_eq!(scheduled.slots[0][9].value, sequential.slots[0][9].value);
    assert_eq!(scheduled.slots[0][9].value, 12);
}

#[test]
fn repeated_accumulator_writes_wait_for_prior_destination_versions() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 1), (Y, 5), (X, 2)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                value,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut sequential = initial_numeric_frame();
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }

    let mut scheduled = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
    )
    .expect("accumulator versions form an ordered dependency graph")
    .expect("all actions are schedulable");

    assert_eq!(shape.node_count, 3);
    assert_eq!(&scratch.wave_offsets[..3], &[0, 2, 3]);
    assert_eq!(&scratch.order[..3], &[0, 1, 2]);
    assert_eq!(scheduled.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(scheduled.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(scheduled.slots[0][2].value, 3);
    assert_eq!(scheduled.slots[0][7].value, 5);
}
