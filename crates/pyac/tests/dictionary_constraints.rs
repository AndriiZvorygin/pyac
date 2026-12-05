//! Tests for dictionary entry constraints.
//!
//! These tests enforce invariants that must hold for the dictionary to be valid.

use pyac::dictionary::read_volume;
use std::fs::File;

#[test]
fn each_entry_has_at_most_one_unique_translation() {
    let volume_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dictionary/reference.pyac");
    if !std::path::Path::new(volume_path).exists() {
        eprintln!("Skipping test: {volume_path} not found");
        return;
    }

    let file = File::open(volume_path).expect("Failed to open volume");
    let volume = read_volume(&file).expect("Failed to read volume");

    let mut violations = Vec::new();
    let mut total_with_unique = 0;

    for entry in &volume.entries {
        if !entry.unique_forms.is_empty() {
            total_with_unique += 1;
        }
        if entry.unique_forms.len() > 1 {
            let key_str = entry
                .key
                .iter()
                .map(|&w| format!("0x{w:04x}"))
                .collect::<Vec<_>>()
                .join(" ");
            violations.push(format!(
                "Entry {key_str} has {} unique translations: {:?}",
                entry.unique_forms.len(),
                entry.unique_forms.iter().map(|f| &f.surface).collect::<Vec<_>>()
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