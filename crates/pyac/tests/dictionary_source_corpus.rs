//! Example corpus for the source round-trip, one case per record kind.
//!
//! The dictionary gates prove the *published* volume
//! round-trips, but that volume carries no definitions and exercises a narrow
//! slice of each record kind. A small hand-built volume per case fails with a name
//! that says which kind broke, instead of one 96 MB byte-difference.
//!
//! Each case renders to glyph Pyac source and must re-encode to identical bytes.

use pyac::dictionary::{
    ArgumentSlot, DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, LexicalForm,
    OperationParameter, OperationResult, OperationSignature, SourceGloss, SourceLink,
    decode_linguisticCommunicationProcess_informationSource, encode_dictionary, encode_text_sentence, glyph_informationSource_parser,
};

const KEY: [u16; 2] = [0xa96a, 0x6c22]; // tlat kwon
const OTHER: [u16; 1] = [0x680b]; // lyin

fn empty_entry() -> DictionaryVolumeEntry {
    DictionaryVolumeEntry {
        identifier: KEY.to_vec(),
        translation: vec![],
        unique_translation: vec![],
        word_form: vec![],
        source_links: vec![],
        source_glosses: vec![],
        grammatical_form: vec![],
        task_keys: vec![],
        reference: vec![],
        operation_signatures: vec![],
        definition: None,
    }
}

/// A second entry with one form, so a reference can resolve to it.
fn other_entry() -> DictionaryVolumeEntry {
    let mut entry = empty_entry();
    entry.identifier = OTHER.to_vec();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "lyin".into(),
        normalized: "lyin".into(),
    });
    entry
}

fn volume(entry: DictionaryVolumeEntry) -> DictionaryVolume {
    volume_with(entry, vec!["en".into()])
}

fn volume_with(entry: DictionaryVolumeEntry, languages: Vec<String>) -> DictionaryVolume {
    let mut entries = vec![entry];
    // Every case gets the resolvable second entry; a case that does not reference
    // it simply carries it unused, which the encoder accepts.
    entries.push(other_entry());
    DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "corpus dictionary".into(),
            title: "corpus".into(),
            revision: 1,
            languages,
            normalization_policy: "NFC".into(),
        },
        entries,
    }
}

/// Round-trip one volume through glyph Pyac source, comparing bytes.
fn round_trips(name: &str, volume: DictionaryVolume) {
    let bytes = encode_dictionary(&volume).expect("the case encodes");

    let glyph = decode_linguisticCommunicationProcess_informationSource(&volume).expect("renders glyph Pyac");
    let reparsed = glyph_informationSource_parser(&glyph)
        .unwrap_or_else(|error| panic!("{name}: glyph source does not parse: {error}\n{glyph}"));
    let again = encode_dictionary(&reparsed).expect("glyph Pyac re-encodes");
    assert_eq!(again, bytes, "{name}: glyph round-trip differs");
}

#[test]
fn a_bare_entry_round_trips() {
    // An entry must carry at least one sentence, so the minimal case is one form.
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "minimal".into(),
        normalized: "minimal".into(),
    });
    round_trips("bare entry", volume(entry));
}

#[test]
fn a_new_case_word_key_is_quoted_as_data() {
    let mut entry = empty_entry();
    entry.identifier = vec![0x4937]; // nwah is also the discourse-way case word
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "according to".into(),
        normalized: "according to".into(),
    });
    let source = decode_linguisticCommunicationProcess_informationSource(&volume(entry.clone())).expect("render grammar-word key");
    assert!(source.contains("wo nwah na tlat kwon ksuh"));
    round_trips("case-word key", volume(entry));
}

#[test]
fn glyph_source_uses_u_and_i_tone_spellings_and_reparses_them() {
    let mut entry = empty_entry();
    entry.identifier = vec![
        pyac_vliw_core::word_code::encode("tyo2t").expect("encode low tone word"),
        pyac_vliw_core::word_code::encode("tyo7t").expect("encode high tone word"),
    ];
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "tone word".into(),
        normalized: "tone word".into(),
    });

    let source = decode_linguisticCommunicationProcess_informationSource(&volume(entry.clone())).expect("render glyph source");
    assert!(source.contains("tyout tyoit na tlat kwon ksuh"));
    let parsed = glyph_informationSource_parser(&source).expect("parse new glyph tone spelling");
    assert_eq!(parsed.entries[0].identifier, entry.identifier);

    let historical = source.replace("tyout tyoit na", "tyo2t tyo7t na");
    let parsed = glyph_informationSource_parser(&historical).expect("parse historical tone spellings");
    assert_eq!(parsed.entries[0].identifier, entry.identifier);
}

#[test]
fn a_lexical_form_round_trips() {
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "immune".into(),
        normalized: "immune".into(),
    });
    round_trips("lexical form", volume(entry));
}

#[test]
fn a_long_lexical_form_round_trips() {
    // Over fourteen units, so it uses raw quote continuation codelets.
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "a surface long enough to need continuation codelets".into(),
        normalized: "a surface long enough to need continuation codelets".into(),
    });
    round_trips("long lexical form", volume(entry));
}

