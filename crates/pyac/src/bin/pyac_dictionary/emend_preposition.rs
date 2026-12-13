//! Fix case markers to use English prepositions as unique translations.
//!
//! Case markers that indicate spatial/grammatical relationships should use
//! English prepositions: so→from, ma→to, ga→at, ti→of, yu→by, etc.
//!
//! Mood markers and subject/object markers should NOT become prepositions.

use super::*;
use std::collections::HashMap;

/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. Rewrites the unique translations of case-marker entries to their
/// English **preposition**, Pyac identifier `psi2s` (*"a function word that
/// combines with a noun or pronoun or noun phrase to form a prepositional
/// phrase"*), so spatial/grammatical case markers read as prepositions.
pub(super) fn emend_preposition(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Case markers that should become English prepositions
    let preposition_markers: HashMap<&str, &str> = [
        // Spatial/directional case markers → English prepositions
        ("so", "from"),      // source case → "from"
        ("ma", "to"),        // destination case → "to"
        ("ga", "at"),        // way/location case → "at"
        ("ti", "of"),        // genitive case → "of"
        ("swih", "as"),      // essive case → "as"
        ("yu", "by"),        // instrumental case → "by"
        
        // Interior/surface/under cases → English prepositions
        ("twah", "out of"),  // elative case → "out of"
        ("nweh", "in"),      // inessive case → "in"
        ("twih", "into"),    // illative case → "into"
        ("lwih", "off"),     // delative case → "off"
        ("psuh", "on"),      // superessive case → "on"
        ("sweh", "onto"),    // sublative case → "onto"
        ("pwih", "from under"), // ablative case → "from under"
        ("bveh", "under"),   // subessive case → "under"
        ("gvah", "beneath"), // lative case → "beneath"
        
        // Time cases → English prepositions
        ("tsi7h", "since"),  // antessive case → "since"
        ("myah", "during"),  // temporal case → "during"
        ("tweh", "until"),   // terminative case → "until"
        
        // State/person/social cases → English prepositions
        ("txih", "from state"), // exessive case → "from state"
        ("kxeh", "become"),     // to case → "become"
        ("mwah", "with"),       // comitative case → "with"
        ("yi", "for"),          // dative case → "for"
        ("sa7", "among"),       // associative case → "among"
        ("pwah", "into group"), // benefactive case → "into group"
        
        // Discourse/quantity/limit/sequence cases → English prepositions
        ("nwah", "according to"), // evidential case → "according to"
        ("twoh", "to text"),      // quotative case → "to text"
        ("dwoh", "by"),           // multiplicative case → "by"
        ("bweh", "per"),          // quantity destination → "per"
        ("kwuh", "at least"),     // limit source → "at least"
        ("pwuh", "exactly"),      // limit way → "exactly"
        ("fyuh", "at most"),      // limit destination → "at most"
        ("jlah", "from index"),   // sequence source → "from index"
        ("pwoh", "at index"),     // sequence way → "at index"
        ("fwuh", "to index"),     // sequence destination → "to index"
        ("lwah", "along"),        // perlative case → "along"
        
        // Clause role markers that are prepositions
        ("je", "by"),            // agentive case → "by"
        ("ksih", "because"),     // causal case → "because"
        
        // Possession
        ("ye", "of"),            // possessive marker → "of"
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Update unique translations for preposition markers.
    let mut updated = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_spelling(&entry.identifier);
        
        // Check if this is a preposition marker
        if let Some(preposition) = preposition_markers.get(key_str.as_str()) {
            // Update unique_forms to use the English preposition
            entry.unique_translation.clear();
            entry.unique_translation.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: preposition.to_string(),
                normalized: preposition.to_string(),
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
        "command": "fix-prepositions",
        "dictionary": args[1],
        "updated": updated,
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
