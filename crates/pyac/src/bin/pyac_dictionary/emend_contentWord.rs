//! Fix root words to use their proper English translations.
//!
//! Root words (content words) should use their proper English translations,
//! not short grammar word equivalents. Only grammar words (function words)
//! should use short grammar word equivalents.

use super::*;
use std::collections::HashMap;

/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. Rewrites the unique translations of **content-word**, Pyac identifier
/// `tlat nyif` (*"a word to which an independent meaning can be assigned"*),
/// entries to their proper full English translations, so they do not take the
/// short grammar-word equivalents reserved for grammar words.
pub(super) fn emend_contentWord(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Define proper English translations for ROOT WORDS (content words)
    // These are NOT grammar words, so they should use their full English translations
    let root_words: HashMap<&str, &str> = [
        ("ryan", "translation"),   // not "trans"
        ("nwuk", "unique"),        // not "uniq"
        ("nyif", "reference"),     // not "ref"
        ("rwoc", "sequential"),    // not "seq"
        ("kwon", "dictionary"),    // not "dict"
        ("do", "num"),             // number type marker (shortened)
        ("pwoh", "index"),         // not "idx"
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Update unique translations for root words.
    let mut updated = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_spelling(&entry.identifier);
        
        // Check if this is a root word
        if let Some(proper_translation) = root_words.get(key_str.as_str()) {
            // Update unique_forms to use the proper English translation
            entry.unique_translation.clear();
            entry.unique_translation.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: proper_translation.to_string(),
                normalized: proper_translation.to_string(),
            });
            updated += 1;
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
        "command": "fix-root-words",
        "dictionary": args[1],
        "updated": updated,
        "filesWritten": parts.files.len(),
    }))
}

/// Convert a key (slice of u16) to its Pyac spelling.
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
