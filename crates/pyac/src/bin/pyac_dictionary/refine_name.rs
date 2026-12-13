//! Suggest names the naming gate will accept, with the evidence for each.
//!
//! **refine**, Pyac key `hze2t`: this takes the dictionary's own material and
//! returns what an author needs at the moment of naming a function: which words
//! are legal, and what each one means.
//!
//! `grounding` answers "is this word legal". That is necessary and not enough: an
//! author who learns `record` is rejected still has to find a word that is
//! accepted, and a two-state answer sends them looking for a different concept
//! when the concept exists and only the bare word does not.
//!
//! So there are three states:
//!
//! - **grounded** — a complete unique translation. Legal in a function name.
//! - **surface-only** — the dictionary carries the word as a translation of some
//!   entry, but no entry is glossed with it alone. The concept exists; the bare
//!   word does not name it. A compound does.
//! - **absent** — the dictionary does not know the word.
//!
//! Every grounded or surface-only word is reported with the Pyac key, the unique
//! translation, and the definition, because a name chosen from a list of strings
//! is a guess and a name chosen from a definition is a decision.
//!
//! The input is the authored glyph directory, compiled in memory. Reading the
//! committed volume would be faster but would tie a naming tool to a build
//! artifact, and the source is what an author is editing anyway.

use super::*;
use pyac::dictionary::{
    DictionaryVolumeEntry, foregather_parts, concept_words_from_authored_informationSource, glyph_informationSource_parser,
};
use std::collections::BTreeMap;
use std::fs;

/// Everything the dictionary says about one candidate word.
struct WordEvidence {
    word: String,
    state: &'static str,
    entries: Vec<Value>,
}

fn read_word_form(entry: &DictionaryVolumeEntry) -> Vec<String> {
    entry
        .translation
        .iter()
        .filter(|form| form.language == "en")
        .map(|form| form.surface.to_ascii_lowercase())
        .collect()
}

/// The entry's **unique translation**, carried by a `nwuk ryan li` row.
///
/// A plain `ryan li` row is an ordinary translation: one English word can be a
/// translation of many keys, which is why `surface-only` exists as a state. A
/// `nwuk ryan li` row carries the disambiguating English handle that resolves
/// back to this key alone, and it is the only thing the naming gate accepts.
///
/// The `ka` that precedes them in the glyph source belongs to the value phrase,
/// not to the verb: the verb phrase and its mood are `nwuk ryan li`.
fn tell_of_word_part(entry: &DictionaryVolumeEntry) -> Option<String> {
    entry
        .unique_translation
        .iter()
        .find(|form| form.language == "en")
        .map(|form| form.surface.clone())
}

/// The definition the entry carries, preferring English.
fn tell_of_line(entry: &DictionaryVolumeEntry) -> Option<String> {
    entry
        .source_glosses
        .iter()
        .find(|gloss| gloss.language == "en")
        .or_else(|| entry.source_glosses.first())
        .map(|gloss| gloss.text.clone())
}

pub(super) fn tell_name_evidence(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() < 3 {
        return Err(
            "usage: pyac-dictionary refine-name <dictionary-directory> <word> [word...]".into(),
        );
    }

    let dictionary_root = Path::new(&args[1]);
    let candidates: Vec<String> = args[2..]
        .iter()
        .map(|word| word.to_ascii_lowercase())
        .collect();

    let build_start = Instant::now();
    let concept_words = concept_words_from_authored_informationSource(dictionary_root)?;

    let mut parts: BTreeMap<String, String> = BTreeMap::new();
    for entry in fs::read_dir(dictionary_root)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "pya") {
            let name = path
                .file_name()
                .expect("dictionary source has a filename")
                .to_string_lossy()
                .into_owned();
            parts.insert(name, fs::read_to_string(&path)?);
        }
    }
    let source = foregather_parts(&parts)?;
    let volume = glyph_informationSource_parser(&source)?;

    let mut evidence: Vec<WordEvidence> = Vec::new();
    for word in &candidates {
        let mut entries = Vec::new();
        for entry in &volume.entries {
            let surfaces = read_word_form(entry);
            if !surfaces.iter().any(|surface| surface == word) {
                continue;
            }
            entries.push(json!({
                "key": entry.identifier,
                "uniqueTranslation": tell_of_word_part(entry),
                "definition": tell_of_line(entry),
            }));
        }
        // Report the entries whose own unique translation is the word first; they
        // are the ones that name the concept rather than merely mention it.
        entries.sort_by_key(|entry| {
            usize::from(entry["uniqueTranslation"].as_str() != Some(word.as_str()))
        });
        entries.truncate(5);

        let state = if concept_words.contains(word) {
            "grounded"
        } else if entries.is_empty() {
            "absent"
        } else {
            "surface-only"
        };
        evidence.push(WordEvidence {
            word: word.clone(),
            state,
            entries,
        });
    }

    let report: Vec<Value> = evidence
        .into_iter()
        .map(|item| {
            json!({
                "word": item.word,
                "state": item.state,
                "legalInFunctionName": item.state == "grounded",
                "matchingEntries": item.entries.len(),
                "evidence": item.entries,
            })
        })
        .collect();

    Ok(json!({
        "command": "refine-name",
        "path": dictionary_root,
        "candidates": report,
        "buildMs": build_start.elapsed().as_secs_f64() * 1000.0,
    }))
}
