//! Guards that the Rust identifiers say what the vocabulary says, in English.
//!
//! The defect these cover is not a runtime bug: it is a name that points at a
//! different word than the value it holds. `SU` held `na` (the nominative case),
//! and `MAXIMUM_VERB_FIRST` held the atom for "magnitude". Both read fine and
//! were wrong, and both cost real debugging time to notice.
//!
//! The rule is that an identifier is English, because it is code meant to be read
//! in English, and the Pya spelling belongs in the doc comment. Transliterating
//! the spelling into the identifier (`GJAT_MAGNITUDE`, `HGIP_CABBAGE`) does not
//! help: it hides the meaning behind a word nobody reads.
//!
//! These are source-text checks, not behaviour checks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {} for the naming guard: {error}",
            path.display()
        )
    })
}

/// The case and mood words are named for what they mean, not for the English
/// role word that happens to translate them.
#[test]
fn dictionary_words_are_named_for_their_meaning() {
    let source = read("src/dictionary/spelling.rs");
    let expected = [
        ("0x30be", "WORD_NOUN_CLASS"),
        ("0x24de", "NOMINATIVE"),
        ("0x245e", "ACCUSATIVE"),
        ("0x414f", "ESSIVE"),
        ("0x313e", "SOURCE"),
        ("0x243e", "DESTINATION"),
        ("0x287e", "INSTRUMENTAL"),
        ("0x490f", "COMITATIVE"),
        ("0x615f", "LOCATIVE"),
        ("0x217e", "REALIS"),
    ];
    for (value, name) in expected {
        let line = format!("const {name}: u16 = {value};");
        assert!(
            source.contains(&line),
            "words.rs should define `{line}`; name the case or mood for its meaning"
        );
    }
}

/// The old names must not come back. They were the English role word for a Pya
/// case word, which is what made `SU` look like the word `su`.
#[test]
fn the_english_role_names_are_gone() {
    for file in [
        "src/dictionary/spelling.rs",
        "src/dictionary/data_arrangement_format.rs",
        "src/dictionary/lector.rs",
        "src/dictionary/understandable_hearing.rs",
        "src/dictionary/index_adjustment.rs",
        "src/dictionary/legal_record.rs",
    ] {
        let source = read(file);
        for banned in [
            "const SU:",
            "const OB:",
            "const FROM:",
            "const TO:",
            "const AS:",
            "const BY:",
            "const WITH:",
            "const AT:",
        ] {
            assert!(
                !source.contains(banned),
                "{file} still defines `{banned}`; name the case for its meaning"
            );
        }
    }
}

/// Identifiers are English. A Pya spelling in the identifier hides the meaning
/// behind a word the reader has to look up.
///
/// The one exception is a genuine ambiguity: two English senses of the same word
/// that need different atoms. Then the Pya spelling may appear to say which.
/// No identifier needs that today, so the list below is exhaustive — if one is
/// added deliberately, it belongs here with a comment saying which senses it
/// separates.
#[test]
fn identifiers_are_english_not_pya_spellings() {
    for file in [
        "src/dictionary/spelling.rs",
        "src/evaluate.rs",
        "../pyac-vliw-core/src/semantics_runtime/iwsp_vector_ops.rs",
        "../pyac-vliw-core/src/semantics_runtime/programlet_vector_actions.rs",
        "../pyac-vliw-core/src/semantics_runtime/pluk_tlas.rs",
    ] {
        let source = read(file);
        for banned in [
            "GJAT_",
            "BWIT_",
            "HGUT_",
            "HGIP_",
            "DLEK_",
            "GI_NAME",
            "NA_NOMINATIVE",
            "KA_ACCUSATIVE",
            "SWIH_ESSIVE",
            "SO_SOURCE",
            "MA_DESTINATION",
            "YU_INSTRUMENTAL",
            "MWAH_COMITATIVE",
            "LWOH_LOCATIVE",
            "LI_REALIS",
            "PLUK",
            "TLAS",
        ] {
            assert!(
                !source.contains(banned),
                "{file} names something with the Pya spelling `{banned}`; use the English term and note the spelling in a comment"
            );
        }
    }
}

