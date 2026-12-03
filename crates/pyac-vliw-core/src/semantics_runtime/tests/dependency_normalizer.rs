use super::super::dependency_execution::execute_scheduled_local_actions;
use super::super::dependency_execution::{
    DependencyActionExecutor, execute_scheduled_local_actions_with_executor,
};
use super::super::dependency_normalizer::{
    MAX_DEPENDENCY_PROGRAMLET_BINDINGS, MAX_DEPENDENCY_PROGRAMLET_IDENTITIES,
    NamedDependencyBinding, collect_programlet_dependency_bindings,
    normalize_programlet_dependency_nodes,
};
use super::super::dependency_scheduler::{
    BINDING_NUMERIC_LOCAL, BINDING_WORKING_STORAGE, BindingIdentity, DependencyNode,
    VersionedBinding, build_dependency_waves,
};
use super::*;

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    for (index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let offset = index * (CODELET_WORDS - 1);
        let mut codelet = [0u32; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for (slot, _) in chunk.iter().enumerate() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }
}

fn append_program_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
    let boundaries: std::vec::Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            matches!(
                *token,
                NOMINATIVE
                    | ACCUSATIVE
                    | ESSIVE
                    | LOCATIVE
                    | DESTINATION
                    | SOURCE
                    | COMITATIVE
                    | INSTRUMENTAL
                    | PERLATIVE
                    | SEQUENCE_WAY
                    | REALIS
                    | DEONTIC
                    | MOOD_DEFINITION
                    | MOOD_RETURN
                    | MOOD_PARAGRAPH
            )
            .then_some(index)
        })
        .collect();
    append_sentence(words, tokens, &boundaries);
}

fn execute_action(
    words: &[u32],
    sentence_index: usize,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) {
    let codelet_count = words.len() / CODELET_WORDS;
    let (token_count, _) =
        collect_sentence_at(words, codelet_count, 0, codelet_count, sentence_index)
            .expect("action sentence boundaries");
    let view = SentenceView::new(words, sentence_index, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);
    super::super::apply_programlet_number_action(&sentence, &view, names, frames, 0)
        .expect("numeric action executes");
}

struct EvaluatingExecutor {
    batch_sizes: std::vec::Vec<usize>,
}

impl DependencyActionExecutor for EvaluatingExecutor {
    fn execute_wave(
        &mut self,
        actions: &[super::super::programlet_actions::ProgramletDependencyAction],
        results: &mut [super::super::programlet_actions::ProgramletDependencyActionResult],
    ) -> Result<(), u32> {
        assert_eq!(actions.len(), results.len());
        self.batch_sizes.push(actions.len());
        for (action, result) in actions.iter().zip(results) {
            *result =
                super::super::programlet_actions::evaluate_programlet_dependency_action(*action);
            if result.error != 0 {
                return Err(result.error);
            }
        }
        Ok(())
    }
}

fn initial_numeric_frame() -> ProgramletStack {
    let mut frames = ProgramletStack::EMPTY;
    frames.slots[0][2] = NumericLocalSlot {
        name_offset: 0,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    frames.slots[0][7] = NumericLocalSlot {
        name_offset: 1,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    frames
}

#[test]
fn frame_binding_collection_uses_slot_kind_and_mutability() {
    let mut frames = ProgramletStack::EMPTY;
    frames.controls[0].argument_count = 1;
    frames.arguments[0] = ProgramletArgument {
        value: 9,
        value_kind: VALUE_UNSIGNED,
        name_offset: 3,
        name_length: 1,
        ..ProgramletArgument::EMPTY
    };
    frames.slots[0][4] = NumericLocalSlot {
        name_offset: 4,
        name_length: 1,
        kind: 2,
        value_kind: VALUE_UNSIGNED,
        ..NumericLocalSlot::EMPTY
    };
    frames.vector_slots[0] = ProgramletVectorSlot {
        name_offset: 5,
        name_length: 1,
        value_kind: VALUE_VECTOR_FLOAT32,
        length: 8,
        ..ProgramletVectorSlot::EMPTY
    };

    let mut bindings = [NamedDependencyBinding::default(); 3];
    let used = collect_programlet_dependency_bindings(&frames, 0, 0, &mut bindings)
        .expect("frame bindings fit the provided scratch");
    assert_eq!(used, 3);
    assert_eq!(
        bindings[0].identity.storage_kind,
        super::super::dependency_scheduler::BINDING_ARGUMENT
    );
    assert_eq!(bindings[0].value_kind, VALUE_UNSIGNED);
    assert!(!bindings[0].writable);
    assert_eq!(bindings[1].identity.slot_index, 4);
    assert_eq!(bindings[1].value_kind, VALUE_UNSIGNED);
    assert!(!bindings[1].writable, "permanent local is read-only");
    assert_eq!(bindings[2].identity.storage_kind, BINDING_VECTOR_LOCAL);
    assert_eq!(bindings[2].value_kind, VALUE_VECTOR_FLOAT32);
    assert!(bindings[2].writable);
}

#[test]
fn mismatched_typed_case_binding_is_rejected_before_dependency_dispatch() {
    const SOURCE_NAME: u32 = 0x4930;
    const OUTPUT_NAME: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SOURCE_NAME,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT_NAME,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[SOURCE_NAME, OUTPUT_NAME]);
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: 0,
            },
            value_kind: VALUE_BOOLEAN,
            writable: false,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            value_kind: VALUE_UNSIGNED,
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 1];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        1,
        0,
        1,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("typed mismatch is a sequential fallback, not a graph error")
    .expect("the action shape is structurally normalizable");

    assert_eq!(shape.node_count, 1);
    assert!(
        nodes[0].opaque,
        "mismatched number input must not be scheduled"
    );
}

