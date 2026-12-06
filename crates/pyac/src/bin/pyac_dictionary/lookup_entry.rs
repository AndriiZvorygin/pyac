use super::*;
use pyac::dictionary::{read_volume, DictionaryVolumeEntry};
use serde_json::{json, Value};
use std::fs;

pub(super) fn lookup_entry(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 3 {
        return Err(usage().into());
    }
    
    let volume_path = Path::new(&args[1]);
    let target_key = &args[2];
    
    // Read the volume
    let file = fs::File::open(volume_path)?;
    let volume = read_volume(&file)?;
    
    // Normalize target key by removing spaces (spaces are not meaningful in Pyac)
    let normalized_target = target_key.replace(' ', "");
    
    // Find the entry by matching the spelled-out key (also normalized)
    let entry = volume.entries.iter().find(|e| {
        if let Ok(spelled) = spell_key(&e.key) {
            let normalized_spelled = spelled.replace(' ', "");
            normalized_spelled == normalized_target
        } else {
            false
        }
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
            let lexical_forms: Vec<_> = entry.lexical_forms.iter().map(|f| json!({
                "language": f.language,
                "surface": f.surface
            })).collect();
            if !lexical_forms.is_empty() {
                result["lexicalForms"] = json!(lexical_forms);
            }
            
            // Add unique forms
            let unique_forms: Vec<_> = entry.unique_forms.iter().map(|f| json!({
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
            let has_unique_en = entry.unique_forms.iter().any(|f| f.language == "en");
            
            if !has_unique_en {
                result["analysis"] = json!({
                    "status": "missing_unique_translation",
                    "suggestion": if has_definition {
                        "Consider creating a unique translation based on the definition"
                    } else {
                        "Entry lacks both definition and unique translation"
                    }
                });
            } else if entry.unique_forms.len() > 1 {
                result["analysis"] = json!({
                    "status": "multiple_unique_translations",
                    "warning": "Entry has multiple unique translations (should have at most one)"
                });
            } else {
                let unique = entry.unique_forms.iter()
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
fn spell_key(key: &[u16]) -> Result<String, Box<dyn std::error::Error>> {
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