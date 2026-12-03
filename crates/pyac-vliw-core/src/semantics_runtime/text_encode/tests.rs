//! Word-boundary rules, checked against the shapes the parser derives.
use super::super::text_encode::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cv_word_is_two_glyphs() {
        assert_eq!(first_word_length(b"doka"), Some(2));
    }

    #[test]
    fn a_cvt_word_is_three_glyphs() {
        assert_eq!(first_word_length(b"no7ka"), Some(3));
    }

    #[test]
    fn a_ccvc_word_is_four_glyphs() {
        assert_eq!(first_word_length(b"plustu"), Some(4));
    }

    #[test]
    fn a_ccvt_word_is_five_glyphs() {
        assert_eq!(first_word_length(b"kse7m"), Some(5));
    }

    #[test]
    fn a_vowel_initial_word_asks_the_caller_to_advance() {
        assert_eq!(first_word_length(b"ipla"), Some(0));
    }

    #[test]
    fn separators_are_not_letters() {
        assert!(!is_letter(b' '));
        assert!(is_letter(b'k'));
        assert!(is_letter(b'a'));
        assert!(is_letter(b'7'));
    }

    /// The record head is the word noun class `wo`, and the key runs to the closing
    /// nominative `na`.
    ///
    /// A key can spell a grammar word: `gi`, `na`, `wo`, `li`. As a key it is data,
    /// so it must not carry a boundary — only the closing `na` does. The decoder
    /// relies on that exactly: `take_record_subject` finds the first *boundary*, not
    /// the first `na` value, which is what makes key `na` representable at all.
    ///
    /// These are the four cases the reference volume actually contains
    /// (`dictionary/reference.pyac` has one entry each for `gi`, `na`, `wo`).
    #[test]
    fn a_record_key_can_spell_a_grammar_word() {
        // (key text as the renderer writes it, expected key words, why)
        //
        // `wo` quotes what follows, so no second `wo` is needed for any of these.
        // Key `na` is `wo na na` — the first `na` is the quoted key, the second
        // closes the head. Two unquoted `na` in one sentence would be malformed.
        let cases: [(&str, [u32; 1], &str); 4] = [
            ("wo na na", [0x24de], "the key is the nominative case word"),
            ("wo wo na", [0x30be], "the key is the word quote itself"),
            ("wo gi na", [0x225e], "the key is the name noun class"),
            ("wo li na", [0x217e], "the key is the realis mood"),
        ];
        for (text, expected_key, why) in cases {
            let mut codelets = [[0u32; CODELET_WIDTH]; 4];
            let count = encode_sentence(text, &mut codelets).expect("a record key encodes");
            assert_eq!(count, 1, "{why}: one codelet");

            // The codelet is: `wo` head, then the key word, then the closer `na`.
            // The escape emits no word, so this holds for the escaped spelling too.
            let payload = &codelets[0][1..=3];
            assert_eq!(payload[0], 0x30be, "{why}: `wo` is the head");
            assert_eq!(payload[1], expected_key[0], "{why}: the key word follows");
            assert_eq!(payload[2], 0x24de, "{why}: `na` closes the head");

            // The key word is data, so its slot carries no boundary; the closer does.
            assert_eq!(
                codelets[0][0] & (1 << 2),
                0,
                "{why}: a key word is data, so it carries no boundary"
            );
            assert_ne!(
                codelets[0][0] & (1 << 3),
                0,
                "{why}: the closer carries the boundary, which is how the key ends"
            );
        }
    }

    #[test]
    fn word_quote_takes_a_multiword_typed_value_to_its_case_suffix() {
        let mut value = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo gi bluh ka plus li", &mut value).expect("typed value");
        assert_eq!(count, 1);
        assert_eq!(
            value[0][2],
            u32::from(crate::word_code::encode("gi").unwrap())
        );
        assert_eq!(
            value[0][3],
            u32::from(crate::word_code::encode("bluh").unwrap())
        );
        assert_ne!(value[0][0] & (1 << 4), 0, "ka closes the typed value");
        assert_ne!(value[0][0] & (1 << 6), 0, "li closes the sentence");

        let mut grammar_type = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo do ka plus li", &mut grammar_type)
            .expect("a grammar word can name the typed value");
        assert_eq!(count, 1);
        assert_eq!(grammar_type[0][1], 0x30be, "wo opens the typed value");
        assert_eq!(grammar_type[0][2], 0x327e, "do is the quoted type word");
        assert_ne!(
            grammar_type[0][0] & (1 << 3),
            0,
            "ka closes the typed value"
        );

        let mut compound_grammar_type = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo gi wo do ka plus li", &mut compound_grammar_type)
            .expect("each grammar word in a compound type can be quoted");
        assert_eq!(count, 1);
        assert_eq!(
            &compound_grammar_type[0][1..=4],
            &[0x30be, 0x225e, 0x327e, 0x245e]
        );

        let mut quoted_word_type = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo gi wo wo ka plus li", &mut quoted_word_type)
            .expect("the quote word can itself name a typed value");
        assert_eq!(count, 1);
        assert_eq!(
            &quoted_word_type[0][1..=4],
            &[0x30be, 0x225e, 0x30be, 0x245e]
        );

        let mut case_type = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo ka ka plus li", &mut case_type)
            .expect("a case word can name a quoted type");
        assert_eq!(count, 1);
        assert_eq!(case_type[0][2], 0x245e, "the first ka is the type word");
        assert_ne!(
            case_type[0][0] & (1 << 3),
            0,
            "the second ka closes the value"
        );

        let mut key = [[0u32; CODELET_WIDTH]; 4];
        let count =
            encode_sentence("wo gi bluh na tlat kwon ksuh", &mut key).expect("compound key");
        assert_eq!(count, 1);
        assert_eq!(
            key[0][2],
            u32::from(crate::word_code::encode("gi").unwrap())
        );
        assert_eq!(
            key[0][3],
            u32::from(crate::word_code::encode("bluh").unwrap())
        );
        assert_ne!(key[0][0] & (1 << 4), 0, "na closes the entry key");
        assert_eq!(key[0][0] & (1 << 2), 0, "the name word is key data");
        assert_eq!(key[0][0] & (1 << 3), 0, "the second word is key data");
    }

    #[test]
    fn uppercase_q_word_codec_glyph_is_accepted_by_glyph_parser() {
        let word = crate::word_code::encode("Qyis").expect("Q is a codec consonant");
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        assert_eq!(encode_sentence("Qyis li", &mut codelets), Ok(1));
        assert_eq!(codelets[0][1], u32::from(word));
    }

    #[test]
    fn a_typed_word_value_is_not_mistaken_for_a_record_head() {
        // The following accusative `ka` distinguishes this typed word value from
        // `wo <key> na`, which is a dictionary record head.
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("wo do ka hgaf hfam li", &mut codelets)
            .expect("typed word field encodes");
        assert_eq!(count, 1);
        assert_eq!(
            &codelets[0][1..=6],
            &[0x30be, 0x327e, 0x245e, 0xc990, 0x0960, 0x217e]
        );
        assert_eq!(codelets[0][0] & (1 << 2), 0, "the typed root is data");
        assert_ne!(
            codelets[0][0] & (1 << 3),
            0,
            "the accusative closes its field"
        );
        assert_ne!(
            codelets[0][0] & (1 << 6),
            0,
            "the realis mood closes the row"
        );
    }

    /// **Verbs are optional for copula sentences.** A sentence is a verb then a
    /// mood, and the verb may be zero words long.
    ///
    /// This guards against the old parser restriction that allowed an empty verb
    /// only under `MOOD_RETURN` (`fe`). Copula sentences may omit the verb under any
    /// mood; `fe` marks return and does not own the general zero-verb rule.
    #[test]
    fn a_copula_sentence_needs_no_verb() {
        // `syan na li` — a subject, its case, and the mood. Nothing between.
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("syan na li", &mut codelets).expect("a copula encodes");
        let mut words = std::vec::Vec::new();
        for codelet in &codelets[..count] {
            words.extend_from_slice(codelet);
        }
        let (decoded, _) = crate::decode_sentence(&words, count, 0).expect("decodes");
        assert_eq!(decoded.mood(), 0x217e, "realis closes it");
        assert_eq!(decoded.fields().len(), 1, "the subject is the only field");
        assert_eq!(
            decoded.verb().1,
            0,
            "the verb is zero words long — a copula asserts without a verb"
        );

        // The same shape under a mood that used to require one.
        let mut deontic = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("syan na tu", &mut deontic).expect("a copula encodes");
        let mut words = std::vec::Vec::new();
        for codelet in &deontic[..count] {
            words.extend_from_slice(codelet);
        }
        let (decoded, _) = crate::decode_sentence(&words, count, 0).expect("decodes");
        assert_eq!(decoded.verb().1, 0, "and under deontic too");
    }

    #[test]
    fn assigned_compositional_case_words_are_grammar() {
        // Reused cells share the same case identity; all 36 compositional
        // cells now have assigned case words.
        const CASES: &[u32] = &[
            0x24de, 0x245e, 0x255e, 0x28be, 0x215e, 0x243e, 0x207e, 0x287e, 0x490f, 0x4927, 0x414f,
            0x267e, 0x2d5e, 0x265e, 0x313e, 0x4127, 0x4957, 0x4157, 0x615f, 0x415f, 0x495f, 0x594f,
            0x5c8f, 0x8257, 0x480f, 0x4e4f, 0x5957, 0x4757, 0x5f17, 0x453e, 0x4937, 0x6157, 0x6357,
            0x5117, 0x5127, 0x5067, 0x4baf, 0x6127, 0x5167, 0x619f, 0x598f,
        ];
        for &case in CASES {
            assert!(is_grammar(case as u16), "case HNUC 0x{case:04x} is grammar");
        }

        const ASSIGNED_GRID_WORDS: &[(&str, u16)] = &[
            ("so", 0x313e),
            ("ga", 0x265e),
            ("ma", 0x243e),
            ("twah", 0x4957),
            ("lwah", 0x495f),
            ("twih", 0x4157),
            ("lwih", 0x415f),
            ("sweh", 0x594f),
            ("pwih", 0x4127),
            ("bveh", 0x5c8f),
            ("tsiih", 0x8257),
            ("myah", 0x480f),
            ("srah", 0x4e4f),
            ("tweh", 0x5957),
            ("txih", 0x4757),
            ("swih", 0x414f),
            ("kxeh", 0x5f17),
            ("mwah", 0x490f),
            ("yi", 0x207e),
            ("sai", 0x453e),
            ("pwah", 0x4927),
            ("nwah", 0x4937),
            ("twoh", 0x6157),
            ("lwoh", 0x615f),
            ("kwuh", 0x5117),
            ("pwuh", 0x5127),
            ("fyuh", 0x5067),
            ("jlah", 0x4baf),
            ("pwoh", 0x6127),
            ("fwuh", 0x5167),
            ("dwoh", 0x619f),
            ("bweh", 0x598f),
        ];
        for &(spelling, expected) in ASSIGNED_GRID_WORDS {
            assert_eq!(
                crate::word_code::encode(spelling).expect("case spelling encodes"),
                expected,
                "the case spelling has its documented HNUC: {spelling}"
            );
            assert!(is_grammar(expected), "case spelling is grammar: {spelling}");
        }

        // Sequence-way has its own vocabulary-backed case identity.
        assert_eq!(crate::word_code::encode("pwoh"), Ok(0x6127));
        assert_eq!(crate::word_code::encode("pweh"), Ok(0x5927));
        assert_eq!(crate::word_code::encode("jlah"), Ok(0x4baf));
        assert_eq!(crate::word_code::encode("fwuh"), Ok(0x5167));
        assert!(
            is_grammar(0x6357),
            "tloh remains the Quantity multiplicative case"
        );
        assert!(
            is_grammar(0x4e4f),
            "srah is the time-destination `until` case"
        );
    }

    #[test]
    fn source_gloss_index_uses_sequence_way_case() {
        assert_eq!(crate::word_code::encode("pwoh"), Ok(0x6127));
        assert!(is_grammar(0x6127));
        assert_eq!(crate::word_code::encode("lwoh"), Ok(0x615f));
        assert!(is_grammar(0x615f));
        assert_eq!(crate::word_code::encode("c3"), Ok(0x3dbe));
        assert!(!is_grammar(0x3dbe));
    }

    /// A dependent clause is `la … ko` around a sub-sentence. The marker words are
    /// grammar, not payload, and the clause's own case and mood words still carry
    /// their boundary bits — the decoder skips those boundaries by tracking depth
    /// (`parse_with_clauses`), so the bits must still be written for the codelet to
    /// match the shape the hand-built fixtures use.
    ///
    /// Expected words come from `programlet_conditionals`' `not_truth` fixture,
    /// whose summary word is `0x02a9`.
    #[test]
    fn a_dependent_clause_encodes_its_markers_and_tail() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("la syan ka blu7n li ko ka no tu", &mut codelets)
            .expect("a clause is encodable");
        assert_eq!(count, 1, "one codelet holds the whole clause");
        assert_eq!(codelets[0][0], 0x02a9, "boundaries: ka, li, ka, tu");
        assert_eq!(
            &codelets[0][1..=9],
            &[
                0x257e, 0x6909, 0x245e, 0x7271, 0x217e, 0x305e, 0x245e, 0x30de, 0x295e
            ],
            "la, truth, ka, boolean verb, li, ko, ka, negatory, tu"
        );
    }

    /// A clause opens at a value position, because its body starts there.
    ///
    /// `gi` opens a name only at a value position (`at_value`). A clause marker
    /// that leaves `at_value` false therefore stops a name opening at the start of
    /// a body — and a key that spells a mood word is then read as that mood: here
    /// `li` would carry a boundary bit and close a field. The clause body is
    /// ordinary Pyac, so a name there must encode exactly as it does outside.
    #[test]
    fn a_name_opens_at_the_start_of_a_clause_body() {
        let mut outer = [[0u32; CODELET_WIDTH]; 4];
        let mut clause = [[0u32; CODELET_WIDTH]; 4];
        encode_sentence("gi li na ka no tu", &mut outer).expect("encodable");
        encode_sentence("la gi li na ko ka no tu", &mut clause).expect("encodable");

        // `gi li na`: the key `li` is name payload, so it carries no boundary.
        assert_eq!(outer[0][2], 0x217e, "the key is the mood word `li`");
        assert_eq!(outer[0][0] & (1 << 2), 0, "as a key, `li` is data");

        // The same name at the start of the body. `la` is slot 1, so every word
        // is one slot later; `li` must still be data.
        assert_eq!(clause[0][3], 0x217e, "the key is still `li`");
        assert_eq!(
            clause[0][0] & (1 << 3),
            0,
            "`la` opens a value position, so `gi` opens the name and `li` stays a key"
        );
    }

    #[test]
    fn hwit_remains_lexical_data_before_a_later_case() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("cyin hwit na tlat kwon ksuh", &mut codelets)
            .expect("the authored lexical use of `hwit` encodes");
        let mut words = std::vec::Vec::new();
        for codelet in &codelets[..count] {
            words.extend_from_slice(codelet);
        }

        let (decoded, _) = crate::decode_sentence(&words, count, 0)
            .expect("the lexical `hwit` stays inside the nominative field");
        let nominative = decoded.field(NOMINATIVE_WORD).expect("nominative field");
        assert_eq!(nominative.length, 2);
        assert_eq!(words[nominative.start + 2], 0xa828);
        assert_eq!(decoded.mood(), 0x5217);
    }

    #[test]
    fn fe_remains_lexical_data_before_a_later_case() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("cyin fe na tlat kwon ksuh", &mut codelets)
            .expect("the authored lexical use of `fe` encodes");
        let mut words = std::vec::Vec::new();
        for codelet in &codelets[..count] {
            words.extend_from_slice(codelet);
        }

        let (decoded, _) = crate::decode_sentence(&words, count, 0)
            .expect("nonterminal `fe` stays inside the nominative field");
        let nominative = decoded.field(NOMINATIVE_WORD).expect("nominative field");
        assert_eq!(nominative.length, 2);
        assert_eq!(words[nominative.start + 2], 0x2d9e);
        assert_eq!(decoded.mood(), 0x5217);
    }

    #[test]
    fn fe_is_the_terminal_return_mood_marker() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("gi hnap na fe", &mut codelets).expect("encodable");
        let mut words = std::vec::Vec::new();
        for codelet in &codelets[..count] {
            words.extend_from_slice(codelet);
        }

        let (decoded, _) = crate::decode_sentence(&words, count, 0)
            .expect("terminal Pyac `fe` is the return mood");

        assert_eq!(decoded.mood(), 0x2d9e);
        assert_eq!(decoded.verb_length, 0);
    }

    #[test]
    fn bare_prah_encodes_as_a_definition_close() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence("prah", &mut codelets).expect("bare close encodes");
        let words = codelets[..count]
            .iter()
            .flat_map(|codelet| codelet.iter().copied())
            .collect::<std::vec::Vec<_>>();

        let (decoded, _) = crate::decode_sentence(&words, count, 0).expect("bare close decodes");

        assert_eq!(decoded.fields().len(), 0);
        assert_eq!(decoded.verb_length, 0);
        assert_eq!(decoded.mood(), 0x4e27);
    }

    #[test]
    fn typed_this_reference_keeps_its_case_role_inside_the_value() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count = encode_sentence(
            "dlek flut hzit lwah tsah ti lwoh ti do lwoh flut hnap ma tyac tu",
            &mut codelets,
        )
        .expect("the case role inside a typed argument reference is value data");
        let mut words = std::vec::Vec::new();
        for codelet in &codelets[..count] {
            words.extend_from_slice(codelet);
        }

        let (decoded, _) = crate::decode_sentence(&words, count, 0)
            .expect("the typed argument reference remains one locative value");
        let position = decoded.field(0x615f).expect("locative position field");
        assert_eq!(position.length, 5);
        assert!(
            words
                .windows(5)
                .any(|reference| { reference == [0x4a57, 0x215e, 0x615f, 0x215e, 0x327e] })
        );
    }

    /// The clause round-trips: encoding `la … ko` gives exactly the codelet a
    /// hand-built fixture uses, and decoding that codelet reads the case and mood
    /// words *outside* the clause while skipping the ones inside it.
    ///
    /// The clause's own `li` is the inner sentence's mood and must not become the
    /// outer sentence's mood — that is what `parse_with_clauses`' depth counter is
    /// for.
    #[test]
    fn a_dependent_clause_round_trips_through_the_decoder() {
        let mut codelets = [[0u32; CODELET_WIDTH]; 4];
        let count =
            encode_sentence("la syan ka blu7n li ko ka no tu", &mut codelets).expect("encodable");
        let words = {
            let mut flat = std::vec::Vec::new();
            for codelet in &codelets[..count] {
                flat.extend_from_slice(codelet);
            }
            flat
        };
        let (decoded, consumed) =
            crate::decode_sentence(&words, count, 0).expect("the encoding decodes");
        assert_eq!(
            consumed, 9,
            "nine payload words: the clause does not add tokens"
        );

        let fields = decoded.fields();
        assert_eq!(
            fields.len(),
            1,
            "one field: the negatory quantifier under `ka`"
        );
        assert_eq!(fields[0].case, 0x245e, "the field's case is accusative");
        assert_eq!(
            decoded.mood(),
            0x295e,
            "the outer mood is deontic `tu`, not the clause's realis `li`"
        );
    }

    #[test]
    fn case_classifier_matches_the_encoder_case_table() {
        for case in GRAMMATICAL_CASE_WORDS {
            assert!(
                is_case(*case as u16),
                "case word {case:#06x} was not recognized"
            );
        }
        assert!(!is_case(0x295e), "a mood is not a grammatical case");
        assert!(
            !is_case(word_code::encode("gi").expect("name classifier encodes")),
            "the name introducer is not a grammatical case"
        );
    }
}