/// The dispatch discriminator is the noun class, and the case field is
/// `grammatical_case`. Both files must say so, because the note on this module
/// existed precisely because the two encodings were indistinguishable by name.
#[test]
fn both_encodings_state_the_same_dispatch_identity() {
    for file in [
        "src/dictionary/operation_signature.rs",
        "../pyac-vliw-core/src/semantics_runtime/canonical_signature.rs",
    ] {
        let source = read(file);
        assert!(
            source.contains(
                "dispatch identity = verb + mood + sorted[(grammatical_case, noun_class)]"
            ),
            "{file} should state the dispatch identity verbatim, so the two encodings cannot drift apart"
        );
    }
}

/// Inputs and outputs are different axes, and a reader must not have to infer
/// that from the mood. The dictionary side says it in words.
#[test]
fn the_argument_result_split_is_stated() {
    let source = read("src/dictionary/operation_signature.rs");
    assert!(
        source.contains("case-keyed") && source.contains("keyed by noun class only"),
        "operation.rs should say arguments are case-keyed inputs and results are noun-class-keyed outputs"
    );
    assert!(
        source.contains("not the mood"),
        "operation.rs should say input versus output is the case axis, not the mood"
    );
}

/// The four grounded .rs concepts must cite a real sense and a real volume key,
/// and that key must be the one that resolves to it. A doc comment naming a
/// sense the volume does not carry is worse than no comment: it reads as
/// authoritative and is wrong.
#[test]
fn documented_senses_are_the_ones_in_the_reference_volume() {
    let source = read("src/dictionary/operation_signature.rs");
    // (sense id, pya key, where it should be cited)
    let expected = [
        ("n:06367706-n", "tlas hrut", "parameter"),
        ("n:06321935-n", "gvak", "grammatical_case"),
    ];
    for (sense, key, what) in expected {
        assert!(
            source.contains(sense),
            "operation.rs should cite WordNet sense {sense} for `{what}`"
        );
        assert!(
            source.contains(key),
            "operation.rs should cite the reference key `{key}` for `{what}`, so the sense is reachable with `pyash dict`"
        );
    }
}

/// Argument identity comes from the signature's noun class and case; it has no
/// duplicated label or description fields.
#[test]
fn operation_parameters_store_dispatch_data_only() {
    let source = read("src/dictionary/operation_signature.rs");
    assert!(
        !source.contains("tag_label") && !source.contains("descriptive_specification"),
        "operation parameters should not repeat data already present in the signature"
    );
}

/// The noun class is the dispatch discriminator, so its name must say so. A
/// field called `value_type` reads as a coarse scalar type and hides that.
#[test]
fn the_dispatch_discriminator_is_called_noun_class() {
    let source = read("src/dictionary/operation_signature.rs");
    assert!(
        !source.contains("pub value_type:"),
        "operation.rs says `value_type`; the field is a noun class and the dispatch discriminator"
    );
    assert!(
        source.contains("pub noun_class:"),
        "operation.rs should name the discriminator `noun_class`"
    );
}