#[test]
fn mismatched_typed_destination_binding_is_rejected_before_dependency_dispatch() {
    const SOURCE_NAME: u32 = 0x4930;
    const OUTPUT_NAME: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SOURCE_NAME,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT_NAME,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[SOURCE_NAME, OUTPUT_NAME]);
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: 0,
            },
            value_kind: VALUE_UNSIGNED,
            writable: false,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            value_kind: VALUE_BOOLEAN,
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 1];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        1,
        0,
        1,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("typed destination mismatch is a sequential fallback, not a graph error")
    .expect("the action shape is structurally normalizable");

    assert_eq!(shape.node_count, 1);
    assert!(
        nodes[0].opaque,
        "mismatched number destination must not be scheduled"
    );
}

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
            actions: &[super::super::programlet_actions::ProgramletDependencyAction],
            results: &mut [super::super::programlet_actions::ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            assert_eq!(actions.len(), results.len());
            self.batch_sizes.push(actions.len());
            for (action, result) in actions.iter().zip(results) {
                assert_eq!(
                    action.kind,
                    super::super::programlet_actions::PROGRAMLET_DEPENDENCY_ACTION_VECTOR
                );
                *result = super::super::programlet_actions::evaluate_programlet_dependency_action(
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

#[test]
fn vector_dependency_shape_and_runtime_eligibility_stay_aligned() {
    use super::super::dependency_normalizer::is_supported_local_action;
    use super::super::programlet_actions::programlet_vector_dependency_is_inline;
    use super::super::programlet_vector_actions::{
        DIVIDE_VERB, EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, MINIMUM_FIRST,
        MINIMUM_SECOND, SUBTRACT_VERB,
    };

    const LEFT: u32 = 0x4930;
    const RIGHT: u32 = 0x4ac6;
    const OUTPUT: u32 = 0x5184;

    fn action_tokens(
        verb: &[u32],
        vector_operand: Option<bool>,
        extra_locative: bool,
    ) -> std::vec::Vec<u32> {
        let mut tokens = std::vec![NAME_TYPE, LEFT, SOURCE];
        match vector_operand {
            Some(true) => {
                tokens.extend([FLOAT_CLASS, VECTOR_GRAMMAR, NAME_TYPE, RIGHT, COMITATIVE])
            }
            Some(false) => tokens.extend([0xd01d, 0, 0x4000, COMITATIVE]),
            _ => {}
        }
        tokens.extend([FLOAT_CLASS, VECTOR_GRAMMAR, NAME_TYPE, OUTPUT, DESTINATION]);
        if extra_locative {
            tokens.extend([NUMBER_QUOTE, 0, LOCATIVE]);
        }
        tokens.extend_from_slice(verb);
        tokens.push(DEONTIC);
        tokens
    }

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[LEFT, RIGHT, OUTPUT]);
    let mut frames = ProgramletStack::EMPTY;
    for (index, name_offset) in [0, 1, 2].into_iter().enumerate() {
        frames.vector_slots[index] = ProgramletVectorSlot {
            name_offset,
            name_length: 1,
            value_kind: VALUE_VECTOR_FLOAT32,
            length: 4,
            storage_binding: 0,
        };
    }

    let accepted: [(&[u32], Option<bool>); 7] = [
        (&[PLUS], Some(true)),
        (&[MAXIMUM_FIRST, MAXIMUM_SECOND], Some(true)),
        (&[MINIMUM_FIRST, MINIMUM_SECOND], Some(true)),
        (&[MULTIPLY], Some(false)),
        (&[SUBTRACT_VERB], Some(false)),
        (&[DIVIDE_VERB], Some(false)),
        (&[EXPONENTIAL_VERB], None),
    ];
    for (verb, vector_operand) in accepted {
        let mut words = std::vec::Vec::new();
        append_program_sentence(&mut words, &action_tokens(verb, vector_operand, false));
        let codelet_count = words.len() / CODELET_WORDS;
        let (token_count, _) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 0)
            .expect("accepted vector action boundaries");
        let view = SentenceView::new(&words, 0, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        assert!(is_supported_local_action(&sentence, &view));
        assert!(programlet_vector_dependency_is_inline(
            &sentence, &view, &names, &frames, 0
        ));
    }

    let rejected = [
        (action_tokens(&[PLUS], Some(true), true), false, false),
        // A scalar destination-lane write uses Accusative/Instrumental and
        // Locative fields, so it is not a whole-vector dependency action.
        (
            std::vec![
                NAME_TYPE,
                LEFT,
                ACCUSATIVE,
                NAME_TYPE,
                RIGHT,
                INSTRUMENTAL,
                FLOAT_CLASS,
                VECTOR_GRAMMAR,
                NAME_TYPE,
                OUTPUT,
                DESTINATION,
                NUMBER_QUOTE,
                0,
                LOCATIVE,
                0x0d62,
                0x8944,
                DEONTIC,
            ],
            false,
            false,
        ),
        // The structural shape is supported, but a vector cannot serve as a
        // scalar operand for multiply.
        (action_tokens(&[MULTIPLY], Some(true), false), true, false),
    ];
    for (tokens, expected_structural, expected_inline) in rejected {
        let mut words = std::vec::Vec::new();
        append_program_sentence(&mut words, &tokens);
        let codelet_count = words.len() / CODELET_WORDS;
        let (token_count, _) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 0)
            .expect("rejected vector action boundaries");
        let view = SentenceView::new(&words, 0, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        assert_eq!(
            is_supported_local_action(&sentence, &view),
            expected_structural
        );
        assert_eq!(
            programlet_vector_dependency_is_inline(&sentence, &view, &names, &frames, 0),
            expected_inline
        );
    }
}

#[test]
fn rank_two_dot_product_store_has_an_exact_normalizer_role_set() {
    use super::super::dependency_normalizer::is_supported_local_action;

    const LEFT: u32 = 0x4930;
    const RIGHT: u32 = 0x4ac6;
    const OUTPUT: u32 = 0x5184;
    const SCALAR_WORD: u32 = 0x0d62;
    const PRODUCE_WORD: u32 = 0x8944;

    fn action_tokens(
        include_sequence_way: bool,
        sequence_way_is_atindex: bool,
    ) -> std::vec::Vec<u32> {
        let mut tokens = std::vec![
            NAME_TYPE,
            LEFT,
            ACCUSATIVE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            RIGHT,
            INSTRUMENTAL,
        ];
        if include_sequence_way {
            if sequence_way_is_atindex {
                tokens.extend([
                    THIS_WORD,
                    GENITIVE_CASE,
                    SEQUENCE_WAY,
                    GENITIVE_CASE,
                    NUMBER_TYPE,
                    SEQUENCE_WAY,
                ]);
            } else {
                tokens.extend([NUMBER_QUOTE, 0, SEQUENCE_WAY]);
            }
        }
        tokens.extend([SCALAR_WORD, PRODUCE_WORD, DEONTIC]);
        tokens
    }

    fn is_supported(tokens: &[u32]) -> bool {
        let mut words = std::vec::Vec::new();
        let boundaries = tokens
            .iter()
            .enumerate()
            .filter_map(|(index, token)| {
                (matches!(
                    *token,
                    ACCUSATIVE | LOCATIVE | DESTINATION | INSTRUMENTAL | DEONTIC
                ) || (*token == SEQUENCE_WAY && index > 0 && tokens[index - 1] == NUMBER_TYPE))
                    .then_some(index)
            })
            .collect::<std::vec::Vec<_>>();
        append_sentence(&mut words, tokens, &boundaries);
        let codelet_count = words.len() / CODELET_WORDS;
        let (token_count, _) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 0)
            .expect("dot-product action boundaries");
        let view = SentenceView::new(&words, 0, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        is_supported_local_action(&sentence, &view)
    }

    assert!(is_supported(&action_tokens(true, true)));
    assert!(!is_supported(&action_tokens(false, true)));
    assert!(!is_supported(&action_tokens(true, false)));
}

#[test]
fn aliased_working_storage_vectors_decline_dependency_normalization() {
    let mut frames = ProgramletStack::EMPTY;
    frames.vector_slots[0] = ProgramletVectorSlot {
        name_offset: 0,
        name_length: 1,
        value_kind: VALUE_VECTOR_FLOAT32,
        length: 4,
        storage_binding: 1,
    };
    frames.vector_slots[1] = ProgramletVectorSlot {
        name_offset: 1,
        name_length: 1,
        value_kind: VALUE_VECTOR_FLOAT32,
        length: 4,
        storage_binding: 1,
    };
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[0x4930, 0x4ac6]);
    let mut bindings = [NamedDependencyBinding::default(); 2];
    let binding_count = collect_programlet_dependency_bindings(&frames, 0, 0, &mut bindings)
        .expect("working-storage bindings fit");
    assert_eq!(binding_count, 2);
    assert_eq!(bindings[0].identity.storage_kind, BINDING_WORKING_STORAGE);
    assert_eq!(bindings[1].identity.storage_kind, BINDING_WORKING_STORAGE);
    assert_eq!(bindings[0].identity, bindings[1].identity);

    let mut nodes = [DependencyNode::EMPTY; 1];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    assert!(
        normalize_programlet_dependency_nodes(
            &[0u32; CODELET_WORDS],
            0,
            1,
            0,
            1,
            0,
            &names,
            &bindings[..binding_count],
            &mut nodes,
            &mut identities,
            &mut initially_fulfilled,
            &mut versions,
        )
        .expect("ambiguous storage aliases use sequential fallback")
        .is_none()
    );
}

/// A logical **channel**, Pyac compound `dwac hl6n` (OEWN
/// `n:06271913-n`, "a means of communication or access"), uses the Perlative
/// case `lwah` because the effects pass through that shared route.
#[test]
fn perlative_channel_bindings_order_only_actions_using_the_same_route() {
    const OUTPUT_A: u32 = 0x4930;
    const OUTPUT_B: u32 = 0x4ac6;
    const OUTPUT_C: u32 = 0x6844;
    const CHANNEL_A: u32 = 0x5c60;
    const CHANNEL_B: u32 = 0xa8a0;

    fn append_channel_action(words: &mut std::vec::Vec<u32>, channel: u32, output: u32) {
        append_sentence(
            words,
            &[
                NUMBER_QUOTE,
                1,
                ACCUSATIVE,
                NAME_TYPE,
                channel,
                PERLATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                output,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 5, 9, 11],
        );
    }

    let mut words = std::vec::Vec::new();
    append_channel_action(&mut words, CHANNEL_A, OUTPUT_A);
    append_channel_action(&mut words, CHANNEL_B, OUTPUT_B);
    append_channel_action(&mut words, CHANNEL_A, OUTPUT_C);

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..5].copy_from_slice(&[OUTPUT_A, OUTPUT_B, OUTPUT_C, CHANNEL_A, CHANNEL_B]);
    let mut bindings = [NamedDependencyBinding::default(); 5];
    for (index, slot) in [2, 7, 9].into_iter().enumerate() {
        bindings[index] = NamedDependencyBinding {
            name_offset: index as u32,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: slot,
            },
            value_kind: 0,
            writable: true,
        };
    }
    for (index, slot) in [(3, 0), (4, 1)] {
        bindings[index] = NamedDependencyBinding {
            name_offset: index as u32,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: slot,
            },
            value_kind: 0,
            writable: false,
        };
    }

    let mut nodes = [DependencyNode::EMPTY; 3];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        3,
        0,
        3,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("the sentence effects parse")
    .expect("the bounded channel-action region fits");

    assert!(nodes[..3].iter().all(|node| !node.opaque));
    assert!(nodes[..3].iter().all(|node| {
        let channel = node.channels[0];
        !node.reads[..node.read_count as usize].contains(&channel)
    }));
    assert_eq!(nodes[0].channel_count, 1);
    assert_eq!(nodes[1].channel_count, 1);
    assert_eq!(nodes[2].channels[0], nodes[0].channels[0]);
    assert_ne!(nodes[1].channels[0], nodes[0].channels[0]);

    let mut order = [0; 3];
    let mut wave_offsets = [0; 4];
    let mut edge_matrix = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];
    let wave_count = build_dependency_waves(
        &nodes,
        &identities[..shape.identity_count],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &mut order,
        &mut wave_offsets,
        &mut edge_matrix,
        &mut pending,
        &mut scheduled,
    )
    .expect("shared Perlative route orders its actions");

    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    fn channel_frame() -> ProgramletStack {
        let mut frames = initial_numeric_frame();
        frames.slots[0][9] = NumericLocalSlot {
            name_offset: 2,
            name_length: 1,
            kind: 1,
            value_kind: VALUE_UNSIGNED,
            ..NumericLocalSlot::EMPTY
        };
        frames.controls[0].argument_count = 2;
        frames.arguments[0] = ProgramletArgument {
            name_offset: 3,
            name_length: 1,
            value_kind: VALUE_UNSIGNED,
            ..ProgramletArgument::EMPTY
        };
        frames.arguments[1] = ProgramletArgument {
            name_offset: 4,
            name_length: 1,
            value_kind: VALUE_UNSIGNED,
            ..ProgramletArgument::EMPTY
        };
        frames
    }

    let mut sequential = channel_frame();
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }
    let mut scheduled = channel_frame();
    let mut execution_scratch = DependencyExecutionScratch::EMPTY;
    let executed = execute_scheduled_local_actions(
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
        &mut execution_scratch,
    )
    .expect("scheduled channel actions execute")
    .expect("named Perlative channel actions are schedulable");

    assert_eq!(executed.node_count, 3);
    assert_eq!(&execution_scratch.wave_offsets[..3], &[0, 2, 3]);
    for slot in [2, 7, 9] {
        assert_eq!(
            scheduled.slots[0][slot].value,
            sequential.slots[0][slot].value
        );
    }

    let mut unresolved_frames = channel_frame();
    unresolved_frames.controls[0].argument_count = 0;
    let mut unresolved_scratch = DependencyExecutionScratch::EMPTY;
    let unresolved = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut unresolved_frames,
        &mut unresolved_scratch,
    )
    .expect("unresolved channel declines dependency scheduling");
    assert!(unresolved.is_none());
}

