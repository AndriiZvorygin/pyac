//! The lwonprom port, pinned against real records from the published volume.
//!
//! `encode_sentence` is the ported tablet parser. A record is
//! `wo <key> na <value> <case> … hwus li`; text values are `zi.kyit. … .kyit.zi`.
//! The writer marks boundary bits positively in a sentence's final codelet and
//! negatively in earlier ones (`reader_codec::slot_is_boundary`), so a sentence
//! longer than one codelet exercises that rule.
//!
//! These pin sentence shape and field boundaries for long text and vector values.
use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_sentence};

/// A record's verb is a span, and may be several words or none.
///
/// `read_fields` used to stop at `TEXT_VERB`, which assumed every verb is `hwus`.
/// A record whose verb *ends* in `hwus` — `hyif hwus`, "is front matter" — made it
/// parse `hyif` as a field value. A copula, with no verb at all, needs the same
/// path to work.
///
/// The field count includes the subject's own nominative field, so a record with a
/// subject and one value has two.
#[test]
fn a_verb_may_be_several_words_or_none() {
    // (line, expected field count, expected verb word count, why)
    let cases: [(&str, usize, usize, &str); 3] = [
        (
            "syan na zi.kyit.en.kyit.zi swih zi.kyit.v.kyit.zi so zi.kyit.v.kyit.zi ma hyif hwus li",
            4,
            2,
            "a two-word verb after the last field",
        ),
        (
            "syan na zi.kyit.en.kyit.zi swih zi.kyit.v.kyit.zi so zi.kyit.v.kyit.zi ma hwus li",
            4,
            1,
            "the ordinary one-word verb",
        ),
        (
            "syan na ve 1 5 lwoh li",
            2,
            0,
            "a copula: no verb word at all",
        ),
    ];
    for (line, expected_fields, expected_verb, why) in cases {
        let mut codelets = [[0u32; CODELET_WIDTH]; 16];
        let filled = encode_sentence(line, &mut codelets).expect("line parses");
        let words: Vec<u32> = codelets[..filled].iter().flatten().copied().collect();
        let (decoded, _) =
            pyac_vliw_core::decode_sentence(&words, filled, 0).expect("the line decodes");
        assert_eq!(decoded.fields().len(), expected_fields, "{why}: fields");
        assert_eq!(decoded.verb().1, expected_verb, "{why}: verb length");
    }
}

#[test]
fn a_long_text_record_parses_across_two_codelets() {
    // The final text crosses a codelet boundary. `wo` marks the key as data and
    // does not emit a word in the sentence parsed by the tablet encoder.
    let line = "wo sa na \
                zi.kyit.en.kyit.zi swih \
                zi.kyit.you_.kyit.zi so \
                zi.kyit.you_.kyit.zi ma \
                hwus li";

    let mut out = [[0u32; CODELET_WIDTH]; 8];
    let count = encode_sentence(line, &mut out).expect("parses");
    assert_eq!(count, 2, "long text spans two codelets");
    let words: Vec<u32> = out[..count].iter().flatten().copied().collect();
    let (sentence, _) = pyac_vliw_core::decode_sentence(&words, count, 0)
        .expect("the two codelets form a sentence");
    assert_eq!(sentence.fields().len(), 4);
    assert_eq!(sentence.mood(), 0x217e, "realis mood");
}

#[test]
fn a_vector_record_preserves_its_case_field() {
    // The row carries one vector-valued field after the source case.
    let line = "wo myim ryik na ve 1 2049 so hwus li";
    let mut out = [[0u32; CODELET_WIDTH]; 8];
    let count = encode_sentence(line, &mut out).expect("parses");
    assert_eq!(count, 1);
    let words: Vec<u32> = out[..count].iter().flatten().copied().collect();
    let (sentence, _) =
        pyac_vliw_core::decode_sentence(&words, count, 0).expect("the vector parses");
    assert_eq!(
        sentence.fields().len(),
        2,
        "subject and vector-valued field"
    );
    assert!(
        sentence.field(0x313e).is_some(),
        "the vector is attached to the source case"
    );
}
