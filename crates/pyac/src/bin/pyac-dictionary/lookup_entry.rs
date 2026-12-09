use pyac::dictionary::{DictionaryFileReader, DictionaryVolumeEntry};
use pyac::word_codec::{decode_key, decode_definition};
use serde_json::{Value, json};
use std::fs::File;

pub fn lookup_dictionaryEntry(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() < 3 {
        return Err("usage: pyac-dictionary lookup-entry <volume.pyac> <pyac-key>".into());
    }
    
    let volume_path = &args[1];
    let pyac_key = &args[2];
    
    let mut reader = DictionaryFileReader::open_with_index(File::open(volume_path)?)?;
    
    // Find the entry by Pyac key
    let key_words: Vec<u16> = decode_key(pyac_key)?;
    
    // Try to read the entry
    match reader.read_dictionaryEntry(&key_words) {
        Ok(Some(entry)) => {
            let mut result = json!({
                "command": "lookup-entry",
                "key": pyac_key,
                "found": true
            });
            
            // Show definition
            if let Some(definition) = &entry.definition {
                let def_text = decode_definition(definition)?;
                result["definition"] = json!(def_text);
            }
            
            // Show lexical forms
            if !entry.translation.is_empty() {
                let mut forms = Vec::new();
                for form in &entry.translation {
                    let form_text = decode_key(&form.words)?;
                    forms.push(form_text);
                }
                result["lexical_forms"] = json!(forms);
            }
            
            // Show unique translations
            if !entry.unique_translations.is_empty() {
                let mut uniques = Vec::new();
                for unique in &entry.unique_translations {
                    let unique_text = decode_key(&unique.words)?;
                    uniques.push(unique_text);
                }
                result["unique_translations"] = json!(uniques);
            } else {
                result["unique_translations"] = json!([]);
            }
            
            // Analysis
            if entry.unique_translations.is_empty() {
                if let Some(definition) = &entry.definition {
                    let def_text = decode_definition(definition)?;
                    result["analysis"] = json!({
                        "status": "missing_unique_translation",
                        "suggestion": format!("Consider creating a unique translation based on: '{}'", def_text)
                    });
                } else {
                    result["analysis"] = json!({
                        "status": "missing_definition_and_unique"
                    });
                }
            } else if entry.unique_translations.len() > 1 {
                result["analysis"] = json!({
                    "status": "multiple_unique_translations",
                    "warning": "Entry has multiple unique translations (should have at most one)"
                });
            } else {
                let unique_text = decode_key(&entry.unique_translations[0].words)?;
                result["analysis"] = json!({
                    "status": "has_unique_translation",
                    "unique_translation": unique_text
                });
            }
            
            Ok(result)
        }
        Ok(None) => {
            Ok(json!({
                "command": "lookup-entry",
                "key": pyac_key,
                "found": false,
                "message": "Entry not found. Try using pyac-dictionary key or entry commands to find the correct Pyac key."
            }))
        }
        Err(e) => Err(format!("Failed to read entry: {}", e).into())
    }
}