/// Every English word that names a vocabulary concept carries its Pyac compound
/// at first use in the file that introduces it.
///
/// The table is the set of names that have been resolved against the published
/// volume. A name missing from here is not yet a name; a key that stops appearing
/// beside its word means the citation was lost and the word is drifting back to
/// being chosen by eye.
///
/// Paths are relative to the crate root, as `read` expects.
#[test]
fn vocabulary_words_cite_their_compound() {
    // (file, english word, Pyac compound)
    let expected = [
        ("src/dictionary/decode.rs", "read", "tyac"),
        ("src/dictionary/interpretation_of_thought.rs", "decode", "hkom tyac"),
        ("src/dictionary/interpret.rs", "decode", "hkom tyac"),
        ("src/dictionary/interpret.rs", "word form", "tlat hfam"),
        ("src/dictionary/inspirational_source/ownership_document.rs", "parse", "drec tyif"),
        ("src/dictionary/rule_book.rs", "encode", "kfon"),
        ("src/bin/pyac_dictionary/source.rs", "compile", "kcot hk6n"),
        (
            "src/bin/pyac_dictionary/source.rs",
            "apportion",
            "syap plon",
        ),
        (
            "src/bin/pyac_dictionary/checks.rs",
            "validation",
            "syan hpot",
        ),
        (
            "src/bin/pyac_dictionary/checks.rs",
            "criterion",
            "hwaf rwun",
        ),
        ("src/bin/pyac_dictionary/query.rs", "examine", "hzi7n"),
        ("src/bin/pyac_dictionary/query.rs", "export", "hfat sroc"),
        ("src/bin/pyac_dictionary/query.rs", "entry", "nyit lwat"),
        ("src/dictionary/inspirational_source/ownership_document.rs", "sort", "nyit"),
        ("src/dictionary/visual_representation.rs", "word form", "tlat hfam"),
        ("src/dictionary/visual_representation.rs", "link", "rwoc hl6n"),
        ("src/dictionary/visual_representation.rs", "concept-sense", "kfen pcat"),
        ("src/dictionary/spelling.rs", "word form", "tlat hfam"),
        ("src/dictionary/spelling.rs", "identifier", "hdif tyec"),
        ("src/dictionary/lookup_index.rs", "index", "lwat txik"),
        (
            "src/dictionary/lookup_index.rs",
            "computer address",
            "kyut hdiis",
        ),
        (
            "src/dictionary/accounting_entry.rs",
            "identifier",
            "hdif tyec",
        ),
        ("src/dictionary/investigation_seeking_answers.rs", "search", "tsoc fret"),
        ("src/dictionary/investigation_seeking_answers.rs", "definition", "pcat nyif"),
        ("src/dictionary/investigation_seeking_answers.rs", "link", "rwoc hl6n"),
        ("src/bin/pyac_dictionary/query.rs", "search", "tsoc fret"),
        (
            "src/bin/pyac_dictionary/query.rs",
            "definition",
            "pcat nyif",
        ),
        ("src/bin/pyac_dictionary/query.rs", "link", "rwoc hl6n"),
        (
            "src/dictionary/rule_book.rs",
            "operation-signature",
            "nyak srim",
        ),
        (
            "src/dictionary/operation_signature.rs",
            "operation-result",
            "tlic ksik",
        ),
    ];
    for (file, word, key) in expected {
        let source = read(file);
        assert!(
            source.contains(key),
            "{file} uses `{word}` but does not cite its Pyac compound `{key}`; \
             put the compound in the comment at first use (see AGENTS.md)"
        );
    }
}

fn collect_text_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap_or_else(|error| {
        panic!(
            "cannot enumerate {} for the vocabulary-link audit: {error}",
            directory.display()
        )
    }) {
        let path = entry
            .expect("read vocabulary-link audit directory entry")
            .path();
        if path.is_dir() {
            if !matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some(".git" | "target")
            ) {
                collect_text_files(&path, files);
            }
        } else if matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("md" | "rs")
        ) {
            files.push(path);
        }
    }
}

fn cited_pyac_keys(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("Pyac key `")
        .filter_map(|(start, marker)| {
            let key_start = start + marker.len();
            let tail = &text[key_start..];
            let end = tail.find('`')?;
            Some(&tail[..end])
        })
}

/// Split a cited spelling into atoms, by lowering it to canonical Pyac first.
///
/// A cited key is written the way the language writes it, which is not always
/// whitespace-separated: `kfenpcat` and `kfen pcat` are the same two-atom key, because
/// a word's length follows from its glyph shape. An IPA reading is a *spelling* of the
/// same key and lowers to the same atoms. The audit uses the dictionary's own lowering
/// so it cannot disagree with what a lookup does.
fn pyac_atoms(spelling: &str) -> Vec<String> {
    pyac::dictionary::canonical_pyac_spelling(spelling)
        .map(|canonical| canonical.split(' ').map(str::to_owned).collect())
        .unwrap_or_default()
}