#[test]
fn text_containing_the_frame_marker_round_trips() {
    // The payload must survive a literal closing marker and a backslash.
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "ends with .kyit.zi and a backslash \\".into(),
        normalized: "ends with .kyit.zi and a backslash \\".into(),
    });
    round_trips("frame marker in text", volume(entry));
}

#[test]
fn non_ascii_text_round_trips() {
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "zh".into(),
        surface: "免疫化学".into(),
        normalized: "免疫化学".into(),
    });
    round_trips(
        "non-ascii text",
        volume_with(entry, vec!["en".into(), "zh".into()]),
    );
}

#[test]
fn a_source_link_round_trips() {
    let mut entry = empty_entry();
    entry.source_links.push(SourceLink {
        dataset: "wordnet".into(),
        release: "OEWN 2025".into(),
        identifier: "n:06311813-n".into(),
        relation: "exact-sense".into(),
    });
    round_trips("source link", volume(entry));
}

#[test]
fn a_source_gloss_round_trips() {
    let mut entry = empty_entry();
    // A gloss must cite a source link the entry already carries, so add one.
    entry.source_links.push(SourceLink {
        dataset: "wordnet".into(),
        release: "OEWN 2025".into(),
        identifier: "n:06311813-n".into(),
        relation: "exact-sense".into(),
    });
    entry.source_glosses.push(SourceGloss {
        language: "en".into(),
        text: "a sense-specific gloss".into(),
        dataset: "wordnet".into(),
        release: "OEWN 2025".into(),
        identifier: "n:06311813-n".into(),
    });
    let volume = volume(entry);
    let source = decode_linguisticCommunicationProcess_informationSource(&volume).expect("renders source gloss");
    assert!(
        source.contains("zi.kyit.en.kyit.zi byah zi.kyit.a sense-specific gloss.kyit.zi ka do zron pwoh pcat nyif li"),
        "the gloss carries language, text, and its zero-based source-link index only: {source}"
    );
    assert!(!source.contains("zi.kyit.wordnet.kyit.zi so"));
    round_trips("source gloss", volume);
}

#[test]
fn a_gloss_indexes_the_canonical_source_link_order() {
    let mut entry = empty_entry();
    entry.source_links.extend([
        SourceLink {
            dataset: "z-dataset".into(),
            release: "release".into(),
            identifier: "last".into(),
            relation: "exact-sense".into(),
        },
        SourceLink {
            dataset: "a-dataset".into(),
            release: "release".into(),
            identifier: "first".into(),
            relation: "exact-sense".into(),
        },
    ]);
    entry.source_glosses.push(SourceGloss {
        language: "en".into(),
        text: "gloss for the second ordered source".into(),
        dataset: "z-dataset".into(),
        release: "release".into(),
        identifier: "last".into(),
    });
    let compiled = encode_dictionary(&volume(entry.clone())).expect("canonicalize links");
    let decoded = pyac::dictionary::read_dictionary(std::io::Cursor::new(compiled))
        .expect("read canonical source-link order");
    let rendered = decode_linguisticCommunicationProcess_informationSource(&decoded).expect("render indexed gloss");
    assert!(
        rendered.contains("zi.kyit.en.kyit.zi byah zi.kyit.gloss for the second ordered source.kyit.zi ka do hyik pwoh pcat nyif li"),
        "the gloss index follows the canonical source-link rows: {rendered}"
    );
    round_trips("indexed source gloss", volume(entry));
}

#[test]
fn a_gloss_cannot_ambiguously_select_duplicate_source_identity() {
    let mut entry = empty_entry();
    for relation in ["exact-sense", "close-match"] {
        entry.source_links.push(SourceLink {
            dataset: "wordnet".into(),
            release: "release".into(),
            identifier: "n:1".into(),
            relation: relation.into(),
        });
    }
    entry.source_glosses.push(SourceGloss {
        language: "en".into(),
        text: "a gloss".into(),
        dataset: "wordnet".into(),
        release: "release".into(),
        identifier: "n:1".into(),
    });
    assert!(
        encode_dictionary(&volume(entry)).is_err(),
        "a citation identity with multiple relations cannot pick an atindex"
    );
}

#[test]
fn a_task_round_trips() {
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "worker".into(),
        normalized: "worker".into(),
    });
    entry.task_keys.push(OTHER.to_vec());
    round_trips("task", volume(entry));
}

#[test]
fn a_reference_round_trips() {
    let mut entry = empty_entry();
    entry.translation.push(LexicalForm {
        language: "en".into(),
        surface: "referrer".into(),
        normalized: "referrer".into(),
    });
    // A reference must resolve to another entry in the volume.
    entry.reference.push(OTHER.to_vec());
    round_trips("reference", volume(entry));
}

