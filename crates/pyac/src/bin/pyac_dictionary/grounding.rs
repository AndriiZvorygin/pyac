//! Grounding: is this word a complete unique translation of some entry?
//!
//! `pyac-dictionary grounding <dictionary-directory> <word> [word...]` answers the
//! one question an agent needs before naming a function, and answers it from the
//! same set the naming gate builds (`pyac::dictionary::concept_words_from_authored_informationSource`).
//!
//! It exists because the obvious workflow is wrong. A gloss search —
//! `search-dictionaryEntry` or `definition-search` — returns a hit for any word that
//! appears anywhere in a translation, including inside a longer compound. An
//! agent that asks "does the dictionary know `render`?" is told yes, eleven times,
//! and every one of those hits is a compound about fat. The gate rejects the name.
//! Four candidates checked this way produced four wrong answers, each one costing
//! a round trip. One command that reads the gate's own set makes the answer cheap
//! and correct.

use super::*;
use pyac::dictionary::{concept_words_from_authored_informationSource, tell_concept_word_verdicts};

pub(super) fn tell_grounding_verdicts(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    // args[0] is the subcommand name.
    if args.len() < 3 {
        return Err(
            "usage: pyac-dictionary grounding <dictionary-directory> <word> [word...]".into(),
        );
    }

    let dictionary_root = Path::new(&args[1]);
    let candidates: Vec<String> = args[2..].to_vec();

    let build_start = Instant::now();
    let concept_words = concept_words_from_authored_informationSource(dictionary_root)?;
    let build_ms = build_start.elapsed().as_secs_f64() * 1000.0;

    let verdicts = tell_concept_word_verdicts(&concept_words, &candidates);
    let grounded_count = verdicts.iter().filter(|verdict| verdict.grounded).count();

    let report: Vec<Value> = verdicts
        .iter()
        .map(|verdict| {
            json!({
                "word": verdict.candidate,
                "grounded": verdict.grounded,
                "verdict": if verdict.grounded { "grounded" } else { "un-grounded" },
            })
        })
        .collect();

    Ok(json!({
        "command": "grounding",
        "path": dictionary_root,
        "conceptWordCount": concept_words.len(),
        "verdicts": report,
        "groundedCount": grounded_count,
        "ungroundedCount": verdicts.len() - grounded_count,
        "buildMs": build_ms,
    }))
}
