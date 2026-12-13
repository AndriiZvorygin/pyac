//! Verify translation quality via agent review.
//!
//! This stage reads the mapping produced by `translate-corpus` and outputs a
//! review file where each translation can be marked as verified, suspicious,
//! or rejected. The agent (or human) reviews each entry and writes back the
//! verdicts. Only verified translations are applied by `apply-translations`.

use super::*;
use std::collections::BTreeMap;

/// One translation entry with a verification verdict.
#[derive(Debug, serde::Deserialize)]
struct TranslationEntry {
    word: String,
    language: String,
    translation: String,
}

/// Verification verdict for a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// Translation looks correct.
    Verified,
    /// Translation is suspicious; needs manual review.
    Suspicious,
    /// Translation is wrong; do not apply.
    Rejected,
}

/// Output format for the review file.
#[derive(Debug, serde::Serialize)]
struct ReviewEntry {
    word: String,
    language: String,
    translation: String,
    verdict: Verdict,
    note: Option<String>,
}

/// **translation**, Pyac identifier `ryan` (Wiktionary `en_all_nopic_2026-08`,
/// exact term `translation`): *"the act of translating, in its various senses:
/// the conversion of text from one language to another"*. Verify translations
/// by outputting a review file.
///
/// **verify translations**: read the mapping JSON from `translate-corpus`,
/// output a review file with each translation pre-marked as "suspicious" for
/// manual review. The agent reviews and updates verdicts to "verified" or
/// "rejected". Only verified entries are applied.
pub(super) fn verify_translation(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    // usage: verify-translations <mapping.json> <review-output.json>
    if args.len() != 3 {
        return Err("usage: pyac-dictionary verify-translations <mapping.json> <review.json>".into());
    }
    let mapping_path = Path::new(&args[1]);
    let review_path = Path::new(&args[2]);

    // 1. Read the mapping file.
    let mapping_text = fs::read_to_string(mapping_path)?;
    let mapping: Value = serde_json::from_str(&mapping_text)?;
    let translations: Vec<TranslationEntry> = serde_json::from_value(mapping["translations"].clone())?;

    // 2. Build review entries, all pre-marked as suspicious for manual review.
    let mut review_entries: Vec<ReviewEntry> = Vec::with_capacity(translations.len());
    for entry in &translations {
        review_entries.push(ReviewEntry {
            word: entry.word.clone(),
            language: entry.language.clone(),
            translation: entry.translation.clone(),
            verdict: Verdict::Suspicious,
            note: None,
        });
    }

    // 3. Write the review file.
    let review = json!({
        "command": "verify-translations",
        "mapping": args[1],
        "totalEntries": review_entries.len(),
        "entries": review_entries,
    });
    let review_text = serde_json::to_string_pretty(&review)?;
    atomic_computerDataRecord(review_path, review_text.as_bytes())?;

    Ok(json!({
        "command": "verify-translations",
        "mapping": args[1],
        "review": args[2],
        "totalEntries": review_entries.len(),
        "message": "Review each entry and update verdict to 'verified' or 'rejected'.",
    }))
}

/// Apply only verified translations from a reviewed file.
///
/// **apply verified**: read the review file, filter to only entries with
/// verdict="verified", and apply them to the dictionary. This is the safe
/// version of `apply-translations` that only uses agent-verified translations.
pub(super) fn apply_verified(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    // usage: apply-verified <review.json> <dictionary-directory>
    if args.len() != 3 {
        return Err("usage: pyac-dictionary apply-verified <review.json> <dictionary-directory>".into());
    }
    let review_path = Path::new(&args[1]);
    let dictionary_dir = Path::new(&args[2]);

    // 1. Read the review file.
    let review_text = fs::read_to_string(review_path)?;
    let review: Value = serde_json::from_str(&review_text)?;
    let entries = review["entries"].as_array().ok_or("review file has no entries")?;

    // 2. Filter to verified entries only.
    let mut lookup: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut verified_count = 0usize;
    for entry in entries {
        let verdict = entry["verdict"].as_str().unwrap_or("");
        if verdict != "verified" {
            continue;
        }
        verified_count += 1;
        let word = entry["word"].as_str().ok_or("entry missing word")?;
        let language = entry["language"].as_str().ok_or("entry missing language")?;
        let translation = entry["translation"].as_str().ok_or("entry missing translation")?;
        lookup.insert(
            (word.to_lowercase(), language.to_owned()),
            translation.to_owned(),
        );
    }

    // 3. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;

    // 4. Apply verified translations.
    let mut fixed = 0usize;
    let mut skipped = 0usize;
    for entry in &mut volume.entries {
        let en_surface = entry
            .translation
            .iter()
            .find(|f| f.language == "en")
            .map(|f| f.surface.to_lowercase());
        let Some(en) = &en_surface else { continue };

        for form in &mut entry.translation {
            let base_lang = form.language.split('-').next().unwrap_or(&form.language);
            if form.language.contains('-') {
                continue;
            }
            if !matches!(base_lang, "ar" | "zh" | "ru" | "uk" | "he" | "hi") {
                continue;
            }
            if !form.surface.chars().all(|c| c.is_ascii()) {
                continue;
            }
            if form.surface.to_lowercase() != *en {
                skipped += 1;
                continue;
            }
            let key = (en.clone(), form.language.clone());
            if let Some(translation) = lookup.get(&key) {
                form.surface = translation.clone();
                fixed += 1;
            } else {
                skipped += 1;
            }
        }
    }

    // 5. Re-apportion and write back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }

    Ok(json!({
        "command": "apply-verified",
        "review": args[1],
        "dictionary": args[2],
        "verifiedEntries": verified_count,
        "fixed": fixed,
        "skipped": skipped,
        "filesWritten": parts.files.len(),
    }))
}