fn key_spelling(key: &[u16]) -> String {
    key.iter()
        .map(|word| {
            let mut buffer = [0u8; 8];
            let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut buffer)
                .expect("cited key word decodes");
            String::from_utf8_lossy(&buffer[..length]).into_owned()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A spelling citation is a reference to a real, source-backed concept-sense.
/// This catches comments or documentation that carry an attractive-looking key
/// but point outside the authored dictionary or at an entry with no external
/// source link and linked English gloss. WordNet, Wiktionary, SUMO, COW, and
/// other recorded sources are valid evidence; authored project glosses alone
/// are not external evidence.
#[test]
fn cited_concept_senses_resolve_to_external_source_links_and_glosses() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = crate_root.join("../..");
    let dictionary_root = workspace_root.join("dictionary");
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
    let known = volume
        .entries
        .iter()
        .map(|entry| entry.identifier.clone())
        .collect::<BTreeSet<_>>();

    let mut text_files = Vec::new();
    collect_text_files(&workspace_root, &mut text_files);
    let mut cited = BTreeSet::new();
    for path in text_files {
        let contents = fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "cannot read {} for the vocabulary-link audit: {error}",
                path.display()
            )
        });
        let citation_text;
        let contents = if path.extension().is_some_and(|extension| extension == "rs") {
            citation_text = contents
                .lines()
                .filter(|line| line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            citation_text.as_str()
        } else {
            contents.as_str()
        };
        for spelling in cited_pyac_keys(contents) {
            let atoms = pyac_atoms(spelling);
            assert!(
                !atoms.is_empty(),
                "{} cites `{spelling}`, which lowers to no Pyac atom at all",
                path.display()
            );
            let key = atoms
                .iter()
                .map(|word| {
                    pyac_vliw_core::word_code::encode(word).unwrap_or_else(|error| {
                        panic!(
                            "{} cites unencodable Pyac key `{spelling}`: {error:?}",
                            path.display()
                        )
                    })
                })
                .collect::<Vec<_>>();
            assert!(
                known.contains(&key),
                "{} cites `{spelling}`, which is not a dictionary key",
                path.display()
            );
            cited.insert(key);
        }
    }
    assert!(
        !cited.is_empty(),
        "the vocabulary-link audit found no explicit Pyac key citations"
    );
    let mut unlinked = Vec::new();
    for entry in &volume.entries {
        if cited.contains(&entry.identifier) {
            let external_links = entry
                .source_links
                .iter()
                .filter(|link| link.dataset != "pyash-curated")
                .collect::<Vec<_>>();
            let has_linked_english_gloss = entry.source_glosses.iter().any(|gloss| {
                gloss.language == "en"
                    && !gloss.text.trim().is_empty()
                    && external_links.iter().any(|link| {
                        link.dataset == gloss.dataset
                            && link.release == gloss.release
                            && link.identifier == gloss.identifier
                    })
            });
            if external_links.is_empty() || !has_linked_english_gloss {
                unlinked.push(key_spelling(&entry.identifier));
            }
        }
    }
    assert!(
        unlinked.is_empty(),
        "cited keys have no external source link with an English source gloss: {unlinked:?}"
    );
}

/// A function name is the Pyash English rendering of its operation signature.
/// The signature carries verb + mood + argument cases/noun classes; the name
/// must say all of it, not just the verb. This test verifies that the naming
/// function produces readable English from a signature.
#[test]
fn function_names_are_pyash_english_signature_renderings() {
    use pyac::dictionary::{OperationSignature, OperationParameter, ArgumentSlot, signature_to_pyash_english};
    use pyac_vliw_core::word_code::encode;
    use std::collections::HashMap;
    
    // Build a lookup table with known translations.
    let mut lookup = HashMap::new();
    lookup.insert("tyac".to_string(), "convert".to_string());
    lookup.insert("tu".to_string(), "deontic".to_string());
    lookup.insert("ka".to_string(), "accusative".to_string());
    lookup.insert("la".to_string(), "dependent_clause_marker".to_string());
    
    let signature = OperationSignature {
        verb: vec![encode("tyac").unwrap()],
        mood: vec![encode("tu").unwrap()],
        arguments: vec![
            OperationParameter {
                case_type: ArgumentSlot {
                    grammatical_case: vec![encode("ka").unwrap()],
                    noun_class: vec![encode("la").unwrap()],
                },
            },
        ],
        results: Vec::new(),
        rust_handler: None,
    };
    
    let name = signature_to_pyash_english(&signature, &lookup);
    
    // The name should include all parts: argument type + case, verb, mood.
    assert!(name.contains("convert"), "name should contain verb translation");
    assert!(name.contains("deontic"), "name should contain mood translation");
    assert!(name.contains("accusative"), "name should contain case translation");
}

