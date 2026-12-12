//! Enforcement tool: validate that Rust function names with rust_handler annotations
//! match their operation signature's Pyash English rendering.
//!
//! This binary reads the dictionary volume, builds a lookup table from entry
//! identifiers to their unique translations, and validates each function name
//! against its signature using `validityConfirmation_function_name_against_signatureMark`.

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use pyac::dictionary::{
    read_dictionary, signatureMark_to_pyash_englishLanguage,
    validityConfirmation_function_name_against_signatureMark,
};
use pyac_vliw_core::word_code;

/// The Pya spelling of one word (HNUC), as a string; a word that does not
/// decode falls back to a hex literal.
fn word_spelling(word: u16) -> String {
    let mut buffer = [0u8; 8];
    match word_code::decode_tone_approximation(word, &mut buffer) {
        Ok(length) => String::from_utf8_lossy(&buffer[..length]).into_owned(),
        Err(_) => format!("0x{word:04x}"),
    }
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Spells a Pyac key (array of HNUCs) to a
/// space-separated string; a word that does not decode falls back to hex.
fn key_spelling(key: &[u16]) -> String {
    key.iter()
        .map(|&w| word_spelling(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Build a lookup table mapping Pyac spellings to English unique translations.
fn abstractBuilder_lookup(volume: &pyac::dictionary::DictionaryVolume) -> HashMap<String, String> {
    let mut lookup = HashMap::new();
    
    for entry in &volume.entries {
        let pyac_spelling = key_spelling(&entry.identifier);
        
        // Prefer unique_translation, fall back to first translation.
        let english = if let Some(unique) = entry.unique_translation.first() {
            &unique.surface
        } else if let Some(trans) = entry.translation.first() {
            &trans.surface
        } else {
            continue;
        };
        
        lookup.insert(pyac_spelling, english.clone());
    }
    
    lookup
}

/// Validate all function names with rust_handler annotations against their signatures.
pub(super) fn enforce_naming(args: &[String]) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    // args[0] is the command name "enforce-naming", args[1] is the volume path.
    let volume_path = args.get(1).ok_or("enforce-naming requires a volume path")?;
    let file = File::open(volume_path)?;
    let volume = read_dictionary(file)?;
    
    let lookup = abstractBuilder_lookup(&volume);
    
    let mut violations = Vec::new();
    let mut checked = 0;
    
    for entry in &volume.entries {
        for signature in &entry.operation_signatures {
            if let Some(ref handler) = signature.rust_handler {
                checked += 1;
                
                // Extract function name from handler path (e.g., "file.rs::function_name")
                let function_name = handler.split("::").nth(1).unwrap_or(handler);
                
                // Validate the function name against the signature.
                if let Err(error) = validityConfirmation_function_name_against_signatureMark(
                    function_name,
                    signature,
                    &lookup,
                ) {
                    violations.push(serde_json::json!({
                        "handler": handler,
                        "function_name": function_name,
                        "entry_key": key_spelling(&entry.identifier),
                        "error": error,
                    }));
                }
            }
        }
    }
    
    Ok(serde_json::json!({
        "checked": checked,
        "violations": violations.len(),
        "details": violations,
        "ok": violations.is_empty(),
    }))
}
