use super::*;

fn scan_programlet_sections(
    words: &[impl VliwWord],
    codelet_count: usize,
    sections: &mut [ProgramletSection],
) -> Result<usize, u32> {
    let mut section_name_slots = std::vec![0; sections.len().saturating_mul(2)];
    super::scan_numeric_programlet_sections(words, codelet_count, sections, &mut section_name_slots)
}

#[test]
fn fixed_array_accessors_reject_out_of_bounds_indices() {
    let mut values = [11u32, 12, 13, 14, 15, 16, 17];
    let mut read = 0;

    assert!(values.read_at(6, &mut read));
    assert_eq!(read, 17);
    assert!(!values.read_at(7, &mut read));
    assert!(values.write_at(0, 21));
    assert_eq!(values[0], 21);
    assert!(!values.write_at(7, 99));
    assert_eq!(values[6], 17);
}

#[test]
fn codelet_word_reads_reject_out_of_bounds_without_panicking() {
    let mut words = [0u32; CODELET_WORDS];
    words[1] = 0x5678;

    assert_eq!(word(&words, 0, 1), 0x5678);
    assert_eq!(word(&words, 1, 0), u32::MAX);
    assert_eq!(word(&words, usize::MAX, usize::MAX), u32::MAX);
}

#[test]
fn scratch_array_accessors_use_bounded_dynamic_indices() {
    let mut values = [0u32; MAX_PROGRAMLET_SYMBOL_WORDS];
    let last = MAX_PROGRAMLET_SYMBOL_WORDS - 1;
    let mut read = 17;

    assert!(values.write_at(last, 99));
    assert!(values.read_at(last, &mut read));
    assert_eq!(read, 99);
    assert!(!values.read_at(MAX_PROGRAMLET_SYMBOL_WORDS, &mut read));
    assert_eq!(read, 99);
    assert!(!values.write_at(MAX_PROGRAMLET_SYMBOL_WORDS, 101));
    assert_eq!(values[last], 99);
}

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    assert!(tokens.len() < CODELET_WORDS);
    let mut codelet = [0u32; CODELET_WORDS];
    codelet[0] = 1;
    for token_index in boundaries {
        codelet[0] |= 1 << (token_index + 1);
    }
    codelet[1..=tokens.len()].copy_from_slice(tokens);
    words.extend(codelet);
}

fn append_test_section(words: &mut std::vec::Vec<u32>, name: u32) {
    append_test_section_named(words, &[name]);
}

fn append_test_section_named(words: &mut std::vec::Vec<u32>, name: &[u32]) {
    let mut boundary = [0; MAX_PROGRAMLET_SECTION_NAME_WORDS + 5];
    boundary[0] = NAME_TYPE;
    boundary[1..1 + name.len()].copy_from_slice(name);
    boundary[name.len() + 1] = NOMINATIVE;
    boundary[name.len() + 2] = SECTION_MODULE;
    boundary[name.len() + 3] = SECTION_PART;
    boundary[name.len() + 4] = MOOD_DEFINITION;
    append_sentence(
        words,
        &boundary[..name.len() + 5],
        &[name.len() + 1, name.len() + 4],
    );
    append_sentence(
        words,
        &[
            NAME_TYPE,
            0x4321,
            NOMINATIVE,
            NAME_TYPE,
            NUMBER_TYPE,
            NAME_TYPE,
            0x5678,
            DESTINATION,
            CEREMONY,
            MOOD_DEFINITION,
        ],
        &[2, 7, 9],
    );
    boundary[name.len() + 4] = MOOD_PARAGRAPH;
    append_sentence(
        words,
        &boundary[..name.len() + 5],
        &[name.len() + 1, name.len() + 4],
    );
}

fn interpret(codelets: &[[u32; CODELET_WORDS]]) -> CoreResult {
    let words = codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied())
        .collect::<std::vec::Vec<_>>();
    interpret_group(&words, 0, codelets.len())
}

#[path = "tests/basic.rs"]
mod basic;
#[path = "tests/case_roundtrip.rs"]
mod case_roundtrip;
#[path = "tests/error_identity.rs"]
mod error_identity;
#[path = "tests/dependency_normalizer.rs"]
mod dependency_normalizer;
#[path = "tests/dependency_scheduler.rs"]
mod dependency_scheduler;
#[path = "tests/iwsp_vector_ops.rs"]
mod iwsp_vector_ops;
#[path = "tests/matrix_vector_storage.rs"]
mod matrix_vector_storage;
#[path = "tests/parser_equivalence.rs"]
mod parser_equivalence;
#[path = "tests/pluk_tlas.rs"]
mod pluk_tlas;
#[path = "tests/programlet.rs"]
mod programlet;
#[path = "tests/programlet_effects.rs"]
mod programlet_effects;
#[path = "tests/programlet_signature_dispatch.rs"]
mod programlet_signature_dispatch;
#[path = "tests/programlet_vectors.rs"]
mod programlet_vectors;
#[path = "tests/scalar_product.rs"]
mod scalar_product;
#[path = "tests/u16_input.rs"]
mod u16_input;
#[path = "tests/vector_argmax.rs"]
mod vector_argmax;
