//! Apply a translation mapping file to fix corrupted foreign translations.
//!
//! This migration reads the mapping produced by `translate-corpus` and replaces
//! each corrupted Latin-script surface in a non-Latin language with the
//! translated native-script surface. Only entries whose current surface still
//! matches the English word exactly are touched, so manual corrections made
//! between the audit and the apply are never overwritten.

use super::*;
use std::collections::BTreeMap;

/// One translation result from the mapping file.
#[derive(Debug, serde::Deserialize)]
struct TranslationEntry {
    word: String,
    language: String,
    translation: String,
}

/// **translation**, Pyac identifier `ryan` (Wiktionary `en_all_nopic_2026-08`,
/// exact term `translation`): *"the act of translating, in its various senses:
/// the conversion of text from one language to another"*. Apply translations
/// from a mapping file to the glyph source.
///
/// **apply translations**: read the mapping JSON produced by `translate-corpus`,
/// find each entry whose non-Latin surface still equals the English word, and
/// replace it with the translated surface. Writes the fixed glyph tree back.
pub(super) fn apply_translation(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    // usage: apply-translations <mapping.json> <dictionary-directory>
    if args.len() != 3 {
        return Err("usage: pyac-dictionary apply-translations <mapping.json> <dictionary-directory>".into());
    }
    let mapping_path = Path::new(&args[1]);
    let dictionary_dir = Path::new(&args[2]);

    // 1. Read the mapping file.
    let mapping_text = fs::read_to_string(mapping_path)?;
    let mapping: Value = serde_json::from_str(&mapping_text)?;
    let translations: Vec<TranslationEntry> = serde_json::from_value(mapping["translations"].clone())?;

    // 2. Build lookup: (english_word_lowercase, language) -> translation.
    let mut lookup: BTreeMap<(String, String), String> = BTreeMap::new();
    for entry in &translations {
        lookup.insert(
            (entry.word.to_lowercase(), entry.language.clone()),
            entry.translation.clone(),
        );
    }

    // 3. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;

    // 4. Fix entries: for each entry, check each non-Latin translation form.
    //    If the surface is Latin-only and equals the English surface (case-insensitive),
    //    replace it with the mapped translation.
    let mut fixed = 0usize;
    let mut skipped = 0usize;
    for entry in &mut volume.entries {
        // Find the English surface for this entry.
        let en_surface = entry
            .translation
            .iter()
            .find(|f| f.language == "en")
            .map(|f| f.surface.to_lowercase());
        let Some(en) = &en_surface else { continue };

        for form in &mut entry.translation {
            let base_lang = form.language.split('-').next().unwrap_or(&form.language);
            // Only touch non-Latin languages without subtags.
            if form.language.contains('-') {
                continue;
            }
            if !matches!(base_lang, "ar" | "zh" | "ru" | "uk" | "he" | "hi") {
                continue;
            }
            // Only fix if the surface is Latin-only and matches English.
            if !form.surface.chars().all(|c| c.is_ascii()) {
                continue;
            }
            if form.surface.to_lowercase() != *en {
                skipped += 1;
                continue;
            }
            // Look up the translation.
            let key = (en.clone(), form.language.clone());
            if let Some(translation) = lookup.get(&key) {
                form.surface = translation.clone();
                fixed += 1;
            } else {
                skipped += 1;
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
        "command": "apply-translations",
        "mapping": args[1],
        "dictionary": args[2],
        "fixed": fixed,
        "skipped": skipped,
        "filesWritten": parts.files.len(),
    }))
}
