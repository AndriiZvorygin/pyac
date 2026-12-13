//! Replace grammar case marker unique translations with short grammatical terms.
//!
//! This migration finds all grammar case markers and replaces their existing
//! unique translations with the short grammatical terms from the case table.

use super::*;
use std::collections::HashMap;

/// **substituted**, Pyac identifier `txi7t` (Open English WordNet 2025
/// `v:02262575-v`): *"put in the place of another; switch seemingly equivalent
/// items"*. Swaps each grammar case marker's existing unique translation for
/// the short grammatical term from the case table.
pub(super) fn substituted_grammar_unique(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Define English preposition equivalents for grammar case markers
    let grammar_mappings: HashMap<&str, &str> = [
        // Space context
        ("so", "from"),
        ("ga", "at"),
        ("ma", "to"),
        ("lwah", "along"),
        
        // Interior context
        ("twah", "out of"),
        ("nweh", "in"),
        ("twih", "into"),
        
        // Surface context
        ("lwih", "off"),
        ("psuh", "on"),
        ("sweh", "onto"),
        
        // Under context
        ("bveh", "under"),
        ("gvah", "beneath"),
        
        // Time context
        ("tsi7h", "since"),
        ("myah", "during"),
        ("tweh", "until"),
        
        // State context
        ("swih", "as"),
        ("kxeh", "become"),
        
        // Person context
        ("mwah", "with"),
        ("yi", "for"),
        
        // Social context
        ("sa7", "among"),
        
        // Discourse context
        ("nwah", "according to"),
        
        // Quantity context
        ("dwoh", "by"),
        ("bweh", "per"),
        
        // Limit context
        ("kwuh", "at least"),
        ("pwuh", "exactly"),
        ("fyuh", "at most"),
        
        // Clause roles - agentive
        ("je", "by"),
        
        // Other markers
        ("ti", "of"),
        ("ksih", "because"),
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Replace unique translations for grammar case markers.
    let mut replaced = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_spelling(&entry.identifier);
        
        // Check if this is a grammar case marker
        if let Some(short_term) = grammar_mappings.get(key_str.as_str()) {
            // Replace existing unique translations with the short term
            entry.unique_translation.clear();
            entry.unique_translation.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: short_term.to_string(),
                normalized: short_term.to_string(),
            });
            replaced += 1;
        }
    }
    
    // 3. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }
    
    Ok(json!({
        "command": "replace-grammar-unique",
        "dictionary": args[1],
        "replaced": replaced,
        "filesWritten": parts.files.len(),
    }))
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025 `n:06364852-n`):
/// *"forming words with letters according to the principles underlying
/// accepted usage"*. Converts a key (slice of u16) to its Pyac spelling; a
/// word that does not decode falls back to hex.
fn key_to_spelling(key: &[u16]) -> String {
    key.iter()
        .map(|&word| {
            let mut buffer = [0u8; 8];
            match pyac_vliw_core::word_code::decode_tone_approximation(word, &mut buffer) {
                Ok(len) => String::from_utf8_lossy(&buffer[..len]).to_string(),
                Err(_) => format!("{:04x}", word),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}