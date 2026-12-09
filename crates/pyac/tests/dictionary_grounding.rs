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
