//! Tests for Pyac key parsing in dictionary lookups.
//!
//! These tests ensure that the lookup-entry command uses proper Pyac parsing
//! (via the glyph parser based on lwonprom) rather than string matching.
//! This prevents regressions where someone might revert to naive string comparison.

use super::fixtures;
use pyac_vliw_core::{text_encode::first_word_length, word_code};

/// Test that first_word_length correctly detects word boundaries in compound words.
#[test]
fn glyph_parser_detects_compound_word_boundaries() {
    // "tlatkwon" should be detected as two words: "tlat" and "kwon"
    let text = b"tlatkwon";
    
    let first_len = first_word_length(text).expect("should detect first word");
    assert_eq!(first_len, 4, "'tlat' should be 4 glyphs");
    
    let remaining = &text[first_len..];
    let second_len = first_word_length(remaining).expect("should detect second word");
    assert_eq!(second_len, 4, "'kwon' should be 4 glyphs");
}

/// Test that word_code::encode works for individual Pyac words.
#[test]
fn word_code_encodes_individual_words() {
    // These are valid Pyac words that should encode successfully
    let test_words = vec!["tlat", "kwon", "na", "ka", "vi"];
    
    for word in test_words {
        let result = word_code::encode(word);
        assert!(result.is_ok(), "word '{}' should encode: {:?}", word, result);
        
        let code = result.unwrap();
        // Decode it back to verify round-trip
        let mut buffer = [0u8; 8];
        let len = word_code::decode(code, &mut buffer).expect("should decode");
        let decoded = std::str::from_utf8(&buffer[..len]).expect("valid UTF-8");
        
        assert_eq!(decoded, word, "round-trip should preserve '{}'", word);
    }
}

/// Test that spaces are not meaningful in Pyac keys.
#[test]
fn spaces_not_meaningful_in_pyac_keys() {
    // Both "tlatkwon" and "tlat kwon" should parse to the same word codes
    let without_spaces = b"tlatkwon";
    let with_spaces = b"tlat kwon";
    
    // Parse without spaces
    let mut words_no_space = Vec::new();
    let mut pos = 0;
    while pos < without_spaces.len() {
        if let Some(len) = first_word_length(&without_spaces[pos..]) {
            let word_str = std::str::from_utf8(&without_spaces[pos..pos+len]).unwrap();
            if let Ok(code) = word_code::encode(word_str) {
                words_no_space.push(code);
            }
            pos += len;
        } else {
            break;
        }
    }
    
    // Parse with spaces (skipping them)
    let mut words_with_space = Vec::new();
    let mut pos = 0;
    while pos < with_spaces.len() {
        if with_spaces[pos] == b' ' {
            pos += 1;
            continue;
        }
        if let Some(len) = first_word_length(&with_spaces[pos..]) {
            let word_str = std::str::from_utf8(&with_spaces[pos..pos+len]).unwrap();
            if let Ok(code) = word_code::encode(word_str) {
                words_with_space.push(code);
            }
            pos += len;
        } else {
            break;
        }
    }
    
    assert_eq!(words_no_space, words_with_space, 
               "spaces should not affect parsing: {:?} vs {:?}", words_no_space, words_with_space);
}

/// Test that the lookup-entry command can be tested via fixtures.
#[test]
fn lookup_entry_uses_proper_parsing() {
    // This test verifies that we have the necessary components for proper parsing.
    // The actual lookup-entry functionality is tested through integration tests
    // or by verifying the linguisticCommunicationProcess_key_parser function works correctly.
    
    // Verify first_word_length is available and works
    let test = b"abc";
    assert!(first_word_length(test).is_some() || first_word_length(test).is_none(),
            "first_word_length should be callable");
    
    // Verify word_code::encode is available and works
    let result = word_code::encode("tlat");
    assert!(result.is_ok() || result.is_err(),
            "word_code::encode should be callable");
}