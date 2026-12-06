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
    
    // Define short grammar word translations for GRAMMAR WORDS only
    // Root words (content words) should use their proper English translations from the dictionary
    let grammar_words: HashMap<&str, &str> = [
        // Case markers (grammar words) - core cases already have short uniques
        ("ka", "ob"),           // object/accusative case marker
        ("na", "nom"),          // nominative case marker
        ("ti", "gen"),          // genitive case marker
        ("ma", "to"),           // destination case marker (preposition)
        ("so", "from"),         // source case marker (preposition)
        ("ga", "at"),           // way/location case marker (preposition)
        ("swih", "as"),         // essive case marker (preposition)
        ("yu", "by"),           // instrumental case marker (preposition)
        ("ye", "poss"),         // possessive marker
        
        // Secondary case markers - shortened from verbose forms
        ("yi", "unto"),         // dative case (direction towards indirect object)
        ("da", "adp"),          // adpositional case
        ("we", "via"),          // vialis case (route along which motion proceeds)
        ("te", "where"),        // location case (place where action occurs)
        ("de", "each"),         // distributive case (per or each)
        ("pwih", "from-under"), // ablative case (movement away from under)
        ("sii", "than"),        // superlative case (thing compared against; tone variant: si7)
        ("vwih", "evit"),       // evitative case
        ("dzih", "owned"),      // possessed case (thing possessed)
        ("gvih", "recip"),      // pegative case (recipient)
        ("sai", "assoc"),       // associative case (tone variant: sa7)
        ("tai", "toward"),      // locative-directional case (motion w.r.t. place; tone variant: ta7)
        ("txih", "from-state"), // exessive case (change away from state)
        ("vyah", "adv"),        // adverbial case
        ("pwah", "for"),        // benefactive case (for whose benefit)
        ("nwah", "accord"),     // evidential case (source of information)
        ("twah", "out"),        // elative case (movement out of)
        ("jlah", "from-index"), // sequence source case (origin in sequence)
        ("bvah", "without"),    // abessive case (lack or absence)
        ("dvah", "near"),       // adessive case (adjacent location)
        ("fyuh", "max"),        // limit destination case (upper bound)
        ("kwuh", "min"),        // limit source case (lower bound)
        ("fwuh", "to-index"),   // sequence destination case (endpoint in sequence)
        ("nyeh", "init"),       // initiative case (participant who initiates)
        ("lweh", "whither"),    // allative case (movement onto/to adjacency)
        ("greh", "around"),     // centric case (thing around which arranged)
        ("zreh", "exo"),        // exocentric case
        ("pxeh", "part"),       // partitive case (object affected partially)
        ("ryoh", "prosec"),     // prosecutive case (movement along)
        ("pwoh", "by-index"),   // sequence way case (manner/path through sequence)
        ("twoh", "quote"),      // quotative case (material being quoted)
        ("lwoh", "at-place"),   // locative case (place where action occurs)
        ("dwoh", "how-much"),   // quantity way case (manner of quantity measurement)
        ("tloh", "mult"),       // multiplicative case (multiplicative aspect/frequency)
        ("pxoh", "prol"),       // prolative case
        ("dxoh", "modal"),      // modal case (ability/intention/necessity)
        ("tsiih", "ante"),      // antessive case (spatial relation preceding; tone variant: tsi7h)
        ("tsiuh", "post"),      // postpositional case (expressed by postposition; tone variant: tsi2h)
        
        // Mood markers (grammar words)
        ("li", "real"),         // realis mood marker
        ("ksuh", "def"),        // declarative mood marker
        
        // Clause role markers (grammar words)
        ("ta", "top"),          // topic marker
        ("wu", "voc"),          // vocative marker
        ("je", "agent"),        // agentive case marker
        ("xwih", "pat"),        // patient case marker
        ("rweh", "obl"),        // oblique case marker
        ("gveh", "erg"),        // ergative case marker
        ("bu", "abs"),          // absolutive case marker
        
        // NOTE: Root words are NOT included here:
        // - tlat (word), kwon (dictionary), ryan (translation), nwuk (unique),
        // - do (number), zron (zero), pwoh (index), pcat (understand),
        // - nyif (connotation), rwoc (sequential), hl6n (contact)
        // These should use their proper English translations from the dictionary.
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