#[test]
fn an_operation_signature_with_arguments_and_results_round_trips() {
    let mut entry = empty_entry();
    let name_class = pyac_vliw_core::word_code::encode("gi").unwrap();
    entry.operation_signatures.push(OperationSignature {
        verb: vec![pyac_vliw_core::word_code::encode("plus").unwrap()],
        mood: vec![0x217e],
        arguments: vec![
            OperationParameter {
                case_type: ArgumentSlot {
                    grammatical_case: vec![0x245e],
                    noun_class: vec![name_class],
                },
            },
            OperationParameter {
                case_type: ArgumentSlot {
                    grammatical_case: vec![0x243e, 0x495f],
                    noun_class: vec![pyac_vliw_core::word_code::encode("ve").unwrap(), 0x327e],
                },
            },
        ],
        results: vec![OperationResult {
            noun_class: vec![name_class],
        }],
        rust_handler: Some("pyac_vliw_core::semantics_runtime::dispatch::interpret_group".into()),
    });
    let expected_signature = entry.operation_signatures[0].clone();
    let volume = volume(entry);
    let source = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&volume).expect("render signature source");
    assert!(source.contains("la gi ka"));
    assert!(source.contains("ve do"));
    assert!(source.contains("plus li ko so"));
    assert!(!source.contains("la wo gi"));
    assert!(!source.contains("wo ve"));
    assert!(source.contains("pyac_vliw_core::semantics_runtime::dispatch::interpret_group"));
    assert!(
        !source.contains("so hrut li"),
        "argument labels and generic descriptions are redundant with the signature clause"
    );
    assert!(source.contains("gi swih tlic ksik plus li"));
    assert!(!source.contains("zi.kyit.gi.kyit.zi swih tlic ksik li"));
    assert!(!source.contains("yu nyak srim li\nve"));
    let reparsed = glyph_informationSource_parser(&source).expect("parse rendered signature");
    assert_eq!(
        reparsed.entries[0].operation_signatures[0], expected_signature,
        "glyph signature words decode to the same dispatch types and cases"
    );
    round_trips("signature", volume);
}

#[test]
fn tyac_text_read_signature_names_its_vector_type_and_rust_source() {
    let source = include_str!("../../../kwon/tyac.pya");
    let rust_source =
        "crates/pyac-vliw-core/src/semantics_runtime/programlet_actions.rs::text_action_value";
    assert!(source.lines().any(|line| {
        line == format!(
            "la do gi ma tyeh so do pwoh tyac tu ko so zi.kyit.{rust_source}.kyit.zi yu nyak srim li"
        )
    }));
}

#[test]
fn operation_vector_types_use_the_grammar_word_ve() {
    let dictionary = std::fs::read_dir("../../kwon").expect("dictionary source directory");
    for entry in dictionary {
        let path = entry.expect("dictionary entry").path();
        if path.extension().is_none_or(|extension| extension != "pya")
            || path
                .file_name()
                .is_some_and(|name| is_shard_file(&name.to_string_lossy()))
        {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("operation source");
        for line in source
            .lines()
            .filter(|line| line.starts_with("la ") && line.contains("nyak srim li"))
        {
            let words = line.split_whitespace().collect::<Vec<_>>();
            let mood = words
                .iter()
                .position(|word| *word == "tu")
                .expect("signature mood");
            for index in 1..mood {
                if words[index] == "dlek" {
                    assert_eq!(
                        words.get(index + 1),
                        Some(&"jrac"),
                        "{} uses lexical root dlek as a type: {line}",
                        path.display()
                    );
                }
            }
        }
    }
}

#[test]
fn krot_result_types_follow_the_sliced_value_type() {
    let source = include_str!("../../../kwon/krot.pya");
    for line in source.lines().filter(|line| line.starts_with("la ")) {
        let words = line.split_whitespace().collect::<Vec<_>>();
        assert_ne!(words.get(1), Some(&"jric"), "{line}");
        if words.contains(&"fweh") {
            assert_eq!(&words[1..4], &["fweh", "gi", "ma"], "{line}");
        } else {
            assert_eq!(&words[1..4], &["tyeh", "gi", "ma"], "{line}");
        }
    }
}

#[test]
fn operation_signatures_do_not_use_jric_as_a_type_word() {
    for path in std::fs::read_dir("../../kwon").expect("dictionary source directory") {
        let path = path.expect("dictionary entry").path();
        if path.extension().is_none_or(|extension| extension != "pya")
            || path
                .file_name()
                .is_some_and(|name| is_shard_file(&name.to_string_lossy()))
        {
            continue;
        }
        let source = std::fs::read_to_string(path).expect("operation source");
        for line in source
            .lines()
            .filter(|line| line.starts_with("la ") && line.contains("nyak srim li"))
        {
            assert!(!line.contains("jric gi"), "{line}");
        }
    }
}

#[test]
fn a_definition_body_round_trips() {
    // A body is pre-lowered codelets. The published volume has none, so this is the
    // case that proves the definition record has a source form at all.
    let mut entry = empty_entry();
    entry.definition = Some(
        encode_text_sentence(
            &KEY,
            &[pyac::dictionary::DictionaryField {
                grammatical_case: 0x245e,
                value: pyac::dictionary::DictionaryValue::Text("a body".into()),
            }],
        )
        .expect("lower the body"),
    );
    round_trips("definition", volume(entry));
}

fn is_shard_file(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".pya") else {
        return false;
    };
    stem.len() == 2 && stem.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
