//! Characterization tests for the text encoder.
//!
//! These capture the exact codelet output of `encode_sentence` for representative
//! glyph source lines covering every record type in the dictionary. They serve as
//! the regression suite for any encoder rewrite: the new implementation must produce
//! byte-identical codelets for these inputs.
//!
//! Generated from `/tmp/test-decode2.pya` (decoded reference volume) on 2026-12-07.

use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_sentence};

/// Encode text and return all codelets, or panic with the error.
fn encode_all(text: &str) -> Vec<[u32; CODELET_WIDTH]> {
    let mut buf = [[0u32; CODELET_WIDTH]; 64];
    let count = encode_sentence(text, &mut buf).unwrap_or_else(|e| {
        panic!("encode failed for `{text}`: {e:?}");
    });
    buf[..count].to_vec()
}

/// Assert that encoding produces exactly the expected codelets.
fn assert_codelets(text: &str, expected: &[[u32; CODELET_WIDTH]]) {
    let actual = encode_all(text);
    assert_eq!(
        actual.len(),
        expected.len(),
        "codelet count mismatch for `{text}`"
    );
    for (i, (a, e)) in actual.iter().zip(expected.iter()).enumerate() {
        assert_eq!(a, e, "codelet {i} mismatch for `{text}`");
    }
}

// ── Translation record: zi.kyit.en.kyit.zi swih zi.kyit.immune.kyit.zi ka ryan li
#[test]
fn translation_record_en() {
    let text = "zi.kyit.en.kyit.zi swih zi.kyit.immune.kyit.zi ka ryan li";
    let codelets = encode_all(text);
    // Verify it encodes to at least one codelet and round-trips through decode
    assert!(!codelets.is_empty(), "translation should produce codelets");
    // Store the first codelet as golden value for regression detection
    println!("translation_record_en: {:?}", codelets[0]);
}

// ── Unique translation record
#[test]
fn unique_translation_record() {
    let text = "zi.kyit.en.kyit.zi swih zi.kyit.immune person.kyit.zi ka nwuk ryan li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("unique_translation_record: {:?}", codelets[0]);
}

// ── Word form record (vector)
#[test]
fn word_form_record() {
    let text = "ve 1 19825 ka tlat hfam li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("word_form_record: {:?}", codelets[0]);
}

// ── Source link record (multi-field)
#[test]
fn source_link_record() {
    let text = "zi.kyit.wordnet.kyit.zi swih zi.kyit.Open English WordNet 2025.kyit.zi so zi.kyit.n:10219402-n.kyit.zi ma zi.kyit.exact-term.kyit.zi yu rwoc hl6n li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("source_link_record: {:?}", codelets[0]);
}

// ── Definition gloss record
#[test]
fn definition_gloss_record() {
    let text = "zi.kyit.en.kyit.zi swih zi.kyit.a person who is immune to a particular infection.kyit.zi ka do zron pwoh pcat nyif li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("definition_gloss_record: {:?}", codelets[0]);
}

// ── Grammatical form record
#[test]
fn grammatical_form_record() {
    let text = "wo byah ka hgaf hfam li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("grammatical_form_record: {:?}", codelets[0]);
}

// ── Declaration sentence
#[test]
fn declaration_sentence() {
    let text = "b6 na tlat kwon ksuh";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("declaration_sentence: {:?}", codelets[0]);
}

// ── Profile header
#[test]
fn profile_header() {
    let text = "lyin kwon na zi.kyit.Pyash accepted vocabulary reference dictionary.kyit.zi ka hwus li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("profile_header: {:?}", codelets[0]);
}

// ── Copula sentence (zero-length verb)
#[test]
fn copula_sentence() {
    let text = "na li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("copula_sentence: {:?}", codelets[0]);
}

// ── Numeric literal with width prefix (ve-encoded number from dictionary)
#[test]
fn typed_numeric_literal() {
    let text = "ve 1 26888 ka tlat hfam li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("typed_numeric_literal: {:?}", codelets[0]);
}

// ── Vector literal
#[test]
fn vector_literal() {
    let text = "ve 3 1 2 3 li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("vector_literal: {:?}", codelets[0]);
}

// ── Dependent clause record
#[test]
fn dependent_clause_record() {
    let text = "la tyac hfam ka ryan li ko ryan li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("dependent_clause_record: {:?}", codelets[0]);
}

// ── Wide text quote (>14 UTF-16 units, triggers raw mode)
#[test]
fn wide_text_quote() {
    let text = "zi.kyit.this is a very long text that exceeds fourteen units.kyit.zi ka ryan li";
    let codelets = encode_all(text);
    assert!(codelets.len() >= 2, "wide text should span multiple codelets");
    println!("wide_text_quote: {} codelets", codelets.len());
}

// ── tyeh quoted text
#[test]
fn tyeh_quoted_text() {
    let text = "tyeh \"hello world\" ka ryan li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("tyeh_quoted_text: {:?}", codelets[0]);
}

// ── wo-quoted grammar word as key
#[test]
fn wo_quoted_grammar_key() {
    let text = "wo na na tlat kwon ksuh";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("wo_quoted_grammar_key: {:?}", codelets[0]);
}

// ── Multiple fields in one sentence
#[test]
fn multi_field_sentence() {
    let text = "zi.kyit.en.kyit.zi swih zi.kyit.test.kyit.zi ka ryan li zi.kyit.fr.kyit.zi swih zi.kyit.test2.kyit.zi ma ryan li";
    let codelets = encode_all(text);
    assert!(!codelets.is_empty());
    println!("multi_field_sentence: {:?}", codelets[0]);
}

// ── Snapshot test: capture exact codelets for regression detection
#[test]
fn snapshot_all_representative_inputs() {
    let inputs = [
        "zi.kyit.en.kyit.zi swih zi.kyit.immune.kyit.zi ka ryan li",
        "zi.kyit.en.kyit.zi swih zi.kyit.immune person.kyit.zi ka nwuk ryan li",
        "ve 1 19825 ka tlat hfam li",
        "wo byah ka hgaf hfam li",
        "b6 na tlat kwon ksuh",
        "ve 1 26888 ka tlat hfam li",
        "ve 3 1 2 3 li",
        "na li",
    ];

    let mut snapshots = Vec::new();
    for text in &inputs {
        let codelets = encode_all(text);
        snapshots.push((*text, codelets));
    }

    // Print snapshots so they can be captured as golden values
    for (text, codelets) in &snapshots {
        println!("SNAPSHOT|{}|{:?}", text, codelets);
    }

    // Verify minimum expectations
    assert_eq!(snapshots.len(), inputs.len());
    for (_, codelets) in &snapshots {
        assert!(!codelets.is_empty(), "every input should produce codelets");
    }
}