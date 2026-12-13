//! Translate corrupted foreign translations via mind calls.
//!
//! This migration fixes entries where a non-Latin language (Hindi, Hebrew,
//! Chinese, Russian, Ukrainian, Arabic) carries the English word as its
//! surface instead of a native-script translation. It reads the audit report
//! produced by `audit-foreign-translations`, translates each unique English
//! word to each affected language through an Ollama-hosted model, and writes
//! a mapping file that `apply-translations` consumes.

use super::*;
use pyac::mind_call::{MindConfig, interpret_word};
use std::collections::BTreeMap;
use std::io::BufRead;

/// Language code to full English name for the translation prompt.
fn language_name(code: &str) -> &'static str {
    match code {
        "ar" => "Arabic",
        "zh" => "Chinese (Simplified)",
        "ru" => "Russian",
        "uk" => "Ukrainian",
        "he" => "Hebrew",
        "hi" => "Hindi",
        other => {
            // Fall back to the code itself; the model usually understands it.
            leak_code(other)
        }
    }
}

/// Leak a string slice so the match arms can return a mixed static/owned type.
fn leak_code(code: &str) -> &'static str {
    Box::leak(code.to_owned().into_boxed_str())
}

/// One translation result: english word + language -> translated surface.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranslationEntry {
    pub word: String,
    pub language: String,
    pub translation: String,
}

/// Translate the audit suspects via mind calls and write a mapping file.
///
/// **translate corpus**: read `audit-foreign-translations` JSON from stdin or
/// a file, translate each unique (word, language) pair through Ollama, and
/// write the results as a JSON mapping file for `apply-translations`.
pub(super) fn interpret_corpus(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    // usage: translate-corpus <audit-report.json> <output-mapping.json> [model]
    if args.len() < 3 {
        return Err(
            "usage: pyac-dictionary translate-corpus <audit-report.json> <output.json> [model]"
                .into(),
        );
    }
    let report_path = Path::new(&args[1]);
    let output_path = Path::new(&args[2]);
    let model = args.get(3).cloned().unwrap_or_else(|| "translategemma:12b".to_owned());

    // 1. Read the audit report.
    let report_text = fs::read_to_string(report_path)?;
    let report: Value = serde_json::from_str(&report_text)?;
    let suspects = report["suspects"].as_array().ok_or("audit report has no suspects array")?;

    // 2. Collect unique (word, language) pairs.
    let mut pairs: BTreeMap<(String, String), ()> = BTreeMap::new();
    for suspect in suspects {
        let word = suspect["englishMatch"].as_str().ok_or("suspect missing englishMatch")?;
        let language = suspect["language"].as_str().ok_or("suspect missing language")?;
        pairs.insert((word.to_owned(), language.to_owned()), ());
    }

    eprintln!("translating {} unique (word, language) pairs with model {model}", pairs.len());

    // 3. Translate each pair via mind call.
    let config = MindConfig {
        host: std::env::var("STRATA_HOST")
            .unwrap_or_else(|_| "http://127.0.0.1:8081".to_owned()),
        model,
        api_key: std::env::var("STRATA_API_KEY")
            .unwrap_or_else(|_| "pyash-local".to_owned()),
    };

    let mut results: Vec<TranslationEntry> = Vec::with_capacity(pairs.len());
    let mut failed = 0usize;
    for ((word, language), ()) in &pairs {
        match interpret_word(&config, word, language_name(language)) {
            Ok(translation) => {
                results.push(TranslationEntry {
                    word: word.clone(),
                    language: language.clone(),
                    translation,
                });
            }
            Err(error) => {
                eprintln!("  failed {word} [{language}]: {error}");
                failed += 1;
            }
        }
        if results.len() % 50 == 0 && !results.is_empty() {
            eprintln!("  progress: {}/{}", results.len(), pairs.len());
        }
    }

    // 4. Write the mapping file.
    let output = json!({
        "command": "translate-corpus",
        "report": args[1],
        "totalPairs": pairs.len(),
        "translated": results.len(),
        "failed": failed,
        "translations": results,
    });
    let output_text = serde_json::to_string_pretty(&output)?;
    atomic_computerDataRecord(output_path, output_text.as_bytes())?;

    Ok(json!({
        "command": "translate-corpus",
        "report": args[1],
        "output": args[2],
        "totalPairs": pairs.len(),
        "translated": results.len(),
        "failed": failed,
    }))
}