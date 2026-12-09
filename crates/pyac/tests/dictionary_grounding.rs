//! `pyac-dictionary grounding` answers the naming gate's question in one command.
//!
//! The defect this covers is not a crash. It is an agent that runs a gloss search,
//! sees a hit for `render`, names a function `render_entry`, and is rejected by
//! the gate — four round trips per campaign, four wrong answers. The command
//! reads the gate's own concept-word set, so its verdict and the gate's verdict
//! cannot disagree.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

fn workspace_dictionary_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("kwon")
}

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_pyac-dictionary"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run dictionary executable");
    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("JSON command result")
}

#[test]
fn grounding_reports_one_verdict_per_candidate_in_the_order_asked() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&["grounding", root, "tell", "append", "quote"]);

    assert_eq!(result["command"], "grounding");
    let verdicts = result["verdicts"].as_array().expect("verdicts is an array");
    let reported: Vec<(&str, bool)> = verdicts
        .iter()
        .map(|verdict| {
            (
                verdict["word"].as_str().expect("word is a string"),
                verdict["grounded"].as_bool().expect("grounded is a bool"),
            )
        })
        .collect();

    assert_eq!(
        reported,
        vec![("tell", true), ("append", false), ("quote", true)]
    );
    assert_eq!(result["groundedCount"], 2);
    assert_eq!(result["ungroundedCount"], 1);
}

/// The premise of the whole command: the word is in the dictionary, and it is
/// still not a legal name component. A gloss search says yes; grounding says no.
#[test]
fn grounding_rejects_a_word_that_only_appears_inside_longer_glosses() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&["grounding", root, "render"]);

    assert_eq!(
        result["verdicts"][0]["grounded"], false,
        "`render` appears only inside compound glosses such as `rendered-fat`, \
         so it is not a complete unique translation"
    );
    assert_eq!(result["verdicts"][0]["verdict"], "un-grounded");
}

#[test]
fn grounding_rejects_a_call_with_no_candidate_words() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let output = Command::new(env!("CARGO_BIN_EXE_pyac-dictionary"))
        .args(["grounding", root])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run dictionary executable");

    assert!(
        !output.status.success(),
        "a grounding call with no words must fail rather than print an empty verdict"
    );
}

/// The refinery answers what the author actually needs: not just "illegal", but
/// "here is the entry that carries the concept you meant".
#[test]
fn refine_name_separates_a_concept_the_dictionary_carries_from_a_legal_word() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&["refine-name", root, "record", "metadata"]);

    assert_eq!(result["command"], "refine-name");
    let candidates = result["candidates"].as_array().expect("candidates is an array");
    assert_eq!(candidates.len(), 2);

    // `record` names a concept but is not a complete unique translation.
    assert_eq!(candidates[0]["word"], "record");
    assert_eq!(candidates[0]["state"], "surface-only");
    assert_eq!(candidates[0]["legalInFunctionName"], false);
    assert!(
        candidates[0]["matchingEntries"].as_u64().unwrap_or(0) > 0,
        "`record` must report the entries that carry it, so the author sees the concept exists"
    );

    // `metadata` is a legal name and carries its evidence.
    assert_eq!(candidates[1]["state"], "grounded");
    assert_eq!(candidates[1]["legalInFunctionName"], true);
    let evidence = candidates[1]["evidence"].as_array().expect("evidence is an array");
    assert!(
        !evidence.is_empty(),
        "a grounded word must come with the entry that grounds it"
    );
}

#[test]
fn refine_name_reports_an_unknown_word_as_absent() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&["refine-name", root, "zzznotaword"]);

    assert_eq!(result["candidates"][0]["state"], "absent");
    assert_eq!(result["candidates"][0]["matchingEntries"], 0);
}

/// The command and the gate must give the same verdict, or an agent is told a
/// name is legal that the gate rejects. A student found exactly this drift:
/// `grounding` reported CamelCase compounds as un-grounded while the gate
/// accepted them.
#[test]
fn grounding_accepts_a_compound_gloss_spelled_as_one_camel_case_word() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&["grounding", root, "englishLanguage", "dictionaryEntry"]);

    for verdict in result["verdicts"].as_array().expect("verdicts is an array") {
        assert_eq!(
            verdict["grounded"], true,
            "`{}` spells a hyphenated gloss as one word, which the naming gate accepts",
            verdict["word"]
        );
        // `dictionaryEntry` must resolve to the dictionary entry, not the
        // accounting one: `accounting-entry` is "a written record of a commercial
        // transaction", and a rename driven by word-matching would have used it.
    }
}

/// An identifier splits on `_` and each part is checked separately. A part may be
/// a plain grounded word or a camelCase compound gloss, so
/// `addenda_dictionaryEntry` is legal — `addenda` plus `dictionary-entry` — while
/// `read_entry` is not, because `entry` alone grounds nothing.
#[test]
fn grounding_splits_an_identifier_on_underscore_and_checks_each_part() {
    let dictionary_root = workspace_dictionary_root();
    let root = dictionary_root.to_str().expect("dictionary path is utf-8");

    let result = run(&[
        "grounding",
        root,
        "addenda_dictionaryEntry",
        "read_dictionaryEntry",
        "read_entry",
    ]);

    let verdicts = result["verdicts"].as_array().expect("verdicts is an array");
    assert_eq!(verdicts[0]["grounded"], true, "addenda + dictionary-entry");
    assert_eq!(verdicts[1]["grounded"], true, "read + dictionary-entry");
    assert_eq!(
        verdicts[2]["grounded"], false,
        "`entry` alone is surface-only, so `read_entry` must not ground"
    );
}
