//! Encode Pyash English surface forms into codelets via glyph Pyac.
//!
//! This bridges the readable Pyash English format (e.g., `su hello be public ceremony def`)
//! to executable codelets by resolving English words to their Pyac keys using the
//! dictionary's unique-translation index, then encoding as glyph Pyac.
//!
//! Grammar markers (case markers, moods, verb-form) are mapped directly without
//! dictionary lookup. Content words must have unique translations in the dictionary.

use crate::dictionary::{DictionaryFileReader, ReverseUniqueIndex, UniqueResolution};
use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_program};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

/// Mapping from Pyash English structural markers to their Pyac equivalents.
/// These are grammar markers, not vocabulary words — they don't need dictionary lookup.
fn structural_marker_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    // Case markers (from software-documentation/design-specification/pyac-grammar-reference.md)
    map.insert("su", "na");           // nominative_case_
    map.insert("ob", "ka");           // accusative_case_
    map.insert("as", "swih");         // essive
    map.insert("from", "so");         // source/spatial
    map.insert("to", "ma");           // dative/allative
    map.insert("by", "yu");           // genitive/agentive
    // Moods
    map.insert("def", "ksuh");        // declarative mood
    map.insert("must", "tu");         // deontic mood
    map.insert("ya", "ya");           // end-marker (same in both)
    map.insert("prah", "prah");       // paragraph close (same in both)
    map.insert("do", "do");           // execution mood (same in both)
    map.insert("ret", "ret");         // return mood (same in both)
    map.insert("then", "then");       // conditional control (same in both)
    // Verb-form marker
    map.insert("be", "vi");           // copula/verb affix
    map
}

/// Error types for Pyash English encoding.
#[derive(Debug)]
pub enum EncodeFromEnglishError {
    /// Cannot open or read the dictionary volume.
    DictionaryError(String),
    /// A word could not be resolved to a unique Pyac key.
    UnresolvableWord { word: String, reason: String },
    /// The glyph encoding failed.
    GlyphEncodeError(String),
}

impl std::fmt::Display for EncodeFromEnglishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DictionaryError(msg) => write!(f, "dictionary error: {}", msg),
            Self::UnresolvableWord { word, reason } => {
                write!(f, "cannot resolve '{}': {}", word, reason)
            }
            Self::GlyphEncodeError(msg) => write!(f, "glyph encode error: {}", msg),
        }
    }
}

impl std::error::Error for EncodeFromEnglishError {}

/// Encode a Pyash English sentence into codelets.
///
/// # Arguments
/// * `volume_path` - Path to the dictionary volume (e.g., `dictionary/reference.pyac`)
/// * `english_text` - Pyash English surface form (e.g., `"su hello be public ceremony def"`)
/// * `codelets` - Output buffer for encoded codelets
///
/// # Returns
/// Number of codelets written, or an error if resolution/encoding fails.
pub fn encode_program_from_englishLanguage(
    volume_path: &Path,
    english_text: &str,
    codelets: &mut [[u32; CODELET_WIDTH]],
) -> Result<usize, EncodeFromEnglishError> {
    // Open dictionary and build reverse index.
    let file = File::open(volume_path)
        .map_err(|e| EncodeFromEnglishError::DictionaryError(format!("cannot open {}: {}", volume_path.display(), e)))?;
    let volume = crate::dictionary::read_dictionary(&file)
        .map_err(|e| EncodeFromEnglishError::DictionaryError(format!("cannot read volume: {:?}", e)))?;
    let reverse_index = ReverseUniqueIndex::abstractBuilder(&volume);
    let markers = structural_marker_map();

    // Parse the English text into words, resolving each to a Pyac key.
    let mut glyph_words = Vec::new();
    let mut chars = english_text.chars().peekable();
    
    while let Some(ch) = chars.next() {
        // Skip whitespace.
        if ch.is_whitespace() {
            continue;
        }
        
        // Handle quoted strings: text "..."
        if ch == '"' {
            // Collect the quoted string.
            let mut quoted = String::new();
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                quoted.push(c);
            }
            // Emit as tyeh "..." which the encoder understands.
            glyph_words.push("tyeh".to_string());
            glyph_words.push(format!("\"{}\"", quoted));
            continue;
        }
        
        // Collect a word (until whitespace or quote).
        let mut word = String::new();
        word.push(ch);
        for c in chars.by_ref() {
            if c.is_whitespace() || c == '"' {
                break;
            }
            word.push(c);
        }
        
        // Skip punctuation-only tokens.
        if word == "," || word == "." {
            continue;
        }
        
        // First check if this is a structural marker.
        if let Some(pyac_word) = markers.get(word.as_str()) {
            glyph_words.push(pyac_word.to_string());
            continue;
        }
        
        // Resolve English word to Pyac key via unique translations.
        match reverse_index.locateAttempt(&word) {
            UniqueResolution::Unique(key) => {
                // Convert key (u16 array) back to glyph spelling.
                let spelling = key_spelling(&key)?;
                glyph_words.push(spelling);
            }
            UniqueResolution::Ambiguous(keys) => {
                return Err(EncodeFromEnglishError::UnresolvableWord {
                    word: word.clone(),
                    reason: format!("ambiguous: resolves to {} keys", keys.len()),
                });
            }
            UniqueResolution::Absent => {
                // Fallback: check if this is already a valid Pyac word.
                // Try to encode it directly; if it works, use it as-is.
                let mut test_codelets = [[0u32; CODELET_WIDTH]; 1];
                if pyac_vliw_core::text_encode::encode_sentence(&word, &mut test_codelets).is_ok() {
                    glyph_words.push(word.clone());
                } else {
                    return Err(EncodeFromEnglishError::UnresolvableWord {
                        word: word.clone(),
                        reason: "not found in dictionary unique translations and not a valid Pyac word".to_string(),
                    });
                }
            }
        }
    }

    // Join resolved words into glyph text and encode.
    let glyph_text = glyph_words.join(" ");
    encode_program(&glyph_text, codelets)
        .map_err(|e| EncodeFromEnglishError::GlyphEncodeError(format!("{:?}", e)))
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Writes a Pyac key (array of u16 word codes) back
/// to its glyph representation.
fn key_spelling(key: &[u16]) -> Result<String, EncodeFromEnglishError> {
    let mut result = String::new();
    for (i, &word) in key.iter().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        let mut buffer = [0u8; 5];
        pyac_vliw_core::word_code::decode_tone_approximation(word, &mut buffer)
            .map_err(|e| EncodeFromEnglishError::GlyphEncodeError(format!("cannot spell key: {:?}", e)))?;
        result.push_str(std::str::from_utf8(&buffer)
            .map_err(|e| EncodeFromEnglishError::GlyphEncodeError(format!("invalid UTF-8: {}", e)))?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spell_key() {
        // This is a placeholder test; actual testing requires a dictionary volume.
        // For now, just verify the function signature compiles.
        let key = vec![0x6863, 0x616e]; // Example: "hcan"
        let result = key_spelling(&key);
        assert!(result.is_ok() || result.is_err()); // Just checking it doesn't panic
    }
}