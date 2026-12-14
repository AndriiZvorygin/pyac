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
/// The set itself lives in the library, `pyac::dictionary`, so the
/// `pyac-dictionary grounding` command an agent reads and this gate read the same
/// data by the same rules. Two similar-looking implementations would drift, and
/// the drift would be invisible: the agent would be told a name is legal and the
/// gate would reject it.
fn dictionary_concept_words() -> BTreeSet<String> {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = crate_root
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root");
    let dictionary_root = workspace_root.join("kwon");

    pyac::dictionary::concept_words_from_authored_informationSource(&dictionary_root)
        .expect("build the concept-word set from the authored dictionary")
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
        if chars[i] == 'f' && chars.get(i + 1) == Some(&'n') && chars.get(i + 2) == Some(&' ') {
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
        "as", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do",
        "does", "did", "will", "would", "could", "should", "may", "might", "can", "must", "shall",
        // Standard Rust/programming conventions
        "new", "from", "into", "fmt", "main", "test", "len", "size", "count", "get", "set", "add",
        "remove", "push", "pop", "clear", "contains", "is", "has", "can", "should", "value",
        "values", "item", "items", "element", "elements", "index", "indices", "key", "keys",
        "data", "info", "result", "results", "error", "errors", "ok",
    ];

    STOP_WORDS.contains(&word)
}

/// Rust's own vocabulary, exempt from the gate by human decision (2026-12-12):
/// primitive type names and fundamental keywords belong to the language, not to
/// the project, so they do not need to appear in the dictionary. The C-style
/// numeric names the vocabulary docs grouped with the Rust primitives are
/// included for the same reason. `pyac` itself is NOT exempt — it is a
/// project name pending a separate human dictionary decision.
fn is_rust_vocabulary(word: &str) -> bool {
    const RUST_PRIMITIVE_TYPES: &[&str] = &[
        "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8",
        "u16", "u32", "u64", "u128", "usize",
        // C-style numeric names grouped with the Rust primitives in the
        // vocabulary docs (not strictly Rust; included per the same decision).
        "float", "float32", "float64", "int8", "int16", "int32", "int64", "uint8", "uint16",
        "uint32", "uint64",
    ];
    const RUST_KEYWORDS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
        "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while",
    ];
    RUST_PRIMITIVE_TYPES.contains(&word) || RUST_KEYWORDS.contains(&word)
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
/// The content words of `name` that are not grounded in the vocabulary.
///
/// Split on `_`, skip short words and stop words, and check each part as a plain
/// lowercase word or a CamelCase spelling of a hyphenated compound gloss.
fn ungrounded_content_words(name: &str, vocabulary: &BTreeSet<String>) -> Vec<String> {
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

        // Skip Rust's own vocabulary (human decision 2026-12-12): primitive
        // type names and fundamental keywords are the language's, not the
        // project's, so they never need grounding.
        if is_rust_vocabulary(&lower) {
            continue;
        }

        // A compound gloss is spelled CamelCase in an identifier, because
        // underscore separates words and the hyphen joins them into one concept:
        // `signify-meaning` is `signifyMeaning`, one word, not `signify_meaning`.
        // So the kebab form is what gets looked up, and a plain lowercase word
        // has no capitals to convert and is unaffected.
        if !vocabulary.contains(&lower)
            && !pyac::dictionary::spells_compound_gloss(&lower, vocabulary)
        {
            ungrounded.push(word.to_string());
        }
    }

    ungrounded
}