#[test]
fn conditional_arms_keep_perlative_channels_out_of_value_reads() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    const ROUTE: u32 = 0x5c60;

    let tokens = [
        NUMBER_TYPE,
        NAME_TYPE,
        X,
        ACCUSATIVE,
        NUMBER_TYPE,
        NAME_TYPE,
        Y,
        SOURCE,
        TINY,
        CONDITIONAL,
        NUMBER_QUOTE,
        2,
        ACCUSATIVE,
        NUMBER_TYPE,
        NAME_TYPE,
        X,
        DESTINATION,
        NAME_TYPE,
        ROUTE,
        PERLATIVE,
        PLUS,
        DEONTIC,
        NUMBER_QUOTE,
        2,
        ACCUSATIVE,
        NUMBER_TYPE,
        NAME_TYPE,
        X,
        DESTINATION,
        NAME_TYPE,
        ROUTE,
        PERLATIVE,
        SUBTRACT,
        DEONTIC,
    ];
    let boundaries = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            matches!(
                *token,
                ACCUSATIVE | SOURCE | DESTINATION | PERLATIVE | CONDITIONAL | DEONTIC
            )
            .then_some(index)
        })
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let offset = chunk_index * (CODELET_WORDS - 1);
        let mut codelet = [0; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for slot in 0..chunk.len() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }

    let codelet_count = words.len() / CODELET_WORDS;
    let (token_count, _) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 0)
        .expect("conditional sentence boundaries");
    let view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(
        parse_programlet_dependency_sentence(&view, &mut sentence),
        0
    );
    let mut effects = super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::programlet_effects::derive_sentence_effects(&sentence, &view, &mut effects,),
        0
    );
    assert!(!effects.opaque);
    let channel = effects.references[..effects.reference_count]
        .iter()
        .find(|effect| effect.case_role == PERLATIVE)
        .expect("conditional branch route effect");
    assert_eq!(
        channel.access,
        super::super::programlet_effects::REFERENCE_CHANNEL
    );
    assert!(effects.references[..effects.reference_count].iter().all(
        |effect| !(effect.name.length == 1
            && view.token_unchecked(effect.name.start) == ROUTE
            && effect.access == super::super::programlet_effects::REFERENCE_READ)
    ));
}