/// The validation function checks that a function name contains all the expected
/// components from its operation signature. This test verifies both success and failure cases.
#[test]
fn validate_function_name_against_signature_works() {
    use pyac::dictionary::{OperationSignature, OperationParameter, ArgumentSlot, validate_function_name_against_signature};
    use pyac_vliw_core::word_code::encode;
    use std::collections::HashMap;
    
    let mut lookup = HashMap::new();
    lookup.insert("tyac".to_string(), "convert".to_string());
    lookup.insert("tu".to_string(), "deontic".to_string());
    lookup.insert("ka".to_string(), "accusative".to_string());
    lookup.insert("la".to_string(), "dependent_clause_marker".to_string());
    
    let signature = OperationSignature {
        verb: vec![encode("tyac").unwrap()],
        mood: vec![encode("tu").unwrap()],
        arguments: vec![
            OperationParameter {
                case_type: ArgumentSlot {
                    grammatical_case: vec![encode("ka").unwrap()],
                    noun_class: vec![encode("la").unwrap()],
                },
            },
        ],
        results: Vec::new(),
        rust_handler: None,
    };
    
    // A name that contains all components should pass.
    let good_name = "accusative dependent_clause_marker convert deontic";
    assert!(validate_function_name_against_signature(good_name, &signature, &lookup).is_ok());
    
    // A name missing the verb should fail.
    let bad_name = "accusative dependent_clause_marker deontic";
    let result = validate_function_name_against_signature(bad_name, &signature, &lookup);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("convert"));
}

/// The enforcement tool validates rust_handler function names against their signatures.
/// This test runs the enforcement on the real dictionary volume and verifies it finds
/// violations (since existing functions use bare verb names, not full signature renderings).
#[test]
fn enforce_naming_finds_violations_in_real_volume() {
    use std::fs::File;
    use pyac::dictionary::read_volume;
    
    // Skip if volume is not present.
    let volume_path = "dictionary/reference.pyac";
    if !std::path::Path::new(volume_path).exists() {
        eprintln!("skipping: {} not found", volume_path);
        return;
    }
    
    let file = File::open(volume_path).expect("failed to open volume");
    let volume = read_volume(file).expect("failed to read volume");
    
    // Build lookup table.
    let mut lookup = std::collections::HashMap::new();
    for entry in &volume.entries {
        let pyac_spelling: String = entry.identifier.iter()
            .map(|&w| {
                let mut buf = [0u8; 8];
                match pyac_vliw_core::word_code::decode_tone_approximation(w, &mut buf) {
                    Ok(len) => String::from_utf8_lossy(&buf[..len]).into_owned(),
                    Err(_) => format!("0x{w:04x}"),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        
        let english = if let Some(unique) = entry.unique_translation.first() {
            &unique.surface
        } else if let Some(trans) = entry.translation.first() {
            &trans.surface
        } else {
            continue;
        };
        
        lookup.insert(pyac_spelling, english.clone());
    }
    
    // Count signatures with rust_handlers and check they have violations.
    let mut checked = 0;
    let mut violations = 0;
    
    for entry in &volume.entries {
        for signature in &entry.operation_signatures {
            if let Some(ref handler) = signature.rust_handler {
                checked += 1;
                
                // Extract function name from handler path.
                let function_name = handler.split("::").nth(1).unwrap_or(handler);
                
                // Validate - this should fail for bare verb names.
                if pyac::dictionary::validate_function_name_against_signature(
                    function_name,
                    signature,
                    &lookup,
                ).is_err() {
                    violations += 1;
                }
            }
        }
    }
    
    // We expect to find some signatures with rust_handlers.
    assert!(checked > 0, "expected at least one signature with rust_handler");
    
    // All current functions use bare names, so we expect violations.
    // (This will need updating when functions are renamed to full signature renderings.)
    assert!(violations > 0, "expected violations for bare verb function names");
    
    eprintln!("enforce_naming: checked {} signatures, found {} violations", checked, violations);
}
