//! Which vector actions the normalizer accepts: structural support and runtime inline eligibility must agree, and aliased working storage declines scheduling.

use super::*;

#[test]
fn vector_dependency_shape_and_runtime_eligibility_stay_aligned() {
    use super::super::super::dependency_normalizer::is_supported_local_action;
    use super::super::super::programlet_actions::programlet_vector_dependency_is_inline;
    use super::super::super::programlet_vector_actions::{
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
    use super::super::super::dependency_normalizer::is_supported_local_action;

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
    assert!(normalize_programlet_dependency_nodes(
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
    .is_none());
}
