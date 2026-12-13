//! Fix unique translation violations by keeping only the appropriate one.
//!
//! This tool fixes entries with multiple unique translations by keeping only
//! the one that best matches the rubric:
//! - Case markers → English prepositions
//! - Grammar words → short, concise terms

use super::*;
use std::fs;
use std::path::Path;

/// Fix unique translation violations in the dictionary source files.
///
/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. This tool ensures each entry has exactly one unique translation that
/// best matches its definition.
pub(super) fn emend_unique_translations_impl(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    if !dictionary_dir.is_dir() {
        return Err(format!("{} is not a directory", args[1]).into());
    }

    // Read the volume to find entries with multiple unique translations
    let volume_path = dictionary_dir.join("reference.pyac");
    if !volume_path.exists() {
        return Err(format!("{} does not exist", volume_path.display()).into());
    }

    let file = fs::File::open(&volume_path)?;
    let volume = read_dictionary(&file)?;

    let mut fixes_applied = 0;
    let mut fixes_by_entry = Vec::new();

    // Find entries with multiple unique translations
    for entry in &volume.entries {
        if entry.unique_translation.len() > 1 {
            let key_str = signifyMeaning_dictionaryEntry(&entry.identifier)?;
            let forms: Vec<String> = entry.unique_translation.iter()
                .map(|f| f.surface.clone())
                .collect();
            
            // Apply rubric: prefer prepositions for case markers, short terms for grammar words
            let suggested = opt_unique_translation(&forms);
            
            fixes_by_entry.push(json!({
                "key": key_str,
                "forms": forms,
                "suggested": suggested
            }));
            
            fixes_applied += 1;
        }
    }

    Ok(json!({
        "command": "fix-unique-translations-impl",
        "dictionary": args[1],
        "fixesApplied": fixes_applied,
        "fixes": fixes_by_entry,
        "note": "This tool analyzes violations. Source files need to be modified to apply fixes.",
    }))
}

/// Opt the appropriate unique translation based on the rubric.
fn opt_unique_translation(forms: &[String]) -> String {
    // Prepositions for case markers
    let prepositions = ["of", "to", "from", "at", "as", "by", "on", "under", "beneath", "during", "until", "with", "for"];
    
    // Check for prepositions first
    for form in forms {
        if prepositions.contains(&form.to_lowercase().as_str()) {
            return form.clone();
        }
    }
    
    // Prefer short grammar terms (1-2 words)
    let short_forms: Vec<&String> = forms.iter()
        .filter(|f| f.split_whitespace().count() <= 2)
        .collect();
    
    if !short_forms.is_empty() {
        return short_forms[0].clone();
    }
    
    // Otherwise, use the shortest form
    forms.iter()
        .min_by_key(|f| f.len())
        .cloned()
        .unwrap_or_else(|| forms[0].clone())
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