#[test]
fn packet_effects_normalize_to_structural_versions_and_ready_waves() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    let mut name_words = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    name_words[0] = X;
    name_words[1] = Y;
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            value_kind: 0,
            writable: true,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 7,
            },
            value_kind: 0,
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 3];
    let mut identities = [VersionedBinding::default(); 8];
    let mut initially_fulfilled = [0; 4];
    let mut versions = [0; 2];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        3,
        0,
        3,
        0,
        &name_words,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("normalization succeeds")
    .expect("well-formed dependency region");
    assert_eq!(shape.node_count, 3);
    assert_eq!(shape.initially_fulfilled_count, 2);
    assert_eq!(versions, [1, 2]);

    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];
    let wave_count = build_dependency_waves(
        &nodes,
        &identities[..shape.identity_count],
        &[],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("normalized references form a DAG");
    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    let mut sequential = initial_numeric_frame();
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &name_words, &mut sequential);
    }

    let mut ready_queue = initial_numeric_frame();
    let mut execute_scratch = DependencyExecutionScratch::EMPTY;
    let executed = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &name_words,
        &mut ready_queue,
        &mut execute_scratch,
    )
    .expect("scheduled execution succeeds")
    .expect("the scalar region is schedulable");
    assert_eq!(executed.node_count, 3);
    assert_eq!(ready_queue.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(ready_queue.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(sequential.slots[0][2].value, 1);
    assert_eq!(sequential.slots[0][7].value, 4);
}

#[test]
fn dependency_wave_executor_receives_independent_actions_as_one_batch() {
    struct BatchExecutor {
        largest_batch: usize,
    }
    impl DependencyActionExecutor for BatchExecutor {
        fn execute_wave(
            &mut self,
            actions: &[ProgramletDependencyAction],
            results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            assert_eq!(actions.len(), results.len());
            self.largest_batch = self.largest_batch.max(actions.len());
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                *result = evaluate_programlet_dependency_action(*action);
            }
            Ok(())
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 1), (Y, 2)] {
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
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = BatchExecutor { largest_batch: 0 };

    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect("the worker evaluates each ready wave")
    .expect("the two independent actions are schedulable");

    assert_eq!(shape.node_count, 2);
    assert_eq!(executor.largest_batch, 2);
    assert_eq!(frames.slots[0][2].value, 1);
    assert_eq!(frames.slots[0][7].value, 2);
}

#[test]
fn pipelined_executor_dispatches_a_successor_before_an_unrelated_sibling_completes() {
    struct PendingAction {
        node_index: u32,
        action: ProgramletDependencyAction,
    }
    struct PipelinedExecutor {
        pending: std::vec::Vec<PendingAction>,
        events: std::vec::Vec<u32>,
    }
    impl DependencyActionExecutor for PipelinedExecutor {
        fn execute_wave(
            &mut self,
            _actions: &[ProgramletDependencyAction],
            _results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            panic!("the pipelined executor must not use the wave interface")
        }

        fn max_in_flight(&self) -> usize {
            2
        }

        fn submit_action(
            &mut self,
            node_index: u32,
            action: ProgramletDependencyAction,
        ) -> Result<(), u32> {
            self.events.push(100 + node_index);
            self.pending.push(PendingAction { node_index, action });
            Ok(())
        }

        fn wait_completion(
            &mut self,
            completion: &mut DependencyActionCompletion,
        ) -> Result<(), u32> {
            let selected = self
                .pending
                .iter()
                .position(|pending| pending.node_index == 0)
                .or_else(|| {
                    self.pending
                        .iter()
                        .position(|pending| pending.node_index == 2)
                })
                .unwrap_or(0);
            let pending = self.pending.remove(selected);
            self.events.push(200 + pending.node_index);
            completion.node_index = pending.node_index;
            completion.result = evaluate_programlet_dependency_action(pending.action);
            Ok(())
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    const Z: u32 = 0x4b19;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 1), (Y, 2)] {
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
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            Z,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[X, Y, Z]);
    let mut frames = initial_numeric_frame();
    frames.slots[0][3] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    let mut sequential = initial_numeric_frame();
    sequential.slots[0][3] = frames.slots[0][3];
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = PipelinedExecutor {
        pending: std::vec::Vec::new(),
        events: std::vec::Vec::new(),
    };

    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect("pipelined execution succeeds")
    .expect("the source dependency graph is schedulable");

    assert_eq!(shape.node_count, 3);
    assert_eq!(executor.events, [100, 101, 200, 102, 202, 201]);
    assert_eq!(frames.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(frames.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(frames.slots[0][3].value, sequential.slots[0][3].value);
}

#[test]
fn pipelined_failure_cancels_other_in_flight_actions() {
    struct PendingAction {
        node_index: u32,
        action: ProgramletDependencyAction,
    }
    struct PipelinedExecutor {
        pending: std::vec::Vec<PendingAction>,
        cancelled: std::vec::Vec<u32>,
    }
    impl DependencyActionExecutor for PipelinedExecutor {
        fn execute_wave(
            &mut self,
            _actions: &[ProgramletDependencyAction],
            _results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            panic!("the pipelined executor must not use the wave interface")
        }

        fn max_in_flight(&self) -> usize {
            2
        }

        fn submit_action(
            &mut self,
            node_index: u32,
            action: ProgramletDependencyAction,
        ) -> Result<(), u32> {
            self.pending.push(PendingAction { node_index, action });
            Ok(())
        }

        fn wait_completion(
            &mut self,
            completion: &mut DependencyActionCompletion,
        ) -> Result<(), u32> {
            let pending = self.pending.remove(0);
            completion.node_index = pending.node_index;
            completion.result = evaluate_programlet_dependency_action(pending.action);
            Ok(())
        }

        fn cancel_pending(&mut self) {
            self.cancelled
                .extend(self.pending.drain(..).map(|pending| pending.node_index));
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_QUOTE,
            0,
            INSTRUMENTAL,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            DIVIDE,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = PipelinedExecutor {
        pending: std::vec::Vec::new(),
        cancelled: std::vec::Vec::new(),
    };

    let error = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect_err("division by zero stops pipelined execution");

    assert_eq!(error, ERROR_DIVISION_BY_ZERO);
    assert_eq!(executor.cancelled, [1]);
    assert!(executor.pending.is_empty());
    assert_eq!(frames.slots[0][2].value, 0);
    assert_eq!(frames.slots[0][7].value, 0);
}

#[test]
fn atindex_context_does_not_block_dependency_scheduling_or_change_results() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_QUOTE,
            9,
            SEQUENCE_WAY,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            4,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);

    let mut sequential = initial_numeric_frame();
    execute_action(&words, 0, &names, &mut sequential);
    execute_action(&words, 1, &names, &mut sequential);

    let mut scheduled = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = SequentialDependencyActionExecutor;
    let shape = execute_scheduled_local_actions_with_executor(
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
        &mut executor,
    )
    .expect("contextual atindex allows dependency scheduling")
    .expect("both actions fit the dependency graph");

    assert_eq!(shape.node_count, 2);
    assert_eq!(scheduled.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(scheduled.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(scheduled.slots[0][2].value, 3);
    assert_eq!(scheduled.slots[0][7].value, 4);
}

#[test]
fn dependency_wave_is_not_partially_committed_when_a_worker_action_fails() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, numerator, denominator) in [(X, 6, 2), (Y, 1, 0)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                numerator,
                ACCUSATIVE,
                NUMBER_QUOTE,
                denominator,
                INSTRUMENTAL,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                DIVIDE,
                DEONTIC,
            ],
            &[2, 5, 9, 11],
        );
    }
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = SequentialDependencyActionExecutor;

    let error = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect_err("division by zero fails the whole wave");

    assert_eq!(error, ERROR_DIVISION_BY_ZERO);
    assert_eq!(frames.slots[0][2].value, 0);
    assert_eq!(frames.slots[0][7].value, 0);
}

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

#[test]
fn conditional_join_unions_predicate_and_branch_effects() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;

    fn append_long_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
        let boundaries = [
            NOMINATIVE,
            ACCUSATIVE,
            SOURCE,
            DESTINATION,
            CONDITIONAL,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
            let mut codelet = [0u32; CODELET_WORDS];
            codelet[0] = u32::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            words.extend(codelet);
        }
    }

    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 3), (Y, 5)] {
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
    append_long_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            SUBTRACT,
            DEONTIC,
        ],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            0x4c11,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[X, Y, 0x4c11]);
    let mut sequential = initial_numeric_frame();
    sequential.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_dependency_action_run(&words, 0, codelet_count));
    execute_action(&words, 0, &names, &mut sequential);
    execute_action(&words, 1, &names, &mut sequential);
    let (token_count, next) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 2)
        .expect("conditional sentence is well formed");
    assert_eq!(next, 4);
    let conditional_view = SentenceView::new(&words, 2, token_count);
    let mut conditional = ParsedSentence::empty();
    assert_eq!(
        parse_programlet_dependency_sentence(&conditional_view, &mut conditional),
        0
    );
    let arguments = array_at!(sequential.arguments, 0);
    let mut selected = ParsedSentence::empty();
    let mut has_selected_action = false;
    assert_eq!(
        programlet_branch(
            &conditional_view,
            &names,
            &arguments,
            &sequential.slots[0],
            &mut selected,
            &mut has_selected_action,
        ),
        0
    );
    assert!(has_selected_action);
    apply_programlet_number_action(&selected, &conditional_view, &names, &mut sequential, 0)
        .expect("the selected branch executes in source order");
    execute_action(&words, 4, &names, &mut sequential);

    let mut scheduled = initial_numeric_frame();
    scheduled.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions(
        &words,
        0,
        codelet_count,
        0,
        codelet_count,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
    )
    .expect("conditional effects form a valid graph")
    .expect("the same-destination conditional is schedulable");

    assert_eq!(shape.node_count, 4);
    assert_eq!(shape.step_count, 5);
    assert_eq!(&scratch.wave_offsets[..4], &[0, 2, 3, 4]);
    assert_eq!(scheduled.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(scheduled.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(scheduled.slots[0][2].value, 5);
    assert_eq!(scheduled.slots[0][7].value, 5);
    assert_eq!(scheduled.slots[0][12].value, sequential.slots[0][12].value);
    assert_eq!(scheduled.slots[0][12].value, 6);

    let mut under_budget = initial_numeric_frame();
    under_budget.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut under_budget_scratch = DependencyExecutionScratch::EMPTY;
    assert!(
        execute_scheduled_local_actions(
            &words,
            0,
            codelet_count,
            0,
            codelet_count,
            0,
            0,
            4,
            &names,
            &mut under_budget,
            &mut under_budget_scratch,
        )
        .expect("an over-budget graph declines scheduling")
        .is_none()
    );
    assert_eq!(under_budget.slots[0][2].value, 0);
    assert_eq!(under_budget.slots[0][7].value, 0);
    assert_eq!(under_budget.slots[0][12].value, 0);

    let mut false_words = words.clone();
    false_words[conditional_view.word_index(8)] = GIANT;
    let false_view = SentenceView::new(&false_words, 2, token_count);
    let mut sequential_false = initial_numeric_frame();
    sequential_false.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    execute_action(&false_words, 0, &names, &mut sequential_false);
    execute_action(&false_words, 1, &names, &mut sequential_false);
    let arguments = array_at!(sequential_false.arguments, 0);
    assert_eq!(
        programlet_branch(
            &false_view,
            &names,
            &arguments,
            &sequential_false.slots[0],
            &mut selected,
            &mut has_selected_action,
        ),
        0
    );
    assert!(has_selected_action);
    apply_programlet_number_action(&selected, &false_view, &names, &mut sequential_false, 0)
        .expect("the false arm executes in source order");
    execute_action(&false_words, 4, &names, &mut sequential_false);

    let mut scheduled_false = initial_numeric_frame();
    scheduled_false.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut false_scratch = DependencyExecutionScratch::EMPTY;
    assert!(
        execute_scheduled_local_actions(
            &false_words,
            0,
            codelet_count,
            0,
            codelet_count,
            0,
            0,
            32,
            &names,
            &mut scheduled_false,
            &mut false_scratch,
        )
        .expect("false-branch dependency graph is valid")
        .is_some()
    );
    assert_eq!(
        scheduled_false.slots[0][2].value,
        sequential_false.slots[0][2].value
    );
    assert_eq!(
        scheduled_false.slots[0][12].value,
        sequential_false.slots[0][12].value
    );
    assert_eq!(scheduled_false.slots[0][2].value, 1);
    assert_eq!(scheduled_false.slots[0][12].value, 2);

    let mut different_targets = false_words.clone();
    different_targets[false_view.word_index(24)] = Y;
    let mut rejected = initial_numeric_frame();
    rejected.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut rejected_scratch = DependencyExecutionScratch::EMPTY;
    assert!(
        execute_scheduled_local_actions(
            &different_targets,
            0,
            codelet_count,
            0,
            codelet_count,
            0,
            0,
            32,
            &names,
            &mut rejected,
            &mut rejected_scratch,
        )
        .expect("a mismatched branch write set falls back")
        .is_none()
    );
    assert_eq!(rejected.slots[0][2].value, 0);
}

#[test]
fn main_programlet_path_schedules_independent_actions_and_rejects_invalid_fe_layouts() {
    struct BatchExecutor {
        largest_batch: usize,
    }
    impl DependencyActionExecutor for BatchExecutor {
        fn execute_wave(
            &mut self,
            actions: &[ProgramletDependencyAction],
            results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            self.largest_batch = self.largest_batch.max(actions.len());
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                *result = evaluate_programlet_dependency_action(*action);
            }
            Ok(())
        }
    }

    const ROUTINE: u32 = 0xaa90;
    const INPUT: u32 = 0x4930;
    const OUTPUT: u32 = 0x4ac6;
    const LEFT: u32 = 0xa8a0;
    const RIGHT: u32 = 0x6844;
    let mut words = std::vec::Vec::new();

    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            ROUTINE,
            NOMINATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            INPUT,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            CEREMONY,
            MOOD_DEFINITION,
        ],
    );
    for (name, initial) in [(LEFT, 0), (RIGHT, 0)] {
        append_program_sentence(
            &mut words,
            &[
                NAME_TYPE,
                name,
                NOMINATIVE,
                NUMBER_QUOTE,
                initial,
                ACCUSATIVE,
                NAME_TYPE,
                VARIABLE,
                ESSIVE,
                NUMBER_VERB,
                REALIS,
            ],
        );
    }
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            5,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            RIGHT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            RIGHT,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(&mut words, &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN]);
    append_program_sentence(
        &mut words,
        &[NAME_TYPE, ROUTINE, NOMINATIVE, CEREMONY, MOOD_PARAGRAPH],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            10,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            ROUTINE,
            DEONTIC,
        ],
    );

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_dependency_action_run(&words, 0, codelet_count));
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut sequential_frames = ProgramletStack::EMPTY;
    let mut sequential_working = WorkingStorageView::new(&[], &[], &mut []);
    let sequential =
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &words,
            0,
            codelet_count,
            64,
            &directory,
            0,
            &storage,
            &mut sequential_working,
            &mut sequential_symbols,
            &mut sequential_frames,
        );
    let mut scheduled_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut scheduled_frames = ProgramletStack::EMPTY;
    let mut scheduled_working = WorkingStorageView::new(&[], &[], &mut []);
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = BatchExecutor { largest_batch: 0 };
    let scheduled = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
        &words,
        0,
        codelet_count,
        64,
        &directory,
        0,
        &storage,
        &mut scheduled_working,
        &mut scheduled_symbols,
        &mut scheduled_frames,
        &mut scratch,
        &mut executor,
    );

    assert_eq!(sequential.error, 0, "{sequential:?}");
    assert_eq!(scheduled.error, 0, "{scheduled:?}");
    assert_eq!(scheduled.value_kind, sequential.value_kind);
    assert_eq!(scheduled.values, sequential.values);
    assert_eq!(scheduled.values[0], 7);
    assert_eq!(&scratch.wave_offsets[..3], &[0, 2, 3]);
    assert_eq!(scratch.order[..3], [0, 1, 2]);
    assert_eq!(executor.largest_batch, 2);

    let mut early_return_words = words.clone();
    let mut unreachable_sentences = std::vec::Vec::new();
    append_program_sentence(
        &mut unreachable_sentences,
        &[
            NUMBER_QUOTE,
            4,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut unreachable_sentences,
        &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN],
    );
    let close_offset = 7 * CODELET_WORDS;
    early_return_words.splice(close_offset..close_offset, unreachable_sentences);

    let early_return_codelet_count = early_return_words.len() / CODELET_WORDS;
    let mut early_return_directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(
        &early_return_words,
        0,
        early_return_codelet_count,
        &mut early_return_directory,
    )
    .expect("routine with unreachable post-return sentences still indexes");
    let mut early_return_sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut early_return_sequential_frames = ProgramletStack::EMPTY;
    let mut early_return_sequential_working = WorkingStorageView::new(&[], &[], &mut []);
    let early_return_sequential =
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &early_return_words,
            0,
            early_return_codelet_count,
            64,
            &early_return_directory,
            0,
            &storage,
            &mut early_return_sequential_working,
            &mut early_return_sequential_symbols,
            &mut early_return_sequential_frames,
        );
    let mut early_return_scheduled_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut early_return_scheduled_frames = ProgramletStack::EMPTY;
    let mut early_return_scheduled_working = WorkingStorageView::new(&[], &[], &mut []);
    let mut early_return_scratch = DependencyExecutionScratch::EMPTY;
    let mut early_return_executor = BatchExecutor { largest_batch: 0 };
    let early_return_scheduled = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
        &early_return_words,
        0,
        early_return_codelet_count,
        64,
        &early_return_directory,
        0,
        &storage,
        &mut early_return_scheduled_working,
        &mut early_return_scheduled_symbols,
        &mut early_return_scheduled_frames,
        &mut early_return_scratch,
        &mut early_return_executor,
    );
    assert_eq!(
        early_return_sequential.error, 0,
        "{early_return_sequential:?}"
    );
    assert_eq!(early_return_sequential.values[0], 7);
    assert_eq!(early_return_scheduled.error, ERROR_EXCESS_RETURN);
    assert_eq!(early_return_executor.largest_batch, 0);
}

