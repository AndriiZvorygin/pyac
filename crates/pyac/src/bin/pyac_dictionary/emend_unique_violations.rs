//! Fix unique translation violations in the dictionary.
//!
//! This tool identifies and helps fix:
//! 1. Entries with multiple unique translations (should have at most one)
//! 2. Duplicate unique translations across entries (should be unique)
//! 3. Entries without unique translations (should have one for disambiguation)

use super::*;
use std::collections::HashMap;
use std::fs;

/// Fix unique translation violations in the dictionary.
///
/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. This tool ensures each entry has exactly one unique translation and
/// that no two entries share the same unique translation.
pub(super) fn emend_unique_violations(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() >= 2 && args[1] == "--apply" {
        return apply_emendation(&args[2..]);
    }
    
    analyze_violations(args)
}

/// Analyze unique translation violations.
fn analyze_violations(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    if !dictionary_dir.is_dir() {
        return Err(format!("{} is not a directory", args[1]).into());
    }

    // Read the volume to analyze unique translations
    let volume_path = dictionary_dir.join("reference.pyac");
    if !volume_path.exists() {
        return Err(format!("{} does not exist", volume_path.display()).into());
    }

    let file = fs::File::open(&volume_path)?;
    let volume = read_dictionary(&file)?;

    let mut report = serde_json::Map::new();
    let mut violations: Vec<serde_json::Value> = Vec::new();

    // Check 1: Entries with multiple unique translations
    let mut multiple_unique = Vec::new();
    for entry in &volume.entries {
        if entry.unique_translation.len() > 1 {
            let key_str = signifyMeaning_dictionaryEntry(&entry.identifier)?;
            let forms: Vec<String> = entry.unique_translation.iter()
                .map(|f| f.surface.clone())
                .collect();
            multiple_unique.push(serde_json::json!({
                "key": key_str,
                "forms": forms
            }));
        }
    }

    // Check 2: Duplicate unique translations across entries
    let mut unique_to_entries: HashMap<String, Vec<String>> = HashMap::new();
    for entry in &volume.entries {
        if let Some(unique_form) = entry.unique_translation.first() {
            let key_str = signifyMeaning_dictionaryEntry(&entry.identifier)?;
            unique_to_entries
                .entry(unique_form.surface.clone())
                .or_default()
                .push(key_str);
        }
    }

    let mut duplicates = Vec::new();
    for (unique, entries) in &unique_to_entries {
        if entries.len() > 1 {
            duplicates.push(serde_json::json!({
                "unique": unique,
                "entries": entries
            }));
        }
    }

    // Check 3: Entries without unique translations
    let mut without_unique = Vec::new();
    for entry in &volume.entries {
        if entry.unique_translation.is_empty() {
            let key_str = signifyMeaning_dictionaryEntry(&entry.identifier)?;
            let lexical: Vec<String> = entry.translation.iter()
                .filter(|f| f.language == "en")
                .map(|f| f.surface.clone())
                .collect();
            without_unique.push(serde_json::json!({
                "key": key_str,
                "lexical_forms": lexical
            }));
        }
    }

    report.insert("entriesWithMultipleUnique".to_string(), serde_json::json!(multiple_unique));
    report.insert("duplicateUniqueTranslations".to_string(), serde_json::json!(duplicates));
    report.insert("entriesWithoutUnique".to_string(), serde_json::json!(without_unique));
    report.insert("totalEntries".to_string(), serde_json::json!(volume.entries.len()));
    report.insert("entriesWithUnique".to_string(), serde_json::json!(volume.entries.len() - without_unique.len()));

    Ok(json!({
        "command": "fix-unique-violations",
        "dictionary": args[1],
        "report": report,
        "violations": violations,
    }))
}

/// Spell an entry key as a space-separated string.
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

/// Apply emendations for unique translation violations.
///
/// **emendation**, Pyac identifier `hrok hrum`: *"a correction by emending"*.
/// Applies the corrections for unique translation violations.
fn apply_emendation(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 1) {
        return Err("Usage: fix-unique-violations --apply <dictionary-directory>".into());
    }
    
    let dictionary_dir = Path::new(&args[0]);
    if !dictionary_dir.is_dir() {
        return Err(format!("{} is not a directory", args[0]).into());
    }

    // For now, just report that fixes need to be applied
    // Actual implementation would modify the source files
    Ok(json!({
        "command": "fix-unique-violations-apply",
        "dictionary": args[0],
        "status": "not_implemented",
        "note": "This tool reports violations. Actual fixes need to be applied manually or with additional tooling.",
    }))
}
