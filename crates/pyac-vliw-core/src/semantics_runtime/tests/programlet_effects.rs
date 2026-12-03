use super::*;

#[test]
fn output_destination_writes_and_sequence_toindex_reads() {
    assert_eq!(
        super::super::programlet_effects::case_access(DESTINATION, false),
        Some(super::super::programlet_effects::REFERENCE_WRITE)
    );
    assert_eq!(
        super::super::programlet_effects::case_access(TO_INDEX, false),
        Some(super::super::programlet_effects::REFERENCE_READ)
    );
}

#[test]
fn derives_named_reads_and_writes_without_turning_toindex_into_an_output() {
    let tokens = [
        NAME_TYPE,
        0x4ac6, // `nrup`
        TO_INDEX,
        NAME_TYPE,
        0xeb0b, // `lyec`
        SOURCE,
        NAME_TYPE,
        0x4930, // `hnap`
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[2, 5, 8, 10]);
    let sentence_view = SentenceView::new(&words, 0, tokens.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&sentence_view, &mut sentence), 0);

    let mut effects = super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::programlet_effects::derive_sentence_effects(
            &sentence,
            &sentence_view,
            &mut effects,
        ),
        0
    );
    assert!(!effects.opaque);
    assert_eq!(effects.reference_count, 3);

    let toindex = effects
        .references
        .iter()
        .find(|effect| effect.case_role == TO_INDEX)
        .expect("toindex bound is a named read");
    assert_eq!(
        toindex.access,
        super::super::programlet_effects::REFERENCE_READ
    );
    assert_eq!(toindex.name.length, 1);

    let destination = effects
        .references
        .iter()
        .find(|effect| effect.case_role == DESTINATION)
        .expect("destination is the output reference");
    assert_eq!(
        destination.access,
        super::super::programlet_effects::REFERENCE_WRITE
    );
}

#[test]
fn sequence_way_atindex_is_contextual_and_adds_no_dependency_effect() {
    use super::super::programlet_effects::{REFERENCE_READ, REFERENCE_WRITE};

    let tokens = [
        NUMBER_QUOTE,
        3,
        SEQUENCE_WAY,
        NAME_TYPE,
        0x4ac6, // `nrup`
        SOURCE,
        NAME_TYPE,
        0x4930, // `hnap`
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[2, 5, 8, 10]);
    let view = SentenceView::new(&words, 0, tokens.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut effects = super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::programlet_effects::derive_sentence_effects(&sentence, &view, &mut effects),
        0
    );
    assert!(
        !effects.opaque,
        "atindex supplies context, not a value dependency"
    );
    assert_eq!(effects.reference_count, 2);
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| effect.case_role == SOURCE && effect.access == REFERENCE_READ)
    );
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| effect.case_role == DESTINATION && effect.access == REFERENCE_WRITE)
    );
    assert!(
        !effects.references[..effects.reference_count]
            .iter()
            .any(|effect| effect.case_role == SEQUENCE_WAY)
    );
}

#[test]
fn sequence_way_binding_is_a_dependency_read() {
    use super::super::programlet_effects::{REFERENCE_READ, REFERENCE_WRITE};

    const INDEX: u32 = 0x9a31;
    const OUTPUT: u32 = 0x9a32;
    let tokens = [
        NAME_TYPE,
        INDEX,
        SEQUENCE_WAY,
        NUMBER_QUOTE,
        5,
        ACCUSATIVE,
        NAME_TYPE,
        OUTPUT,
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[2, 5, 8, 10]);
    let view = SentenceView::new(&words, 0, tokens.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut effects = super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::programlet_effects::derive_sentence_effects(&sentence, &view, &mut effects,),
        0
    );
    assert!(!effects.opaque);
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == SEQUENCE_WAY && effect.access == REFERENCE_READ })
    );
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == DESTINATION && effect.access == REFERENCE_WRITE })
    );
}

#[test]
fn projection_effects_mark_current_loop_index_as_a_disjoint_output_lane() {
    const INPUT: u32 = 0x4ac6;
    const OUTPUT: u32 = 0x4930;
    let tokens = [
        NAME_TYPE,
        INPUT,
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
        0x0d62,
        0x8944,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[2, 5, 11, 14]);
    let sentence_view = SentenceView::new(&words, 0, tokens.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&sentence_view, &mut sentence), 0);

    let mut effects = super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::programlet_effects::derive_sentence_effects(
            &sentence,
            &sentence_view,
            &mut effects,
        ),
        0
    );
    assert!(!effects.opaque);
    assert!(effects.loop_index_read);
    assert_eq!(effects.reference_count, 2);

    let input = effects
        .references
        .iter()
        .find(|effect| effect.case_role == ACCUSATIVE)
        .expect("projection input is a named read");
    assert_eq!(
        input.access,
        super::super::programlet_effects::REFERENCE_READ
    );

    let output = effects
        .references
        .iter()
        .find(|effect| effect.case_role == DESTINATION)
        .expect("projection output is a named write");
    assert_eq!(
        output.access,
        super::super::programlet_effects::REFERENCE_WRITE
    );
    assert_eq!(
        output.lane,
        super::super::programlet_effects::LANE_CURRENT_LOOP_INDEX
    );
}

