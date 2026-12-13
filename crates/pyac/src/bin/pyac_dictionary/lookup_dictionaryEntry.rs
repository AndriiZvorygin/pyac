use super::*;
use pyac::dictionary::{read_dictionary, DictionaryVolumeEntry};
use serde_json::{json, Value};
use std::fs;
use pyac_vliw_core::{text_encode::first_word_length, word_code};

/// Parse a Pyac text key into word codes using the glyph parser.
/// 
/// Since spaces are not meaningful in Pyac, this function uses the glyph parser's
/// word boundary detection to split the text into words, then encodes each word.
fn linguisticCommunicationProcess_key_parser(text: &str) -> Result<Vec<u16>, Box<dyn std::error::Error>> {
    let bytes = text.as_bytes();
    let mut words = Vec::new();
    let mut pos = 0;
    
    while pos < bytes.len() {
        // Skip spaces (they're not meaningful in Pyac)
        if bytes[pos] == b' ' {
            pos += 1;
            continue;
        }
        
        // Use glyph parser to detect word boundary
        let remaining = &bytes[pos..];
        match first_word_length(remaining) {
            Some(len) => {
                let word_bytes = &remaining[..len];
                let word_str = std::str::from_utf8(word_bytes)?;
                
                // Encode the word using word_code::encode
                match word_code::encode(word_str) {
                    Ok(code) => words.push(code),
                    Err(e) => return Err(format!("failed to encode word '{}': {:?}", word_str, e).into()),
                }
                
                pos += len;
            }
            None => {
                // If we can't detect a word boundary, try encoding the rest as one word
                let rest = &remaining[..];
                let rest_str = std::str::from_utf8(rest)?;
                match word_code::encode(rest_str) {
                    Ok(code) => words.push(code),
                    Err(_) => return Err(format!("failed to parse Pyac key at position {}: '{}'", pos, rest_str).into()),
                }
                break;
            }
        }
    }
    
    if words.is_empty() {
        return Err("empty or invalid Pyac key".into());
    }
    
    Ok(words)
}

pub(super) fn lookup_dictionaryEntry(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 3 {
        return Err(instructionalMessage().into());
    }
    
    let volume_path = Path::new(&args[1]);
    let target_key = &args[2];
    
    // Read the volume
    let file = fs::File::open(volume_path)?;
    let volume = read_dictionary(&file)?;
    
    // Parse the target key into word codes using proper Pyac parsing
    let target_words = linguisticCommunicationProcess_key_parser(target_key)?;
    
    // Find the entry by matching the parsed word codes
    let entry = volume.entries.iter().find(|e| {
        e.identifier == target_words
    });
    
    match entry {
        Some(entry) => {
            let mut result = json!({
                "command": "lookup-entry",
                "path": volume_path,
                "key": target_key,
                "found": true
            });
            
            // Add definition if available
            if !entry.source_glosses.is_empty() {
                let first_gloss = &entry.source_glosses[0];
                result["definition"] = json!(first_gloss.text);
                result["definitionLanguage"] = json!(first_gloss.language);
            }
            
            // Add lexical forms
            let lexical_forms: Vec<_> = entry.translation.iter().map(|f| json!({
                "language": f.language,
                "surface": f.surface
            })).collect();
            if !lexical_forms.is_empty() {
                result["lexicalForms"] = json!(lexical_forms);
            }
            
            // Add unique forms
            let unique_forms: Vec<_> = entry.unique_translation.iter().map(|f| json!({
                "language": f.language,
                "surface": f.surface
            })).collect();
            if !unique_forms.is_empty() {
                result["uniqueForms"] = json!(unique_forms);
            }
            
            // Add source links
            if !entry.source_links.is_empty() {
                let link_list: Vec<_> = entry.source_links.iter().map(|l| json!({
                    "dataset": l.dataset,
                    "release": l.release,
                    "identifier": l.identifier,
                    "relation": l.relation
                })).collect();
                result["sourceLinks"] = json!(link_list);
            }
            
            // Add analysis
            let has_definition = !entry.source_glosses.is_empty();
            let has_unique_en = entry.unique_translation.iter().any(|f| f.language == "en");
            
            if !has_unique_en {
                result["analysis"] = json!({
                    "status": "missing_unique_translation",
                    "suggestion": if has_definition {
                        "Consider creating a unique translation based on the definition"
                    } else {
                        "Entry lacks both definition and unique translation"
                    }
                });
            } else if entry.unique_translation.len() > 1 {
                result["analysis"] = json!({
                    "status": "multiple_unique_translations",
                    "warning": "Entry has multiple unique translations (should have at most one)"
                });
            } else {
                let unique = entry.unique_translation.iter()
                    .find(|f| f.language == "en")
                    .unwrap();
                result["analysis"] = json!({
                    "status": "has_unique_translation",
                    "unique_translation": unique.surface
                });
            }
            
            Ok(result)
        }
        None => {
            Ok(json!({
                "command": "lookup-entry",
                "path": volume_path,
                "key": target_key,
                "found": false,
                "message": "Entry not found. Try using pyac-dictionary key or entry commands to find the correct Pyac key."
            }))
        }
    }
}

/// Spell a key as its Pyac spelling.
fn key_spelling(key: &[u16]) -> Result<String, Box<dyn std::error::Error>> {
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