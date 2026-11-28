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
        // A key spelling `na` needs the escape: without it `wo na na` leaves the
        // encoder unable to tell the key `na` from the closer, so the key word gets
        // a boundary and the head ends early. `wo wo na na` is the escape, the key,
        // then the closer.
        let cases: [(&str, [u32; 1], &str); 4] = [
            (
                "wo wo na na",
                [0x24de],
                "the key is the nominative case word",
            ),
            ("wo wo wo na", [0x30be], "the key is the word quote itself"),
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
}
