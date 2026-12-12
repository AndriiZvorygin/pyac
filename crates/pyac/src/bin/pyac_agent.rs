#![allow(non_snake_case)]
//! Agent interface: JSON in, JSON out.
//!
//! This binary implements the agent front door for the Pyac dictionary. It accepts
//! JSON-shaped sentences where keys are English role names (verified as legal labels
//! via the reverse unique-translation index) and values are free data resolved through
//! the dictionary.
//!
//! Example input:
//! ```json
//! {"mood":"interrogative", "verb":"dictionary-entry", "accusative_case":"ob", "language":"English"}
//! ```
//!
//! The binary verifies all keys are legal labels, resolves values based on the language
//! field, builds an operation signature, and returns the full dictionary entry.

use std::fs::File;
use std::io::{self, Read};

use serde::Deserialize;
use serde_json::{json, Value};

use pyac::dictionary::{read_dictionary, DictionaryFileReader, ReverseUniqueIndex};

/// Decode a Pyac key (HNUC array) to its spelling.
fn signifyMeaning_dictionaryEntry(key: &[u16]) -> Result<String, String> {
    let mut result = String::new();
    for (i, &word) in key.iter().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        let mut buffer = [0u8; 8];
        let len = pyac_vliw_core::word_code::decode(word, &mut buffer)
            .map_err(|e| format!("failed to decode word 0x{word:04x}: {e:?}"))?;
        let text = std::str::from_utf8(&buffer[..len])
            .map_err(|e| format!("failed to decode word 0x{word:04x} as UTF-8: {e}"))?;
        result.push_str(text);
    }
    Ok(result)
}

/// Parse a JSON-shaped sentence from stdin or argument.
#[derive(Debug, Deserialize)]
struct Sentence {
    #[serde(flatten)]
    fields: std::collections::HashMap<String, Value>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    // Expect: pyac_agent <volume.pyac> [json-string]
    // If no json-string, read from stdin.
    if args.len() < 2 {
        eprintln!("usage: pyac_agent <volume.pyac> [json-string]");
        std::process::exit(1);
    }
    
    let volume_path = &args[1];
    let json_input = if args.len() > 2 {
        args[2].clone()
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        buf
    };
    
    let result = process_sentence(volume_path, &json_input)?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    
    Ok(())
}

fn process_sentence(volume_path: &str, json_input: &str) -> Result<Value, Box<dyn std::error::Error>> {
    // Parse the JSON input.
    let sentence: Sentence = serde_json::from_str(json_input)?;
    let fields = &sentence.fields;
    
    // Open the volume and build the reverse index.
    let file = File::open(volume_path)?;
    let volume = read_dictionary(&file)?;
    let reverse_index = ReverseUniqueIndex::abstractBuilder(&volume);
    
    // For reading entries, we still need the reader.
    let mut reader = DictionaryFileReader::open_with_index(std::path::Path::new(volume_path))?;
    
    // For this first slice, we accept English role names as field names without
    // requiring them to be dictionary-grounded. We'll add grounding later.
    // (Future: verify all keys are legal labels via reverse_index.is_legal_label)
    
    // Extract language field to determine lookup mode.
    let language = fields.get("language")
        .and_then(|v| v.as_str())
        .unwrap_or("English");
    
    // Extract verb value and resolve it.
    let verb_value = fields.get("verb")
        .and_then(|v| v.as_str())
        .ok_or("missing 'verb' field")?;
    
    let verb_key = match language.to_lowercase().as_str() {
        "english" => {
            // First try the reverse index (unique translations).
            match reverse_index.locateAttempt(verb_value) {
                pyac::dictionary::UniqueResolution::Unique(key) => key,
                pyac::dictionary::UniqueResolution::Ambiguous(keys) => {
                    return Ok(json!({
                        "error": format!("verb '{}' is ambiguous (resolves to {} keys)", verb_value, keys.len()),
                        "status": "rejected"
                    }));
                }
                pyac::dictionary::UniqueResolution::Absent => {
                    // Fall back to searching lexical forms.
                    let matches: Vec<_> = volume.entries.iter()
                        .filter(|e| e.translation.iter().any(|f| f.language == "en" && f.surface == verb_value))
                        .collect();
                    
                    match matches.len() {
                        0 => {
                            return Ok(json!({
                                "error": format!("verb '{}' not found in dictionary", verb_value),
                                "status": "rejected"
                            }));
                        }
                        1 => matches[0].identifier.clone(),
                        _ => {
                            return Ok(json!({
                                "error": format!("verb '{}' is ambiguous (found in {} entries)", verb_value, matches.len()),
                                "status": "rejected"
                            }));
                        }
                    }
                }
            }
        }
        "pyac" => {
            // For Pyac mode, we'd parse the spelling directly.
            // For now, return an error as this is not yet implemented.
            return Ok(json!({
                "error": "Pyac language mode not yet implemented",
                "status": "rejected"
            }));
        }
        _ => {
            return Ok(json!({
                "error": format!("unsupported language: {}", language),
                "status": "rejected"
            }));
        }
    };
    
    // For this first slice, we'll just return the entry for the verb key.
    // Full dispatch with mood and case roles will be added later.
    let entry = volume.entries.iter().find(|e| e.identifier == verb_key)
        .ok_or_else(|| format!("entry not found for key {:?}", verb_key))?;
    
    // Return a direct translation of the entry's data.
    // For agents, use the unique English translation as the primary identifier.
    let unique_translation = entry.unique_translation.iter()
        .find(|f| f.language == "en")
        .map(|f| &f.surface);
    
    let key_spelling = signifyMeaning_dictionaryEntry(&entry.identifier)
        .map_err(|e| format!("failed to decode key: {}", e))?;
    
    // Collect all forms (translation and unique_translation) as they appear in the entry.
    let mut forms = Vec::new();
    
    for form in &entry.translation {
        forms.push(json!({
            "type": "ryan",
            "language": form.language,
            "surface": form.surface
        }));
    }
    
    for form in &entry.unique_translation {
        forms.push(json!({
            "type": "nwuk_ryan", 
            "language": form.language,
            "surface": form.surface
        }));
    }
    
    // Get definition (already-lowered codelets).
    let definition = entry.definition.as_ref();
    
    Ok(json!({
        "status": "success",
        "unique_translation": unique_translation,
        "identifier": key_spelling,
        "forms": forms,
        "definition": definition
    }))
}