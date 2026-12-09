//! Pyac VLIW source fixtures for the sentence-lowering bootstrap.

use pyac::{PyacValue, WORDS_PER_CODELET, decode_pack, encode_pack, implement_cluster};
use pyac_vliw_core::text_encode::encode_sentence;

fn append_sentence(source: &str, codelets: &mut Vec<[u16; WORDS_PER_CODELET]>) {
    let capacity = source
        .split_whitespace()
        .count()
        .saturating_mul(2)
        .div_ceil(15)
        + 4;
    let mut encoded = vec![[0u32; WORDS_PER_CODELET]; capacity];
    let count = encode_sentence(source, &mut encoded)
        .unwrap_or_else(|error| panic!("could not encode Pyac source `{source}`: {error:?}"));
    for words in &encoded[..count] {
        codelets.push(std::array::from_fn(|index| words[index] as u16));
    }
}

fn append_token_sentence(
    tokens: &[u32],
    boundaries: &[usize],
    codelets: &mut Vec<[u16; WORDS_PER_CODELET]>,
) {
    for (index, chunk) in tokens.chunks(WORDS_PER_CODELET - 1).enumerate() {
        let final_codelet = index + 1 == tokens.len().div_ceil(WORDS_PER_CODELET - 1);
        let offset = index * (WORDS_PER_CODELET - 1);
        let mut codelet = [0u16; WORDS_PER_CODELET];
        codelet[0] = u16::from(final_codelet);
        for (slot, token) in chunk.iter().enumerate() {
            codelet[slot + 1] = *token as u16;
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        codelets.push(codelet);
    }
}

fn typed_name(class: &[u32], name: &[u32]) -> Vec<u32> {
    let mut value = class.to_vec();
    value.push(0x225e); // name tag, `gi`
    value.extend_from_slice(name);
    value
}

fn program() -> Vec<[u16; WORDS_PER_CODELET]> {
    let mut codelets = Vec::new();
    for line in include_str!("vliw_lowering/character_at.pya").lines() {
        let source = line.trim();
        if !source.is_empty() && !source.starts_with('#') {
            append_sentence(source, &mut codelets);
        }
    }
    codelets
}

/// The host adapter only serializes text as numeric Unicode values; it makes
/// no token, dictionary, or grammatical decisions.
fn append_character_vector_invocation(
    text: &str,
    index_words: &str,
    codelets: &mut Vec<[u16; WORDS_PER_CODELET]>,
) {
    let values = text
        .chars()
        .map(|character| character as u32 as f32)
        .collect::<Vec<_>>();
    let mut source = format!("fyih pu ve {}", values.len());
    for value in values {
        source.push(' ');
        source.push_str(&value.to_bits().to_string());
    }
    source.push_str(" lwah do ");
    source.push_str(index_words);
    source.push_str(" lwoh fyih gi hnap ma tyac tu");
    append_sentence(&source, codelets);
}

#[test]
fn vliw_program_reads_a_character_lane_from_the_supplied_text_vector() {
    let mut cases = vec![
        ("dog".to_owned(), "hyik", 111.0f32),
        ("dog".to_owned(), "tyut", 103.0f32),
        ("abcdefghijklmnopq".to_owned(), "hyik hlis", 113.0f32),
    ];
    let mut maximum_array = "a".repeat(65_534);
    maximum_array.push('z');
    cases.push((maximum_array, "hlis hfak hfak tyin ksas", 122.0f32));

    for (text, index_words, expected) in cases {
        let mut codelets = program();
        append_character_vector_invocation(&text, index_words, &mut codelets);
        let words = codelets
            .iter()
            .flat_map(|codelet| codelet.iter().copied().map(u32::from))
            .collect::<Vec<_>>();
        let mut cursor = 0;
        while cursor < codelets.len() {
            let (_, length) = pyac_vliw_core::decode_sentence(&words, codelets.len(), cursor)
                .unwrap_or_else(|error| panic!("decode sentence at codelet {cursor}: {error}"));
            cursor += length.div_ceil(15);
        }
        let bytes = encode_pack(&codelets).expect("VLIW input pack encodes");
        let pack = decode_pack(&bytes).expect("VLIW input pack decodes");

        let result = implement_cluster(&pack).expect("the VLIW program executes");

        assert_eq!(result, [PyacValue::Float32(expected.to_bits())]);
    }
}