#[test]
fn terminal_return_scan_accepts_a_conditional_action_sentence() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;

    fn append_long_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
        let boundaries = [
            NOMINATIVE,
            ACCUSATIVE,
            SOURCE,
            DESTINATION,
            CONDITIONAL,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
            let mut codelet = [0u32; CODELET_WORDS];
            codelet[0] = u32::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            words.extend(codelet);
        }
    }

    let mut words = std::vec::Vec::new();
    append_long_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            SUBTRACT,
            DEONTIC,
        ],
    );
    append_program_sentence(&mut words, &[NAME_TYPE, X, NOMINATIVE, MOOD_RETURN]);
    append_program_sentence(
        &mut words,
        &[NAME_TYPE, Y, NOMINATIVE, CEREMONY, MOOD_PARAGRAPH],
    );

    let codelet_count = words.len() / CODELET_WORDS;
    assert_eq!(
        super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &words,
            0,
            codelet_count,
            0,
            codelet_count,
        ),
        Ok(())
    );
}

#[test]
fn v1_return_layout_requires_exactly_one_terminal_fe() {
    const ROUTINE: u32 = 0xaa90;
    const OUTPUT: u32 = 0x4ac6;

    let mut no_return = std::vec::Vec::new();
    append_program_sentence(
        &mut no_return,
        &[NAME_TYPE, ROUTINE, NOMINATIVE, CEREMONY, MOOD_PARAGRAPH],
    );
    let no_return_count = no_return.len() / CODELET_WORDS;
    assert_eq!(
        super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &no_return,
            0,
            no_return_count,
            0,
            no_return_count,
        ),
        Err(ERROR_INADEQUATE_RETURN)
    );

    let mut nonterminal_return = std::vec::Vec::new();
    append_program_sentence(
        &mut nonterminal_return,
        &[NUMBER_QUOTE, 7, NOMINATIVE, MOOD_RETURN],
    );
    append_program_sentence(
        &mut nonterminal_return,
        &[NUMBER_QUOTE, 8, NOMINATIVE, REALIS],
    );
    append_program_sentence(
        &mut nonterminal_return,
        &[NAME_TYPE, ROUTINE, NOMINATIVE, CEREMONY, MOOD_PARAGRAPH],
    );
    let nonterminal_return_count = nonterminal_return.len() / CODELET_WORDS;
    assert_eq!(
        super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &nonterminal_return,
            0,
            nonterminal_return_count,
            0,
            nonterminal_return_count,
        ),
        Err(ERROR_INADEQUATE_RETURN)
    );

    let mut multiple_returns = std::vec::Vec::new();
    for _ in 0..2 {
        append_program_sentence(
            &mut multiple_returns,
            &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN],
        );
    }
    append_program_sentence(
        &mut multiple_returns,
        &[NAME_TYPE, ROUTINE, NOMINATIVE, CEREMONY, MOOD_PARAGRAPH],
    );
    let multiple_return_count = multiple_returns.len() / CODELET_WORDS;
    assert_eq!(
        super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &multiple_returns,
            0,
            multiple_return_count,
            0,
            multiple_return_count,
        ),
        Err(ERROR_EXCESS_RETURN)
    );
}

#[test]
fn return_error_words_pack_their_pyac_compounds() {
    fn spelling(word: u16) -> std::string::String {
        let mut bytes = [0; 8];
        let length = super::super::word_code::decode(word, &mut bytes)
            .expect("error word is a valid Pyac identity");
        std::string::String::from_utf8(bytes[..length].to_vec()).expect("glyph word is UTF-8")
    }

    assert_eq!(ERROR_EXCESS_RETURN, pack_error_word_pair(0x2c62, 0xa828));
    assert_eq!(
        ERROR_INADEQUATE_RETURN,
        pack_error_word_pair(0xabc4, 0xa828)
    );
    assert_eq!(
        std::format!(
            "{} {}",
            spelling((ERROR_EXCESS_RETURN >> 16) as u16),
            spelling(ERROR_EXCESS_RETURN as u16)
        ),
        "klok hwit"
    );
    assert_eq!(
        std::format!(
            "{} {}",
            spelling((ERROR_INADEQUATE_RETURN >> 16) as u16),
            spelling(ERROR_INADEQUATE_RETURN as u16)
        ),
        "pret hwit"
    );
}
