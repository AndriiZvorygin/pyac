//! Audit foreign language translations for corruption.
//!
//! This tool identifies entries where non-Latin script languages (Hindi, Hebrew,
//! Chinese, Russian, Ukrainian, etc.) have Latin-script surfaces that match the
//! English translation exactly — indicating a bulk import error where the English
//! word was copied instead of providing a proper native-script translation.

use super::*;
use std::collections::HashMap;

/// Languages that should use non-Latin scripts but may have corrupted Latin entries.
const NON_LATIN_LANGUAGES: &[&str] = &[
    "ar", // Arabic
    "zh", // Chinese
    "ru", // Russian
    "uk", // Ukrainian
    "he", // Hebrew
    "hi", // Hindi
    "ja", // Japanese
    "ko", // Korean
    "th", // Thai
    "el", // Greek
];

/// Check if a string contains only ASCII/Latin characters.
fn is_latin_only(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii())
}

/// Get the base language code (strip subtags like zh-Latn-pinyin).
fn base_language(lang: &str) -> &str {
    lang.split('-').next().unwrap_or(lang)
}

/// **translation**, Pyac identifier `ryan` (Wiktionary `en_all_nopic_2026-08`,
/// exact term `translation`): *"the act of translating, in its various senses:
/// the conversion of text from one language to another"*. Audit foreign
/// translations and report corrupted entries.
///
/// **audit foreign translations**: scan the dictionary for entries where a
/// non-Latin language has a Latin-script surface that matches the English
/// translation exactly. Output a JSON report of all suspect entries.
pub(super) fn audit_foreign_translation(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    let dictionary_dir = Path::new(&args[1]);

    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;

    // 2. Build a map of entry key -> English surface for comparison.
    let mut english_surfaces: HashMap<String, String> = HashMap::new();
    for entry in &volume.entries {
        let key = entry.identifier.iter().map(|w| format!("{:04x}", w)).collect::<String>();
        if let Some(en_form) = entry.translation.iter().find(|f| f.language == "en") {
            english_surfaces.insert(key, en_form.surface.to_lowercase());
        }
    }

    // 3. Find suspicious entries where non-Latin lang has Latin surface matching English.
    let mut suspects = Vec::new();
    let mut lang_counts: HashMap<String, usize> = HashMap::new();

    for entry in &volume.entries {
        let key = entry.identifier.iter().map(|w| format!("{:04x}", w)).collect::<String>();
        let en_surface = english_surfaces.get(&key);

        for form in &entry.translation {
            let base_lang = base_language(&form.language);
            
            // Skip if not a non-Latin language or has subtag (like zh-Latn-pinyin)
            if !NON_LATIN_LANGUAGES.contains(&base_lang) || form.language.contains('-') {
                continue;
            }

            // Check if surface is Latin-only and matches English exactly
            if is_latin_only(&form.surface) {
                if let Some(en) = en_surface {
                    if form.surface.to_lowercase() == *en {
                        suspects.push(json!({
                            "key": key,
                            "language": form.language,
                            "surface": form.surface,
                            "englishMatch": en,
                        }));
                        *lang_counts.entry(base_lang.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // 4. Sort suspects by language then key for easier review.
    suspects.sort_by(|a, b| {
        let lang_a = a["language"].as_str().unwrap_or("");
        let lang_b = b["language"].as_str().unwrap_or("");
        let key_a = a["key"].as_str().unwrap_or("");
        let key_b = b["key"].as_str().unwrap_or("");
        lang_a.cmp(lang_b).then(key_a.cmp(key_b))
    });

    Ok(json!({
        "command": "audit-foreign-translations",
        "dictionary": args[1],
        "totalSuspects": suspects.len(),
        "byLanguage": lang_counts,
        "suspects": suspects,
    }))
}
