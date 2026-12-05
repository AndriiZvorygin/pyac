//! Replace grammar case marker unique translations with short grammatical terms.
//!
//! This migration finds all grammar case markers and replaces their existing
//! unique translations with the short grammatical terms from the case table.

use super::*;
use std::collections::HashMap;

pub(super) fn replace_grammar_unique(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(usage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Define the short grammatical terms for grammar case markers
    let grammar_mappings: HashMap<&str, &str> = [
        // Space context
        ("so", "source"),
        ("ga", "way"),
        ("ma", "destination"),
        ("lwah", "path"),
        
        // Interior context
        ("twah", "out-of"),
        ("nweh", "inside"),
        ("twih", "into"),
        
        // Surface context
        ("lwih", "off-of"),
        ("psuh", "on"),
        ("sweh", "onto"),
        
        // Under context
        ("pwih", "under-from"),
        ("bveh", "under"),
        ("gvah", "beneath"),
        
        // Time context
        ("tsi7h", "since"),
        ("myah", "during"),
        ("tweh", "until"),
        
        // State context
        ("txih", "from-state"),
        ("swih", "as"),
        ("kxeh", "become"),
        
        // Person context
        ("mwah", "with"),
        ("yi", "for"),
        
        // Social context
        ("sa7", "among"),
        ("pwah", "into-group"),
        
        // Discourse context
        ("nwah", "according-to"),
        ("twoh", "to-text"),
        
        // Quantity context
        ("dwoh", "by"),
        ("bweh", "per"),
        
        // Limit context
        ("kwuh", "at-least"),
        ("pwuh", "exactly"),
        ("fyuh", "at-most"),
        
        // Sequence context
        ("jlah", "from-index"),
        ("pwoh", "at-index"),
        ("fwuh", "to-index"),
        
        // Clause roles
        ("na", "nominative"),
        ("ka", "accusative"),
        ("xwih", "patient"),
        ("rweh", "oblique"),
        ("je", "agentive"),
        ("gveh", "ergative"),
        ("bu", "absolutive"),
        
        // Other markers
        ("ti", "genitive"),
        ("ye", "possessive"),
        ("ta", "topic"),
        ("wu", "vocative"),
        ("yu", "instrumental"),
        ("ksih", "causal"),
        ("da", "adpositional"),
        ("tsi2h", "postpositional"),
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = assemble_parts_directory(dictionary_dir)?;
    let mut volume = parse_glyph_source(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Replace unique translations for grammar case markers.
    let mut replaced = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_string(&entry.key);
        
        // Check if this is a grammar case marker
        if let Some(short_term) = grammar_mappings.get(key_str.as_str()) {
            // Replace existing unique translations with the short term
            entry.unique_forms.clear();
            entry.unique_forms.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: short_term.to_string(),
                normalized: short_term.to_string(),
            });
            replaced += 1;
        }
    }
    
    // 3. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_volume(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_write(&dictionary_dir.join(name), body.as_bytes())?;
    }
    
    Ok(json!({
        "command": "replace-grammar-unique",
        "dictionary": args[1],
        "replaced": replaced,
        "filesWritten": parts.files.len(),
    }))
}

/// Convert a key (slice of u16) to its string representation.
fn key_to_string(key: &[u16]) -> String {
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