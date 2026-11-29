use pyac_vliw_core::word_code::{
    WordError, decode_ipa, decode_tone_approximation, encode, encode_ipa, encode_tone_approximation,
};

fn spell_ipa(word: &str) -> String {
    let identity = encode(word).expect("ASCII Pyac spelling encodes");
    let mut output = [0u8; 32];
    let length = decode_ipa(identity, &mut output).expect("HNUC decodes to IPA");
    String::from_utf8(output[..length].to_vec()).expect("IPA output is UTF-8")
}

fn spell_tone_approximation(word: &str) -> String {
    let identity = encode(word).expect("ASCII Pyac spelling encodes");
    let mut output = [0u8; 16];
    let length = decode_tone_approximation(identity, &mut output)
        .expect("HNUC decodes to an ASCII tone approximation");
    String::from_utf8(output[..length].to_vec()).expect("approximation is ASCII")
}

#[test]
fn decodes_phonemes_as_ipa() {
    assert_eq!(spell_ipa("ca"), "ʃä");
    assert_eq!(spell_ipa("tyo2t"), "tjo̞˨t");
    assert_eq!(spell_ipa("tyo7t"), "tjo̞˦t");
    assert_eq!(spell_ipa("hfa7k"), "ʰfä˦k");
    assert_eq!(spell_ipa("m1"), "mɪ");
    assert_eq!(spell_ipa("m3"), "mæ");
    assert_eq!(spell_ipa("4a"), "ǀä");
    assert_eq!(spell_ipa("8a"), "ǁä");
}

#[test]
fn rejects_an_ipa_output_buffer_that_is_too_small() {
    let identity = encode("ca").expect("ASCII Pyac spelling encodes");
    let mut output = [0u8; 3];
    assert_eq!(
        decode_ipa(identity, &mut output),
        Err(WordError::UnsupportedLength)
    );
}

#[test]
fn rejects_reserved_word_markers_without_an_ipa_sound() {
    let identity = encode("Qa").expect("reserved marker identity encodes");
    let mut output = [0u8; 32];
    assert_eq!(
        decode_ipa(identity, &mut output),
        Err(WordError::UnsupportedGlyph)
    );
}

#[test]
fn tone_approximation_uses_vowels_for_the_tone_marks() {
    assert_eq!(spell_tone_approximation("tyo2t"), "tyout");
    assert_eq!(spell_tone_approximation("tyo7t"), "tyoit");
}

#[test]
fn ipa_input_round_trips_exactly_to_the_same_word_identity() {
    for (ascii, ipa) in [
        ("ca", "ʃä"),
        ("tyo2t", "tjo̞˨t"),
        ("tyo7t", "tjo̞˦t"),
        ("hfa7k", "ʰfä˦k"),
        ("m1", "mɪ"),
        ("m3", "mæ"),
        ("4a", "ǀä"),
        ("8a", "ǁä"),
    ] {
        assert_eq!(
            encode_ipa(ipa),
            encode(ascii),
            "IPA input must preserve the exact HNUC: {ipa}"
        );
    }
}

#[test]
fn ipa_input_rejects_noncanonical_aliases_and_wrappers() {
    assert_eq!(encode_ipa("tjo̞˨z"), Err(WordError::UnsupportedGlyph));
    assert_eq!(encode_ipa("/tjo̞˨t/"), Err(WordError::UnsupportedGlyph));
}

#[test]
fn tone_approximation_is_an_interchangeable_spelling() {
    assert_eq!(encode_tone_approximation("tyout"), encode("tyo2t"));
    assert_eq!(encode_tone_approximation("tyoit"), encode("tyo7t"));
    assert_eq!(encode("tyout"), encode("tyo2t"));
    assert_eq!(encode("tyoit"), encode("tyo7t"));
}
