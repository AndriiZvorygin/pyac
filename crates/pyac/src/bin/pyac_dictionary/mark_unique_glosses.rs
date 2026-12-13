//! Mark entries with unique English glosses as having unique translations.
//!
//! This migration adds `nwuk ryan` (unique translation) rows for entries whose
//! English gloss is already unique (used by only that one entry in the dictionary).
//! Unlike the catalog migration, this derives the unique forms from the existing
//! dictionary entries rather than reading from an external catalog.
//!
//! The result is that every entry with a unique English gloss will have an explicit
//! `nwuk ryan` row, making it easier for the decoder to identify which entries have
//! unambiguous English translations.

use super::*;
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;

/// Mark entries with unique English glosses as having unique translations.
///
/// **mark unique glosses**: scan the dictionary for entries whose English gloss
/// is used by only that entry, and add a `nwuk ryan` row for each. The result is
/// written back over the dictionary directory.
pub(super) fn mark_unique_glosses(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    let dictionary_dir = Path::new(&args[1]);

    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;

    // 2. Build a map of English surface → list of entries that have it.
    let mut surface_to_entries: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, entry) in volume.entries.iter().enumerate() {
        for form in &entry.translation {
            if form.language == "en" {
                surface_to_entries
                    .entry(form.surface.clone())
                    .or_default()
                    .push(index);
            }
        }
    }

    // 3. Find entries with unique English glosses (surface used by only 1 entry).
    let mut unique_surfaces: HashSet<String> = HashSet::new();
    for (surface, entries) in &surface_to_entries {
        if entries.len() == 1 {
            unique_surfaces.insert(surface.clone());
        }
    }

    // 4. For each entry with a unique English gloss, add nwuk ryan if not present.
    let mut marked = 0usize;
    let mut already_had = 0usize;
    for entry in &mut volume.entries {
        // Find the entry's English glosses.
        let english_glosses: Vec<String> = entry
            .translation
            .iter()
            .filter(|form| form.language == "en")
            .map(|form| form.surface.clone())
            .collect();

        // Check if any of them are unique.
        let has_unique_gloss = english_glosses
            .iter()
            .any(|surface| unique_surfaces.contains(surface));

        if !has_unique_gloss {
            continue;
        }

        // Check if the entry already has a nwuk ryan row.
        let already_has_nwuk = !entry.unique_translation.is_empty();
        if already_has_nwuk {
            already_had += 1;
            continue;
        }

        // Add nwuk ryan for each unique English gloss.
        for surface in &english_glosses {
            if unique_surfaces.contains(surface) {
                entry.unique_translation.push(pyac::dictionary::LexicalForm {
                    language: "en".to_owned(),
                    surface: surface.clone(),
                    normalized: surface.nfc().collect(),
                });
                marked += 1;
            }
        }
    }

    // 5. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }

    Ok(json!({
        "command": "mark-unique-glosses",
        "dictionary": args[1],
        "marked": marked,
        "alreadyHad": already_had,
        "uniqueSurfaces": unique_surfaces.len(),
        "filesWritten": parts.files.len(),
    }))
}