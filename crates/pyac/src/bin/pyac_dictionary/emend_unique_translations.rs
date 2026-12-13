//! Fix entries that have multiple unique translations.
//!
//! This migration ensures each entry has at most one `nwuk ryan` (unique translation).
//! When an entry has multiple unique translations, this keeps only the first one.

use super::*;
use unicode_normalization::UnicodeNormalization;

/// Fix entries with multiple unique translations by keeping only the first one.
///
/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. Scans the dictionary for entries with multiple `unique_forms`, and
/// keeps only the first one. The result is written back over the dictionary
/// directory.
pub(super) fn emend_unique_translations(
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

    // 2. Fix entries with multiple unique translations.
    let mut fixed = 0usize;
    for entry in &mut volume.entries {
        if entry.unique_translation.len() > 1 {
            // Keep only the first unique translation.
            let first = entry.unique_translation.first().cloned();
            entry.unique_translation.clear();
            if let Some(form) = first {
                entry.unique_translation.push(form);
            }
            fixed += 1;
        }
    }

    // 3. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }

    Ok(json!({
        "command": "fix-unique-translations",
        "dictionary": args[1],
        "fixed": fixed,
        "filesWritten": parts.files.len(),
    }))
}
