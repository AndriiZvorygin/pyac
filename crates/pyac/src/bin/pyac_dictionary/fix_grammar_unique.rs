//! Update grammar terms to use short grammar words as unique translations.
//!
//! Grammar words translate to grammar words, not nouns:
//! - ka → "ob" (object marker, not "accusative")
//! - ksuh → "def" (declarative marker, not "factual declarative mood")
//! - etc.

use super::*;
use std::collections::HashMap;

pub(super) fn fix_grammar_unique(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(usage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Define the short grammar word translations
    let grammar_words: HashMap<&str, &str> = [
        // Case markers - short grammar words
        ("ka", "ob"),           // object marker
        ("na", "nom"),          // nominative marker
        ("ti", "gen"),          // genitive marker
        ("ma", "dst"),          // destination marker
        ("so", "src"),          // source marker
        ("ga", "way"),          // way/location marker
        ("swih", "as"),         // essive marker
        ("li", "real"),         // realis mood marker
        ("ksuh", "def"),        // declarative marker
        ("yu", "inst"),         // instrumental marker
        ("ye", "poss"),         // possessive marker
        ("ta", "top"),          // topic marker
        ("wu", "voc"),          // vocative marker
        ("je", "agent"),        // agentive marker
        ("xwih", "pat"),        // patient marker
        ("rweh", "obl"),        // oblique marker
        ("gveh", "erg"),        // ergative marker
        ("bu", "abs"),          // absolutive marker
        
        // Other grammar markers
        ("rwoc", "seq"),        // sequential marker
        ("hl6n", "contact"),    // contact marker
        ("do", "num"),          // number marker
        ("zron", "zero"),       // zero marker
        ("pwoh", "idx"),        // index marker
        ("pcat", "understand"), // understand marker
        ("nyif", "ref"),        // reference marker
        ("nwuk", "uniq"),       // unique marker
        ("ryan", "trans"),      // translation marker
        ("tlat", "word"),       // word marker
        ("kwon", "dict"),       // dictionary marker
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = assemble_parts_directory(dictionary_dir)?;
    let mut volume = parse_glyph_source(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Update unique translations for grammar terms.
    let mut updated = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_string(&entry.key);
        
        // Check if this is a grammar term
        if let Some(short_word) = grammar_words.get(key_str.as_str()) {
            // Update unique_forms to use the short grammar word
            entry.unique_forms.clear();
            entry.unique_forms.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: short_word.to_string(),
                normalized: short_word.to_string(),
            });
            updated += 1;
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
        "command": "fix-grammar-unique",
        "dictionary": args[1],
        "updated": updated,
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