use super::*;

#[test]
fn dative_case_round_trips_as_a_sentence_field() {
    let fields = [EncodeField {
        case: DATIVE,
        value: &[0x6909],
    }];
    let sentence = EncodeSentence {
        fields: &fields,
        verb: &[0x6909],
        mood: REALIS,
    };

    assert_eq!(validate_encode(&sentence), Ok(()));
    let codelets = Codelets::new(&sentence).collect::<std::vec::Vec<_>>();
    let words = codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied())
        .collect::<std::vec::Vec<_>>();
    let (decoded, consumed) =
        decode_sentence(&words, codelets.len(), 0).expect("encoded dative sentence decodes");

    assert_eq!(consumed, 4);
    assert!(decoded.field(DATIVE).is_some());
    assert_eq!(decoded.mood(), REALIS);
}

#[test]
fn every_grammar_case_word_round_trips_as_a_sentence_field() {
    for &case in GRAMMATICAL_CASE_WORDS {
        let fields = [EncodeField {
            case,
            value: &[0x6909],
        }];
        let sentence = EncodeSentence {
            fields: &fields,
            verb: &[0x6909],
            mood: REALIS,
        };

        assert_eq!(validate_encode(&sentence), Ok(()), "case 0x{case:04x}");
        let codelets = Codelets::new(&sentence).collect::<std::vec::Vec<_>>();
        let words = codelets
            .iter()
            .flat_map(|codelet| codelet.iter().copied())
            .collect::<std::vec::Vec<_>>();
        let (decoded, _) = decode_sentence(&words, codelets.len(), 0)
            .unwrap_or_else(|error| panic!("case 0x{case:04x}: decode error {error}"));

        assert!(decoded.field(case).is_some(), "case 0x{case:04x}");
        assert_eq!(decoded.mood(), REALIS, "case 0x{case:04x}");
    }
}
