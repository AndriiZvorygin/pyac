//! See duplicate unique translations, and check a candidate before claiming it.
//!
//! Two modes:
//!
//! * `duplicate-groups <dictionary-directory>` lists every English surface that
//!   more than one entry already claims as its `nwuk ryan` unique translation,
//!   with each claiming entry's key, English lexical forms, and definition, so
//!   the groups can be reviewed and given more appropriate names.
//! * `duplicate-groups <dictionary-directory> <surface>` reports every entry
//!   that already claims `<surface>` as a unique translation (and every entry
//!   carrying it as a lexical form), so a term can be checked for a conflict
//!   before it is finalized.

use super::*;
use pyac::dictionary::{read_dictionary, DictionaryVolumeEntry};
use std::collections::HashMap;
use std::fs;

pub(super) fn duplicate_groups(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 && args.len() != 3 {
        return Err(
            "usage: pyac-dictionary duplicate-groups <dictionary-directory> [surface]\n\
             list duplicate unique translations, or check one candidate surface"
                .into(),
        );
    }

    let dictionary_dir = Path::new(&args[1]);
    if !dictionary_dir.is_dir() {
        return Err(format!("{} is not a directory", args[1]).into());
    }
    let volume_path = dictionary_dir.join("reference.pyac");
    if !volume_path.exists() {
        return Err(format!("{} does not exist", volume_path.display()).into());
    }

    let file = fs::File::open(&volume_path)?;
    let volume = read_dictionary(&file)?;

    // surface -> entries claiming it as a unique translation, in volume order.
    let mut unique_to_entries: HashMap<String, Vec<&DictionaryVolumeEntry>> = HashMap::new();
    for entry in &volume.entries {
        if let Some(unique) = entry.unique_translation.iter().find(|f| f.language == "en") {
            unique_to_entries
                .entry(unique.surface.clone())
                .or_default()
                .push(entry);
        }
    }

    if args.len() == 3 {
        return tell_surface(&volume_path, &args[2], &unique_to_entries, &volume.entries);
    }

    let mut groups: Vec<Value> = unique_to_entries
        .iter()
        .filter(|(_, entries)| entries.len() > 1)
        .map(|(surface, entries)| {
            serde_json::json!({
                "surface": surface,
                "claimants": entries.iter().map(tell_dictionaryEntry).collect::<Vec<_>>(),
            })
        })
        .collect();
    groups.sort_by_key(|g| g["surface"].as_str().unwrap_or("").to_string());

    Ok(serde_json::json!({
        "command": "duplicate-groups",
        "dictionary": args[1],
        "duplicateSurfaces": groups.len(),
        "entriesInvolved": groups.iter().map(|g| g["claimants"].as_array().map_or(0, Vec::len)).sum::<usize>(),
        "groups": groups,
    }))
}

/// **tell**, Pyac key `di`: *"a mood directing the hearer to act"*. Reports
/// every claimant of one candidate surface, for a pre-assignment check.
fn tell_surface(
    volume_path: &Path,
    surface: &str,
    unique_to_entries: &HashMap<String, Vec<&DictionaryVolumeEntry>>,
    entries: &[DictionaryVolumeEntry],
) -> Result<Value, Box<dyn std::error::Error>> {
    let unique_claimants: Vec<&DictionaryVolumeEntry> =
        unique_to_entries.get(surface).cloned().unwrap_or_default();
    let lexical_users: Vec<&DictionaryVolumeEntry> = entries
        .iter()
        .filter(|e| {
            e.translation
                .iter()
                .any(|f| f.language == "en" && f.surface == surface)
        })
        .collect();

    Ok(serde_json::json!({
        "command": "duplicate-groups",
        "path": volume_path,
        "surface": surface,
        "availableAsUnique": unique_claimants.is_empty(),
        "uniqueClaimantCount": unique_claimants.len(),
        "uniqueClaimants": unique_claimants.iter().map(tell_dictionaryEntry).collect::<Vec<_>>(),
        "lexicalUserCount": lexical_users.len(),
        "lexicalUsers": lexical_users.iter().map(tell_dictionaryEntry).collect::<Vec<_>>(),
    }))
}

/// One entry as it should appear in a review listing.
fn tell_dictionaryEntry(entry: &&DictionaryVolumeEntry) -> Value {
    let key = signifyMeaning_dictionaryEntry(&entry.identifier).unwrap_or_else(|_| "?".to_string());
    let lexical: Vec<String> = entry
        .translation
        .iter()
        .filter(|f| f.language == "en")
        .map(|f| f.surface.clone())
        .collect();
    let unique: Option<String> = entry
        .unique_translation
        .iter()
        .find(|f| f.language == "en")
        .map(|f| f.surface.clone());
    let definition = entry
        .source_glosses
        .iter()
        .find(|g| g.language == "en")
        .or_else(|| entry.source_glosses.first())
        .map(|g| g.text.clone());

    serde_json::json!({
        "key": key,
        "lexical": lexical,
        "unique": unique,
        "definition": definition,
    })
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