//! Tests for dictionary entry constraints.
//!
//! These tests enforce invariants that must hold for the dictionary to be valid.

use pyac::dictionary::read_dictionary;
use std::fs::File;

#[test]
fn each_entry_has_at_most_one_unique_translation() {
    let volume_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dictionary/reference.pyac");
    if !std::path::Path::new(volume_path).exists() {
        eprintln!("Skipping test: {volume_path} not found");
        return;
    }

    let file = File::open(volume_path).expect("Failed to open volume");
    let volume = read_dictionary(&file).expect("Failed to read volume");

    let mut violations = Vec::new();
    let mut total_with_unique = 0;

    for entry in &volume.entries {
        if !entry.unique_translation.is_empty() {
            total_with_unique += 1;
        }
        if entry.unique_translation.len() > 1 {
            let key_str = entry
                .identifier
                .iter()
                .map(|&w| format!("0x{w:04x}"))
                .collect::<Vec<_>>()
                .join(" ");
            violations.push(format!(
                "Entry {key_str} has {} unique translations: {:?}",
                entry.unique_translation.len(),
                entry.unique_translation.iter().map(|f| &f.surface).collect::<Vec<_>>()
            ));
        }
    }

    eprintln!("Total entries with unique translations: {}", total_with_unique);
    eprintln!("Entries with multiple unique translations: {}", violations.len());

    assert!(
        violations.is_empty(),
        "Found {} entries with multiple unique translations (first 10):\n{}",
        violations.len(),
        violations.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn no_duplicate_unique_translations_across_entries() {
    let volume_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dictionary/reference.pyac");
    if !std::path::Path::new(volume_path).exists() {
        eprintln!("Skipping test: {volume_path} not found");
        return;
    }

    let file = File::open(volume_path).expect("Failed to open volume");
    let volume = read_dictionary(&file).expect("Failed to read volume");

    // Build a map of unique translation -> list of entry keys
    use std::collections::HashMap;
    let mut unique_to_entries: HashMap<String, Vec<String>> = HashMap::new();

    for entry in &volume.entries {
        if let Some(unique_form) = entry.unique_translation.first() {
            let key_str = entry
                .identifier
                .iter()
                .map(|&w| {
                    let mut buffer = [0u8; 8];
                    if let Ok(len) = pyac_vliw_core::word_code::decode(w, &mut buffer) {
                        std::str::from_utf8(&buffer[..len]).unwrap_or("?").to_string()
                    } else {
                        format!("0x{w:04x}")
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            
            unique_to_entries
                .entry(unique_form.surface.clone())
                .or_default()
                .push(key_str);
        }
    }

    // Find duplicates
    let mut duplicates = Vec::new();
    for (unique, entries) in &unique_to_entries {
        if entries.len() > 1 {
            duplicates.push(format!(
                "Unique translation '{unique}' is used by {} entries: {:?}",
                entries.len(),
                entries
            ));
        }
    }

    eprintln!("Total unique translations: {}", unique_to_entries.len());
    eprintln!("Duplicate unique translations: {}", duplicates.len());

    assert!(
        duplicates.is_empty(),
        "Found {} duplicate unique translations (first 10):\n{}",
        duplicates.len(),
        duplicates.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
    );
}