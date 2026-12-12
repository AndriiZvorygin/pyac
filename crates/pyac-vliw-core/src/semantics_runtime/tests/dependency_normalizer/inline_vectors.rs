//! Inline vector dependency actions: whole-vector operands chain in source order, share a wave when independent, and stay scheduled inside a mixed scalar region.

use super::*;

#[test]
fn independent_inline_vectors_share_a_wave_then_chain_in_source_order() {
    const LEFT_NAME: u32 = 0x4930;
    const RIGHT_NAME: u32 = 0x4ac6;
    const SUM_NAME: u32 = 0x5184;
    const PRODUCT_NAME: u32 = 0x51a6;
    const MAXIMUM_NAME: u32 = 0x6844;
    const MINIMUM_NAME: u32 = 0xa8a0;
    const SUBTRACT_NAME: u32 = 0x6c0d;
    const DIVIDE_NAME: u32 = 0xeb0b;
    const MAXIMUM: u32 = 0xa9b2;
    const MINIMUM: u32 = 0xeb44;
    const BOUNDARY: u32 = 0xa831;
    const SUBTRACT: u32 = 0xabd2;
    const DIVIDE: u32 = 0x8893;

    let mut words = std::vec::Vec::new();
    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            LEFT_NAME,
            SOURCE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            RIGHT_NAME,
            COMITATIVE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            SUM_NAME,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    for (output_name, operator) in [(MAXIMUM_NAME, MAXIMUM), (MINIMUM_NAME, MINIMUM)] {
        append_program_sentence(
            &mut words,
            &[
                NAME_TYPE,
                LEFT_NAME,
                SOURCE,
                FLOAT_CLASS,
                VECTOR_GRAMMAR,
                NAME_TYPE,
                RIGHT_NAME,
                COMITATIVE,
                FLOAT_CLASS,
                VECTOR_GRAMMAR,
                NAME_TYPE,
                output_name,
                DESTINATION,
                operator,
                BOUNDARY,
                DEONTIC,
            ],
        );
    }
    for (output_name, operator) in [(SUBTRACT_NAME, SUBTRACT), (DIVIDE_NAME, DIVIDE)] {
        append_program_sentence(
            &mut words,
            &[
                NAME_TYPE,
                LEFT_NAME,
                SOURCE,
                0xd01d,
                0,
                0x4000,
                COMITATIVE,
                FLOAT_CLASS,
                VECTOR_GRAMMAR,
                NAME_TYPE,
                output_name,
                DESTINATION,
                operator,
                DEONTIC,
            ],
        );
    }
    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            SUM_NAME,
            SOURCE,
            0xd01d,
            0,
            0x4000,
            COMITATIVE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            PRODUCT_NAME,
            DESTINATION,
            MULTIPLY,
            DEONTIC,
        ],
    );
    let names = {
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        names[..8].copy_from_slice(&[
            LEFT_NAME,
            RIGHT_NAME,
            SUM_NAME,
            PRODUCT_NAME,
            MAXIMUM_NAME,
            MINIMUM_NAME,
            SUBTRACT_NAME,
            DIVIDE_NAME,
        ]);
        names
    };
    let mut frames = ProgramletStack::EMPTY;
    for index in 0..8 {
        frames.vector_slots[index] = ProgramletVectorSlot {
            name_offset: index as u32,
            name_length: 1,
            value_kind: VALUE_VECTOR_FLOAT32,
            length: 4,
            storage_binding: 0,
        };
    }
    let left = [1.0_f32, -2.0, 0.5, 8.0];
    let right = [3.0_f32, 4.0, -0.25, 2.0];
    let left_start = 0;
    let right_start = RESULT_WORDS;
    for (lane, value) in left.into_iter().enumerate() {
        frames.vector_values[left_start + lane] = value.to_bits();
    }
    for (lane, value) in right.into_iter().enumerate() {
        frames.vector_values[right_start + lane] = value.to_bits();
    }
    struct RecordingExecutor {
        batch_sizes: std::vec::Vec<usize>,
    }
    impl DependencyActionExecutor for RecordingExecutor {
        fn execute_wave(
            &mut self,
            actions: &[super::super::super::programlet_actions::ProgramletDependencyAction],
            results: &mut [super::super::super::programlet_actions::ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            assert_eq!(actions.len(), results.len());
            self.batch_sizes.push(actions.len());
            for (action, result) in actions.iter().zip(results) {
                assert_eq!(
                    action.kind,
                    super::super::super::programlet_actions::PROGRAMLET_DEPENDENCY_ACTION_VECTOR
                );
                *result =
                    super::super::super::programlet_actions::evaluate_programlet_dependency_action(
                        *action,
                    );
                assert_eq!(result.error, 0, "vector action failed: {action:?}");
            }
            Ok(())
        }
    }

    let mut executor = RecordingExecutor {
        batch_sizes: std::vec::Vec::new(),
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        words.len() / CODELET_WORDS,
        0,
        words.len() / CODELET_WORDS,
        0,
        0,
        6,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect("vector actions normalize and execute")
    .expect("both independent vector actions are schedulable");

    assert_eq!(shape.node_count, 6);
    assert_eq!(executor.batch_sizes, [5, 1]);
    let sum_start = 2 * RESULT_WORDS;
    let product_start = 3 * RESULT_WORDS;
    let maximum_start = 4 * RESULT_WORDS;
    let minimum_start = 5 * RESULT_WORDS;
    let subtract_start = 6 * RESULT_WORDS;
    let divide_start = 7 * RESULT_WORDS;
    for lane in 0..4 {
        let sum = f32::from_bits(frames.vector_values[sum_start + lane]);
        let product = f32::from_bits(frames.vector_values[product_start + lane]);
        let maximum = f32::from_bits(frames.vector_values[maximum_start + lane]);
        let minimum = f32::from_bits(frames.vector_values[minimum_start + lane]);
        let subtract = f32::from_bits(frames.vector_values[subtract_start + lane]);
        let divide = f32::from_bits(frames.vector_values[divide_start + lane]);
        assert_eq!(sum, left[lane] + right[lane]);
        assert_eq!(product, (left[lane] + right[lane]) * 2.0);
        assert_eq!(maximum, left[lane].max(right[lane]));
        assert_eq!(minimum, left[lane].min(right[lane]));
        assert_eq!(subtract, left[lane] - 2.0);
        assert_eq!(divide, left[lane] / 2.0);
    }
}

#[test]
fn inline_vector_accumulator_chain_shares_a_destination_in_source_order() {
    const LEFT: u32 = 0x4930;
    const RIGHT: u32 = 0x4ac6;
    const ADDITIONAL: u32 = 0x5184;
    const ACCUMULATOR: u32 = 0x51a6;

    let mut words = std::vec::Vec::new();
    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            LEFT,
            SOURCE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            RIGHT,
            COMITATIVE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            ACCUMULATOR,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            ACCUMULATOR,
            SOURCE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            ADDITIONAL,
            COMITATIVE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            ACCUMULATOR,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..4].copy_from_slice(&[LEFT, RIGHT, ADDITIONAL, ACCUMULATOR]);
    let mut initial = ProgramletStack::EMPTY;
    for (index, name_offset) in [0, 1, 2, 3].into_iter().enumerate() {
        initial.vector_slots[index] = ProgramletVectorSlot {
            name_offset,
            name_length: 1,
            value_kind: VALUE_VECTOR_FLOAT32,
            length: 4,
            storage_binding: 0,
        };
    }
    let inputs = [
        [1.0f32, -2.0, 0.5, 8.0],
        [3.0f32, 4.0, -0.25, 2.0],
        [0.5f32, 1.0, 2.0, -4.0],
    ];
    for (slot, values) in inputs.iter().enumerate() {
        let base = slot * RESULT_WORDS;
        for (lane, value) in values.iter().enumerate() {
            initial.vector_values[base + lane] = value.to_bits();
        }
    }

    let mut scheduled = initial;
    let mut executor = EvaluatingExecutor {
        batch_sizes: std::vec::Vec::new(),
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        words.len() / CODELET_WORDS,
        0,
        words.len() / CODELET_WORDS,
        0,
        0,
        2,
        &names,
        &mut scheduled,
        &mut scratch,
        &mut executor,
    )
    .expect("vector accumulator dependency graph normalizes")
    .expect("same-destination vector writes are serialized by binding versions");

    assert_eq!(shape.node_count, 2);
    assert_eq!(executor.batch_sizes, [1, 1]);
    let accumulator_base = 3 * RESULT_WORDS;
    let expected = [4.5f32, 3.0, 2.25, 6.0];
    for (lane, expected) in expected.into_iter().enumerate() {
        assert_eq!(
            f32::from_bits(scheduled.vector_values[accumulator_base + lane]),
            expected
        );
    }
}

