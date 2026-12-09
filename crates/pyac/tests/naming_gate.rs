//! The naming gate: function names must be grounded in the dictionary.
//!
//! Every content word in a Rust function name must be a word the dictionary
//! carries, so a name points at a real concept instead of a word chosen by eye.
//! The defect these cover is not a runtime bug: it is a name that looks right in
//! English but names a different concept than the one the code implements.
//! `render_entry` read fine and was wrong — the dictionary's 11 senses of
//! "render" are about fat, not about decoding. The word belongs in a doc comment
//! with its Pyac compound; the identifier must be English that matches what the
//! code does.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Build the set of English concept words from unique translations only.
///
/// Unique translations are the dictionary's canonical English glosses for each
/// entry — they carry the specific sense, not the general one. A function name's
/// content words must appear here as **complete unique translations**, not as
/// components of compounds.
///
/// Using unique translations (not all translations) catches cases like `render`:
/// the word exists in the dictionary with 11 senses about fat, but its *unique*
/// translations are compounds like "rendered-fat" or "interpretation-of-thought" —
/// never the standalone word "render". By not splitting on hyphens, the gate
/// correctly rejects "render" as a function name component.
fn dictionary_concept_words() -> BTreeSet<String> {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = crate_root
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root");
    let dictionary_root = workspace_root.join("kwon");

    let mut parts = BTreeMap::new();
    for entry in fs::read_dir(&dictionary_root).expect("read dictionary source directory") {
        let path = entry.expect("read dictionary source entry").path();
        if path.extension().is_some_and(|extension| extension == "pya") {
            let name = path
                .file_name()
                .expect("dictionary source has a filename")
                .to_string_lossy()
                .into_owned();
            let contents = fs::read_to_string(&path).expect("read dictionary glyph source");
            parts.insert(name, contents);
        }
    }

    let source = pyac::dictionary::assemble_parts(&parts).expect("assemble authored dictionary");
    let volume = pyac::dictionary::parse_glyph_source(&source).expect("parse authored dictionary");

    let mut words = BTreeSet::new();
    for entry in &volume.entries {
        // Only collect from unique translations, not regular translations.
        // Treat each unique translation as a complete concept, not split into words.
        for form in &entry.unique_translation {
            // Normalize to lowercase but keep the full surface (including hyphens).
            let normalized = form.surface.to_ascii_lowercase();
            words.insert(normalized.clone());
            
            // Also add space-separated versions for multi-word unique translations.
            // This handles cases like "cause to become" as a complete concept.
            if normalized.contains(' ') {
                words.insert(normalized);
            }
        }
    }

    words
}

/// Extract function names from Rust source text.
///
/// This is a source-text scan, not a full parse. It finds `fn <name>` patterns
/// where `fn` appears at a word boundary. The existing vocabulary_naming tests
/// use the same source-text approach.
fn function_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Look for "fn " at a word boundary.
        if chars[i] == 'f'
            && chars.get(i + 1) == Some(&'n')
            && chars.get(i + 2) == Some(&' ')
        {
            let prev_ok = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
            if prev_ok {
                let mut j = i + 3;
                let start = j;
                while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                if j > start {
                    let name: String = chars[start..j].iter().collect();
                    names.push(name);
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }

    names
}

/// Collect all Rust source files in a directory tree.
fn rust_source_files(directory: &Path, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_source_files(&path, files);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
}

/// Words that are grammatical connectives or standard Rust conventions, not
/// vocabulary concepts. These do not need to appear in the dictionary.
fn is_stop_word(word: &str) -> bool {
    const STOP_WORDS: &[&str] = &[
        // Grammatical connectives
        "a", "an", "the", "and", "or", "but", "in", "on", "at", "to", "of", "from", "by", "with",
        "as", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does",
        "did", "will", "would", "could", "should", "may", "might", "can", "must", "shall",
        // Standard Rust/programming conventions
        "new", "from", "into", "fmt", "main", "test", "len", "size", "count", "get", "set",
        "add", "remove", "push", "pop", "clear", "contains", "is", "has", "can", "should",
        "value", "values", "item", "items", "element", "elements", "index", "indices",
        "key", "keys", "data", "info", "result", "results", "error", "errors", "ok",
    ];

    STOP_WORDS.contains(&word)
}

/// Check whether a function name is grounded in the dictionary.
///
/// Returns `Ok(())` if every content word (excluding stop words and very short
/// words) appears as a **complete unique translation** in the dictionary.
/// Otherwise returns an error describing which words are not grounded.
///
/// Function names are checked word-by-word against the vocabulary of complete
/// unique translations. This means:
/// - Single-word function names like `decode` must match a unique translation "decode"
/// - Multi-word function names like `decode_to_english` are split and each word
///   (decode, english) must independently appear as a complete unique translation
/// - Compound unique translations like "rendered-fat" do NOT make "render" valid,
///   because "render" is not itself a complete unique translation
fn check_function_name(name: &str, vocabulary: &BTreeSet<String>) -> Result<(), String> {
    // Skip test functions and standard Rust conventions.
    if name.starts_with("test_") || name == "main" {
        return Ok(());
    }

    let mut ungrounded = Vec::new();

    for word in name.split('_') {
        let lower = word.to_ascii_lowercase();

        // Skip very short words (prepositions, articles).
        if lower.len() < 3 {
            continue;
        }

        // Skip stop words.
        if is_stop_word(&lower) {
            continue;
        }

        // Check if the word appears as a complete unique translation.
        if !vocabulary.contains(&lower) {
            ungrounded.push(word);
        }
    }

    if ungrounded.is_empty() {
        Ok(())
    } else {
        Err(format!("ungrounded words: {}", ungrounded.join(", ")))
    }
}

/// The naming gate: every function name in the pyac crate must be grounded in
/// the dictionary.
///
/// This test scans all Rust source files in `crates/pyac/src` and checks that
/// each function name's content words appear in the dictionary's concept-word
/// set. Function names with ungrounded words fail the test.
#[test]
#[ignore]
fn function_names_are_grounded_in_the_dictionary() {
    let vocabulary = dictionary_concept_words();
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src_root = crate_root.join("src");

    let mut violations = Vec::new();
    let mut checked = 0;

    let mut source_files = Vec::new();
    rust_source_files(&src_root, &mut source_files);

    for path in source_files {
        let source = fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "cannot read {} for the naming gate: {error}",
                path.display()
            )
        });

        for name in function_names(&source) {
            checked += 1;
            if let Err(error) = check_function_name(&name, &vocabulary) {
                violations.push(format!("{}: `{}` — {}", path.display(), name, error));
            }
        }
    }

    // Report what was checked and what failed.
    eprintln!(
        "naming gate: checked {} function names, found {} violations",
        checked,
        violations.len()
    );

    if !violations.is_empty() {
        panic!(
            "function names with words not grounded in the dictionary:\n{}",
            violations.join("\n")
        );
    }
}