fn check_function_name(name: &str, vocabulary: &BTreeSet<String>) -> Result<(), String> {
    // Skip test functions and standard Rust conventions.
    if name.starts_with("test_") || name == "main" {
        return Ok(());
    }

    let ungrounded = ungrounded_content_words(name, vocabulary);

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
/// set. The count is per word: every ungrounded content word is one violation,
/// so a rename that grounds one token lowers the count even when the name
/// still carries other ungrounded words.
#[test]
#[ignore]
fn function_names_are_grounded_in_the_dictionary() {
    let vocabulary = dictionary_concept_words();
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src_root = crate_root.join("src");

    let mut violations = Vec::new();
    let mut checked = 0;
    let mut carrying_names = 0;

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
            // The same skips `check_function_name` applies: test functions and
            // `main` are outside the gate.
            if name.starts_with("test_") || name == "main" {
                continue;
            }
            let ungrounded = ungrounded_content_words(&name, &vocabulary);
            if ungrounded.is_empty() {
                continue;
            }
            carrying_names += 1;
            // The gate is per word: each ungrounded content word is one
            // violation, so renaming a single token moves the count even when
            // the name still carries other ungrounded words.
            for word in &ungrounded {
                violations.push(format!(
                    "{}: `{}` — ungrounded word: {}",
                    path.display(),
                    name,
                    word
                ));
            }
        }
    }

    // Report what was checked and what failed. The violation count is per word,
    // so a single-token rename reduces it; the carrying-name count is reported
    // alongside so the structural floor (names that need several renames at
    // once) stays visible.
    eprintln!(
        "naming gate: checked {} function names, found {} violations across {} carrying names",
        checked,
        violations.len(),
        carrying_names
    );

    if !violations.is_empty() {
        panic!(
            "function names with words not grounded in the dictionary:\n{}",
            violations.join("\n")
        );
    }
}

#[cfg(test)]
mod compound_naming {
    use super::*;

    fn vocabulary() -> std::collections::BTreeSet<String> {
        [
            "signify-meaning".to_string(),
            "key-signature".to_string(),
            "word".to_string(),
        ]
        .into_iter()
        .collect()
    }

    /// Underscore separates words and a hyphen joins them into one concept, so a
    /// compound gloss is spelled CamelCase in an identifier: `signify-meaning` is
    /// `signifyMeaning`, one word, not `signify_meaning`, which is two.
    #[test]
    fn a_camel_case_compound_is_one_word_and_grounds_against_its_hyphenated_gloss() {
        assert!(
            check_function_name("signifyMeaning", &vocabulary()).is_ok(),
            "`signifyMeaning` is the compound gloss `signify-meaning` spelled as one word"
        );
        assert!(
            check_function_name("keySignature", &vocabulary()).is_ok(),
            "a two-part compound resolves to its gloss"
        );
    }

    /// The old spelling must keep failing, or the rule is not a rule.
    #[test]
    fn splitting_a_compound_on_underscore_still_fails() {
        assert!(
            check_function_name("signify_meaning", &vocabulary()).is_err(),
            "underscore separates words, so this asks for two binds: `signify` and \
             `meaning`, and `meaning` alone is not a concept"
        );
    }

    #[test]
    fn a_plain_grounded_word_still_passes() {
        assert!(check_function_name("word", &vocabulary()).is_ok());
    }

    #[test]
    fn a_camel_case_word_that_is_not_a_gloss_still_fails() {
        assert!(
            check_function_name("renderEntry", &vocabulary()).is_err(),
            "CamelCase must not become a way to smuggle ungrounded words in"
        );
    }
}

#[cfg(test)]
mod composite_naming {
    use super::*;

    fn vocabulary() -> std::collections::BTreeSet<String> {
        [
            "dictionary-entry".to_string(),
            "addenda".to_string(),
            "read".to_string(),
        ]
        .into_iter()
        .collect()
    }

    /// `_` separates words; a hyphenated gloss inside one of those words is
    /// spelled camelCase. `addenda_dictionaryEntry` asks for two binds: the plain
    /// grounded `addenda`, and the compound `dictionary-entry`.
    #[test]
    fn a_plain_word_joined_to_a_camel_case_compound_grounds() {
        assert!(
            check_function_name("addenda_dictionaryEntry", &vocabulary()).is_ok(),
            "the parts are `addenda` (grounded) and `dictionaryEntry` (the compound \
             `dictionary-entry` spelled as one word)"
        );
    }
}
