//! Tell of entries carrying no reference, quote, or internal form link.
//!
//! `count-entries-lacking-source-link <volume.pyac>` reports how many entries
//! lack all three coverage mechanisms: external citations (source links), extracted
//! definitions (source glosses), and internal word-form relationships (word forms or
//! grammatical forms). This is the audit that `software-documentation/notes/atom-citation-audit-2026-12-04.md`
//! describes, updated for the current `kwon/` layout.

use super::*;
use pyac::dictionary::{DictionaryVolumeEntry, read_dictionary};
use std::fs;

pub(super) fn tell_of_absent_reference(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(instructionalMessage().into());
    }

    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let file = fs::File::open(path)?;
    let volume = read_dictionary(&file)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;

    let scan_start = Instant::now();
    let total_entries = volume.entries.len();

    // Count entries with each coverage mechanism
    let mut at_least_one_source_link = 0;
    let mut at_least_one_source_gloss = 0;
    let mut at_least_one_word_form = 0;
    let mut at_least_one_grammatical_form = 0;

    // Count entries lacking all coverage
    let mut lacking_all_coverage: Vec<&DictionaryVolumeEntry> = Vec::new();

    for entry in &volume.entries {
        let has_source_link = !entry.source_links.is_empty();
        let has_source_gloss = !entry.source_glosses.is_empty();
        let has_word_form = !entry.word_form.is_empty();
        let has_grammatical_form = !entry.grammatical_form.is_empty();

        if has_source_link {
            at_least_one_source_link += 1;
        }
        if has_source_gloss {
            at_least_one_source_gloss += 1;
        }
        if has_word_form {
            at_least_one_word_form += 1;
        }
        if has_grammatical_form {
            at_least_one_grammatical_form += 1;
        }

        // An entry is uncovered if it has none of these
        if !has_source_link && !has_source_gloss && !has_word_form && !has_grammatical_form {
            lacking_all_coverage.push(entry);
        }
    }

    let scan_ns = scan_start.elapsed().as_nanos();

    // Build a list of the first 50 uncovered entries with their English surfaces
    let uncovered_list: Vec<Value> = lacking_all_coverage
        .iter()
        .take(50)
        .map(|entry| {
            let english_surfaces: Vec<String> = entry
                .translation
                .iter()
                .filter(|f| f.language == "en")
                .map(|f| f.surface.clone())
                .collect();

            json!({
                "key": entry.identifier,
                "englishSurfaces": english_surfaces,
                "hasDefinition": entry.definition.is_some(),
            })
        })
        .collect();

    Ok(json!({
        "command": "count-entries-lacking-source-link",
        "path": path,
        "totalEntries": total_entries,
        "atLeastOneSourceLink": at_least_one_source_link,
        "atLeastOneSourceGloss": at_least_one_source_gloss,
        "atLeastOneWordForm": at_least_one_word_form,
        "atLeastOneGrammaticalForm": at_least_one_grammatical_form,
        "lackingAllCoverage": lacking_all_coverage.len(),
        "uncoveredSample": uncovered_list,
        "volumeBytes": size,
        "openMs": open_ms,
        "scanNs": scan_ns,
    }))
}