#[test]
fn nominative_is_a_write_only_when_declaring_a_binding() {
    use super::super::programlet_effects::{
        REFERENCE_CHANNEL, REFERENCE_READ, REFERENCE_WRITE, case_access,
    };

    assert_eq!(case_access(NOMINATIVE, true), Some(REFERENCE_WRITE));
    assert_eq!(case_access(NOMINATIVE, false), Some(REFERENCE_READ));
    assert_eq!(case_access(FROM_INDEX, true), Some(REFERENCE_READ));
    assert_eq!(case_access(TO_INDEX, true), Some(REFERENCE_READ));
    assert_eq!(case_access(PERLATIVE, true), Some(REFERENCE_CHANNEL));
    assert_eq!(case_access(SEQUENCE_WAY, true), Some(REFERENCE_READ));
}

#[test]
fn accumulator_arithmetic_reads_its_destination_only_without_source() {
    use super::super::programlet_effects::{
        REFERENCE_READ, REFERENCE_WRITE, SentenceEffects, derive_sentence_effects,
    };

    let tokens = [
        NUMBER_QUOTE,
        1,
        ACCUSATIVE,
        NAME_TYPE,
        0x4930, // `hnap`
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[2, 5, 7]);
    let view = SentenceView::new(&words, 0, tokens.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut effects = SentenceEffects::EMPTY;
    assert_eq!(derive_sentence_effects(&sentence, &view, &mut effects), 0);
    assert_eq!(effects.reference_count, 2);
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == DESTINATION && effect.access == REFERENCE_READ })
    );
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == DESTINATION && effect.access == REFERENCE_WRITE })
    );

    let with_source = [
        NUMBER_QUOTE,
        1,
        ACCUSATIVE,
        NAME_TYPE,
        0x4ac6, // `nrup`
        SOURCE,
        NAME_TYPE,
        0x4930, // `hnap`
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &with_source, &[2, 5, 8, 10]);
    let view = SentenceView::new(&words, 0, with_source.len());
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);
    assert_eq!(derive_sentence_effects(&sentence, &view, &mut effects), 0);
    assert_eq!(effects.reference_count, 2);
    assert!(
        !effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == DESTINATION && effect.access == REFERENCE_READ })
    );
    assert!(
        effects.references[..effects.reference_count]
            .iter()
            .any(|effect| { effect.case_role == DESTINATION && effect.access == REFERENCE_WRITE })
    );
}

#[test]
fn vector_arithmetic_derives_whole_vector_case_reads_and_write() {
    use super::super::dependency_normalizer::is_supported_local_action;
    use super::super::programlet_effects::{
        LANE_WHOLE_VALUE, REFERENCE_READ, REFERENCE_WRITE, SentenceEffects, derive_sentence_effects,
    };

    let input = 0x4ac6;
    let other = 0x4930;
    let output = 0x6844;
    let tokens = [
        FLOAT_CLASS,
        VECTOR_GRAMMAR,
        input,
        SOURCE,
        FLOAT_CLASS,
        VECTOR_GRAMMAR,
        other,
        COMITATIVE,
        FLOAT_CLASS,
        VECTOR_GRAMMAR,
        output,
        DESTINATION,
        PLUS,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_sentence(&mut words, &tokens, &[3, 7, 11, 13]);
    let token_count = tokens.len();
    let view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut effects = SentenceEffects::EMPTY;
    assert_eq!(derive_sentence_effects(&sentence, &view, &mut effects), 0);
    assert!(!effects.opaque);
    assert_eq!(effects.reference_count, 3);
    for (case_role, access, expected_name) in [
        (SOURCE, REFERENCE_READ, input),
        (COMITATIVE, REFERENCE_READ, other),
        (DESTINATION, REFERENCE_WRITE, output),
    ] {
        let effect = effects.references[..effects.reference_count]
            .iter()
            .find(|effect| effect.case_role == case_role)
            .expect("each vector case has a derived effect");
        assert_eq!(effect.access, access);
        assert_eq!(effect.value_kind, VALUE_VECTOR_FLOAT);
        assert_eq!(effect.lane, LANE_WHOLE_VALUE);
        assert_eq!(view.token_unchecked(effect.name.start), expected_name);
    }
    assert!(
        is_supported_local_action(&sentence, &view),
        "the vector action signature is admitted; runtime slots are checked before dispatch"
    );
}
