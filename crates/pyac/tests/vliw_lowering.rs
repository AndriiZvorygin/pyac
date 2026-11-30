//! Pyac VLIW source fixtures for the sentence-lowering bootstrap.

use pyac::{PyacValue, WORDS_PER_CODELET, decode_pack, encode_pack, execute_pack};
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

fn append_hnuc_echo_program(codelets: &mut Vec<[u16; WORDS_PER_CODELET]>, values: &[u16]) {
    // `tlat hfam` is the existing word-form concept and labels the returned HNUC sequence.
    let word_form_name = [0xa96a, 0x0960];
    let answer_name = [0x4930];
    let mut definition = vec![0x225e, 0x4930, 0x24de];
    definition.extend(typed_name(&[0x2b73, 0x327e], &word_form_name));
    definition.push(0x313e);
    definition.extend(typed_name(&[0x2b73, 0x327e], &answer_name));
    definition.extend([0x243e, 0xe8c9, 0x5217]);
    append_token_sentence(&definition, &[2, 8, 13, 15], codelets);

    let mut returned = typed_name(&[0x2b73, 0x327e], &word_form_name);
    returned.extend([0x24de, 0x2d9e]);
    append_token_sentence(&returned, &[5, 6], codelets);

    append_token_sentence(&[0x225e, 0x4930, 0x24de, 0xe8c9, 0x4e27], &[2, 4], codelets);

    let mut invocation = vec![0x8e1d, values.len() as u32];
    invocation.extend(values.iter().map(|value| u32::from(*value)));
    invocation.push(0x313e);
    invocation.extend(typed_name(&[0x2b73, 0x327e], &answer_name));
    invocation.extend([0x243e, 0x4930, 0x295e]);
    let source_boundary = values.len() + 2;
    append_token_sentence(
        &invocation,
        &[source_boundary, source_boundary + 5, source_boundary + 7],
        codelets,
    );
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
    source.push_str(" lwoh flut gi hnap ma kcut tu");
    append_sentence(&source, codelets);
}

fn append_hnuc_vector_invocation(
    values: &[u16],
    index_words: &str,
    codelets: &mut Vec<[u16; WORDS_PER_CODELET]>,
) {
    let mut source = format!("ve {}", values.len());
    for value in values {
        source.push(' ');
        source.push_str(&value.to_string());
    }
    // `flut` is a source-encoder placeholder here; the test retypes the routine
    // and its output as NUMBER_TYPE in the resulting words below.
    source.push_str(" lwah do ");
    source.push_str(index_words);
    source.push_str(" lwoh flut gi hnap ma kcut tu");
    append_sentence(&source, codelets);
}

#[test]
fn vliw_program_selects_a_character_lane_from_the_supplied_text_vector() {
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

        let result = execute_pack(&pack).expect("the VLIW program executes");

        assert_eq!(result, [PyacValue::Float32(expected.to_bits())]);
    }
}

#[test]
fn vliw_program_chooses_a_pyac_word_from_a_u16_vector() {
    let mut codelets = program();
    let values = (0..17).map(|value| value as u16).collect::<Vec<_>>();
    let mut values = values;
    values[16] = 0xaaa2; // `kcut` itself is a real Pyac HNUC in this test data.
    append_hnuc_vector_invocation(&values, "hyik hlis", &mut codelets);
    // The source encoder currently reads `do` in a typed-name signature as a
    // number-literal opener. Retype the known float-typed `kcut` probe after
    // encoding so this exercises its same operation with a u16 word collection.
    for word in codelets.iter_mut().flat_map(|codelet| codelet.iter_mut()) {
        if *word == 0xaa6c {
            *word = 0x327e;
        }
    }
    let bytes = encode_pack(&codelets).expect("VLIW input pack encodes");
    let pack = decode_pack(&bytes).expect("VLIW input pack decodes");

    let result = execute_pack(&pack).expect("the VLIW program executes");

    assert_eq!(result, [PyacValue::Unsigned(0xaaa2)]);
}

#[test]
fn vliw_program_returns_hnuc_values_as_a_number_vector() {
    let mut codelets = Vec::new();
    append_hnuc_echo_program(&mut codelets, &[0xaaa2, 0x2d9e]);
    let bytes = encode_pack(&codelets).expect("VLIW input pack encodes");
    let pack = decode_pack(&bytes).expect("VLIW input pack decodes");

    let result = execute_pack(&pack).expect("the VLIW program executes");

    assert_eq!(
        result,
        [PyacValue::Vector(pyac::VectorElements::Numbers(vec![
            0xaaa2, 0x2d9e
        ]))]
    );
}
