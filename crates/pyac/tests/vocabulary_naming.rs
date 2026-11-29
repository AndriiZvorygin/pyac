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
    let source = read("src/dictionary/words.rs");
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
        "src/dictionary/words.rs",
        "src/dictionary/wire.rs",
        "src/dictionary/reader.rs",
        "src/dictionary/reader_codec.rs",
        "src/dictionary/reader_index.rs",
        "src/dictionary/volume_records.rs",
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
        "src/dictionary/words.rs",
        "src/iwsp.rs",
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
        "src/dictionary/operation.rs",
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
    let source = read("src/dictionary/operation.rs");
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
    let source = read("src/dictionary/operation.rs");
    // (sense id, pya key, where it should be cited)
    let expected = [
        ("n:06367706-n", "tlas hrut", "OperationArgument"),
        ("n:07217239-n", "tyec dlut", "label"),
        ("n:06737512-n", "drut pfif", "description"),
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

/// Documentation fields are named for their compound, never `name`. `name` is
/// the name noun class (`gi`), and a field called `name` invites a reader to put
/// the noun class into a documentation slot.
#[test]
fn documentation_fields_are_named_for_their_compound() {
    let source = read("src/dictionary/operation.rs");
    assert!(
        !source.contains("pub name: String"),
        "operation.rs has a documentation field called `name`; that is the name noun class, use `tag_label`"
    );
    assert!(
        source.contains("pub tag_label: String"),
        "operation.rs should carry a tag label as `tag_label`; Pyac key `tyec dlut`"
    );
    assert!(
        source.contains("pub descriptive_specification: String"),
        "operation.rs should carry a description as `descriptive_specification`; Pyac key `drut pfif`"
    );
}

/// The noun class is the dispatch discriminator, so its name must say so. A
/// field called `value_type` reads as a coarse scalar type and hides that.
#[test]
fn the_dispatch_discriminator_is_called_noun_class() {
    let source = read("src/dictionary/operation.rs");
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
        ("src/dictionary/decode.rs", "read", "tyac hkuc"),
        ("src/dictionary/render.rs", "decode", "hkom tyac"),
        ("src/dictionary/pyac.rs", "decode", "hkom tyac"),
        ("src/dictionary/pyac.rs", "word form", "tlat hfam"),
        ("src/dictionary/source/document.rs", "parse", "drec tyif"),
        ("src/dictionary/volume.rs", "encode", "kfon"),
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
        ("src/dictionary/source/document.rs", "sort", "nyit"),
        ("src/dictionary/model.rs", "word form", "tlat hfam"),
        ("src/dictionary/model.rs", "link", "rwoc hl6n"),
        ("src/dictionary/model.rs", "concept-sense", "kfen pcat"),
        ("src/dictionary/words.rs", "word form", "tlat hfam"),
        ("src/dictionary/words.rs", "identifier", "hdif tyec"),
        ("src/dictionary/index_pack.rs", "index", "lwat txik"),
        (
            "src/dictionary/index_pack.rs",
            "computer address",
            "kyut hdiis",
        ),
        (
            "src/dictionary/reader_entries.rs",
            "identifier",
            "hdif tyec",
        ),
        ("src/dictionary/reader_lookup.rs", "search", "tsoc fret"),
        ("src/dictionary/reader_lookup.rs", "definition", "pcat nyif"),
        ("src/dictionary/reader_lookup.rs", "link", "rwoc hl6n"),
        ("src/bin/pyac_dictionary/query.rs", "search", "tsoc fret"),
        (
            "src/bin/pyac_dictionary/query.rs",
            "definition",
            "pcat nyif",
        ),
        ("src/bin/pyac_dictionary/query.rs", "link", "rwoc hl6n"),
        (
            "src/dictionary/volume.rs",
            "operation-signature",
            "nyak srim",
        ),
        (
            "src/dictionary/operation.rs",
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

/// Split a cited spelling into atoms the way the parser does.
///
/// A Pyac key is not a whitespace-separated list of atoms: `kfenpcat` and
/// `kfen pcat` are the same two-atom key, because a word's length follows from its
/// glyph shape and the scan is forward-only. Splitting on whitespace instead makes
/// `kfenpcat` one eight-glyph "word", which no single atom can be, and the audit then
/// rejects a citation the compiler accepts.
fn pyac_atoms(spelling: &str) -> Vec<&str> {
    let bytes = spelling.as_bytes();
    let mut atoms = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        while index < bytes.len() && !pyac_vliw_core::text_encode::is_letter(bytes[index]) {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let Some(length) = pyac_vliw_core::text_encode::first_word_length(&bytes[index..]) else {
            // Not a glyph shape any atom has; keep the rest as one atom so the
            // caller's `word_code::encode` reports the real problem rather than
            // silently dropping it.
            atoms.push(&spelling[index..]);
            break;
        };
        if length == 0 {
            // Vowel-initial: the C steps past the vowel and re-derives.
            index += 1;
            continue;
        }
        let end = index + length;
        atoms.push(&spelling[index..end]);
        index = end;
    }
    atoms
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
/// but point outside the authored dictionary or at an entry with no exact sense
/// link. It validates citations; the explicit inventory above still covers the
/// concepts that code is expected to name.
#[test]
fn cited_concept_senses_resolve_to_exact_source_links() {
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
        .map(|entry| entry.key.clone())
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
            let key = pyac_atoms(spelling)
                .into_iter()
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
                !key.is_empty(),
                "{} cites an empty Pyac key",
                path.display()
            );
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
        if cited.contains(&entry.key) {
            if !entry
                .source_links
                .iter()
                .any(|link| link.dataset == "wordnet" && link.relation == "exact-sense")
            {
                unlinked.push(key_spelling(&entry.key));
            }
        }
    }
    assert!(
        unlinked.is_empty(),
        "cited keys have no exact WordNet concept-sense link: {unlinked:?}"
    );
}