#[test]
fn one_inline_vector_action_does_not_disable_a_mixed_scalar_region() {
    const SCALAR_X: u32 = 0x7771;
    const SCALAR_Y: u32 = 0x7772;
    const VECTOR_LEFT: u32 = 0x7773;
    const VECTOR_RIGHT: u32 = 0x7774;
    const VECTOR_OUTPUT: u32 = 0x7775;

    let mut words = std::vec::Vec::new();
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SCALAR_X,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            VECTOR_LEFT,
            SOURCE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            VECTOR_RIGHT,
            COMITATIVE,
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            VECTOR_OUTPUT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            4,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SCALAR_Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..5].copy_from_slice(&[SCALAR_X, SCALAR_Y, VECTOR_LEFT, VECTOR_RIGHT, VECTOR_OUTPUT]);
    let mut initial = initial_numeric_frame();
    for (index, name_offset) in [2, 3, 4].into_iter().enumerate() {
        initial.vector_slots[index] = ProgramletVectorSlot {
            name_offset,
            name_length: 1,
            value_kind: VALUE_VECTOR_FLOAT32,
            length: 2,
            storage_binding: 0,
        };
    }
    for (slot, values) in [[1.0f32, 2.0], [3.0f32, 4.0]].into_iter().enumerate() {
        let base = slot * RESULT_WORDS;
        for (lane, value) in values.into_iter().enumerate() {
            initial.vector_values[base + lane] = value.to_bits();
        }
    }

    let mut scheduled = initial;
    let mut executor = EvaluatingExecutor {
        batch_sizes: std::vec::Vec::new(),
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        words.len() / CODELET_WORDS,
        0,
        words.len() / CODELET_WORDS,
        0,
        0,
        3,
        &names,
        &mut scheduled,
        &mut scratch,
        &mut executor,
    )
    .expect("mixed action region normalizes")
    .expect("one eligible vector action stays in the mixed scheduled region");

    assert_eq!(shape.node_count, 3);
    assert_eq!(executor.batch_sizes, [3]);
    assert_eq!(scheduled.slots[0][2].value, 3);
    assert_eq!(scheduled.slots[0][7].value, 4);
    assert_eq!(
        &scheduled.vector_values[2 * RESULT_WORDS..2 * RESULT_WORDS + 2],
        &[4.0f32.to_bits(), 6.0f32.to_bits()]
    );
}
