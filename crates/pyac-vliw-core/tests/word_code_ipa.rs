use pyac_vliw_core::word_code::{WordError, decode_ipa, decode_tone_approximation, encode};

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
