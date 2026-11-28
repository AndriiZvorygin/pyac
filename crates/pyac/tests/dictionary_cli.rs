use std::fs;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use pyac::dictionary::{
    ArgumentSlot, DictionaryField, DictionaryFileReader, DictionaryMetadata, DictionaryReadError,
    DictionaryValue, DictionaryVolume, DictionaryVolumeEntry, LexicalForm, OperationParameter,
    OperationSignature, SourceGloss, SourceLink, companion_index_path, encode_dictionary,
    encode_dictionary_with_index, encode_text_sentence, read_volume,
};
use serde_json::Value;

fn temporary_directory() -> std::path::PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "pyac-dictionary-cli-{}-{timestamp}",
        std::process::id()
    ))
}

/// The fixture volume, built through the library.
///
/// The CLI test is about the CLI: `examine`, `surface`, `entry`, `criterion`.
/// Building its fixture by hand in English Pyash would be inventing source the
/// repository does not otherwise contain, and `dictionary_compile.rs` is already
/// the gate on source-to-volume. So the fixture is constructed as a model and
/// encoded, and the test reads it back through the command line.
fn fixture() -> DictionaryVolume {
    let definition = encode_text_sentence(
        &[0xa96a, 0x6c22],
        &[DictionaryField {
            grammatical_case: 0x245e,
            value: DictionaryValue::Text("A dictionary entry used by the CLI test."),
        }],
    )
    .expect("encode definition");
    DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "English Pyash dictionary".to_owned(),
            title: "CLI test volume".to_owned(),
            revision: 1,
            languages: vec!["en".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries: vec![DictionaryVolumeEntry {
            key: vec![0xa96a, 0x6c22],
            lexical_forms: vec![
                LexicalForm {
                    language: "en".to_owned(),
                    surface: "dictionary".to_owned(),
                    normalized: "dictionary".to_owned(),
                },
                LexicalForm {
                    language: "en".to_owned(),
                    surface: "lexicon".to_owned(),
                    normalized: "lexicon".to_owned(),
                },
            ],
            source_links: vec![SourceLink {
                dataset: "wordnet".to_owned(),
                release: "OEWN 2025".to_owned(),
                identifier: "n:06311813-n".to_owned(),
                relation: "exact-sense".to_owned(),
            }],
            source_glosses: vec![SourceGloss {
                language: "en".to_owned(),
                text: "A dictionary entry used by the CLI test.".to_owned(),
                dataset: "wordnet".to_owned(),
                release: "OEWN 2025".to_owned(),
                identifier: "n:06311813-n".to_owned(),
            }],
            component_keys: Vec::new(),
            task_keys: Vec::new(),
            references: Vec::new(),
            operation_signatures: vec![OperationSignature {
                verb: vec![0xa96a],
                mood: vec![0x245e],
                arguments: vec![OperationParameter {
                    case_type: ArgumentSlot {
                        grammatical_case: vec![0x229e],
                        noun_class: vec![0x225e],
                    },
                    tag_label: "subject".to_owned(),
                    descriptive_specification: "what the entry is about".to_owned(),
                }],
                results: Vec::new(),
            }],
            definition: Some(definition),
        }],
    }
}

#[test]
fn edited_volume_rebuilds_its_companion_and_still_supports_key_reads_alone() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    let mut editable = fixture();
    editable.entries[0].lexical_forms[0].surface = "immune".to_owned();
    editable.entries[0].lexical_forms[0].normalized = "immune".to_owned();
    editable.entries[0].source_glosses[0].text = "An entry used by the CLI test.".to_owned();
    editable.entries[0].definition = None;
    let (volume, index) = encode_dictionary_with_index(&editable).expect("encode both packs");
    fs::write(&volume_path, &volume).expect("write volume");
    fs::write(companion_index_path(&volume_path), index).expect("write companion");

    let mut indexed = DictionaryFileReader::open_with_index(&volume_path).expect("open indexed");
    let before = indexed
        .lookup_surface("en", "immune")
        .expect("initial lookup");
    assert_eq!(before.len(), 1);

    // Replace only the lexical sentence. The cached normalized field remains
    // "immune", and this edit adds a codelet to the volume.
    let mut edited = volume.clone();
    let key = [0xa96a, 0x6c22];
    let replacement = encode_text_sentence(
        &key,
        &[
            DictionaryField {
                grammatical_case: 0x414f,
                value: DictionaryValue::Text("en"),
            },
            DictionaryField {
                grammatical_case: 0x313e,
                value: DictionaryValue::Text("immunised"),
            },
            DictionaryField {
                grammatical_case: 0x243e,
                value: DictionaryValue::Text("immune"),
            },
        ],
    )
    .expect("encode edited lexical sentence");
    let mut raw_reader = DictionaryFileReader::open(std::io::Cursor::new(volume.clone()))
        .expect("open original volume");
    let entry_start = raw_reader.canonical_keys_with_offsets().unwrap()[0].1;
    let marker_count = sentence_codelet_count(&volume, entry_start);
    replace_sentence(&mut edited, entry_start + marker_count, &replacement);
    assert_eq!(edited.len(), volume.len() + 32);
    let decoded = read_volume(std::io::Cursor::new(edited.clone())).expect("decode direct edit");
    assert_eq!(decoded.entries[0].lexical_forms[0].surface, "immunised");
    assert_eq!(decoded.entries[0].lexical_forms[0].normalized, "immune");
    fs::write(&volume_path, &edited).expect("write direct edit");

    let mut rebuilt = DictionaryFileReader::open_with_index(&volume_path).expect("rebuild index");
    assert_eq!(rebuilt.lookup_surface("en", "immunised").unwrap(), before);
    assert!(rebuilt.lookup_surface("en", "immune").unwrap().is_empty());
    assert_eq!(rebuilt.lookup_surface("en", "lexicon").unwrap(), before);

    let mut volume_only =
        DictionaryFileReader::open(std::io::Cursor::new(edited)).expect("open without companion");
    assert!(volume_only.read_entry(&[0xa96a, 0x6c22]).is_ok());
    assert!(matches!(
        volume_only.lookup_surface("en", "immunised"),
        Err(DictionaryReadError::MissingIndex)
    ));
    fs::remove_dir_all(directory).expect("remove temp directory");
}

fn sentence_codelet_count(bytes: &[u8], start: u32) -> u32 {
    let mut count = 0u32;
    loop {
        let offset = 32 + (start + count) as usize * 32;
        let head = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
        count += 1;
        if head & 1 != 0 {
            return count;
        }
    }
}

fn replace_sentence(bytes: &mut Vec<u8>, start: u32, replacement: &[[u16; 16]]) {
    let old_count = sentence_codelet_count(bytes, start);
    let start_byte = 32 + start as usize * 32;
    let end_byte = start_byte + old_count as usize * 32;
    let mut encoded = Vec::with_capacity(replacement.len() * 32);
    for codelet in replacement {
        for word in codelet {
            encoded.extend_from_slice(&word.to_le_bytes());
        }
    }
    bytes.splice(start_byte..end_byte, encoded);
}

#[test]
fn sidecar_postings_frame_multiple_multiword_keys_across_codelets() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("many.pyac");
    let volume = DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "English Pyash dictionary".to_owned(),
            title: "Many-key test".to_owned(),
            revision: 1,
            languages: vec!["en".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries: (0..96)
            .map(|number| DictionaryVolumeEntry {
                key: vec![0x3000 + number, 0x4000 + number],
                lexical_forms: vec![LexicalForm {
                    language: "en".to_owned(),
                    surface: "shared form".to_owned(),
                    normalized: "shared form".to_owned(),
                }],
                source_links: Vec::new(),
                source_glosses: Vec::new(),
                component_keys: Vec::new(),
                task_keys: Vec::new(),
                references: Vec::new(),
                operation_signatures: Vec::new(),
                definition: None,
            })
            .collect(),
    };
    let (volume_bytes, index_bytes) = encode_dictionary_with_index(&volume).expect("encode packs");
    fs::write(&volume_path, volume_bytes).expect("write volume");
    fs::write(companion_index_path(&volume_path), index_bytes).expect("write index");

    let mut reader = DictionaryFileReader::open_with_index(&volume_path).expect("open index");
    assert_eq!(
        reader.lookup_surface("en", "shared form").unwrap().len(),
        96
    );
    fs::remove_dir_all(directory).expect("remove temp directory");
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
fn compiled_cli_examines_looks_up_and_measures_a_volume() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume = directory.join("dictionary.pyac");
    let volume_arg = volume.to_str().expect("UTF-8 temp path");
    fs::write(
        &volume,
        encode_dictionary(&fixture()).expect("encode volume"),
    )
    .expect("write volume");

    let inspected = run(&["examine", volume_arg]);
    assert_eq!(inspected["metadata"]["title"], "CLI test volume");
    assert_eq!(inspected["entryCount"], 1);
    assert!(inspected["openMs"].as_f64().is_some());

    let surface = run(&["surface", volume_arg, "en", "dictionary"]);
    let surface_entries = run(&["surface-entries", volume_arg, "en", "dictionary"]);
    let offset = surface_entries["matches"][0]["offset"].clone();
    assert_eq!(surface["matches"], serde_json::json!([offset]));
    assert!(
        !surface_entries["matches"][0]["codelets"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(surface["lookupNs"].as_u64().is_some());

    let source = run(&[
        "source-entries",
        volume_arg,
        "wordnet",
        "OEWN 2025",
        "n:06311813-n",
    ]);
    assert_eq!(source["matches"].as_array().unwrap().len(), 1);
    assert!(
        !source["matches"][0]["codelets"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let entry = run(&["key", volume_arg, "a96a,6c22"]);
    assert_eq!(entry["key"], serde_json::json!([0xa96a, 0x6c22]));
    assert!(!entry["codelets"].as_array().unwrap().is_empty());

    let full_entry = run(&["entry", volume_arg, "a96a,6c22"]);
    assert_eq!(full_entry["hasDefinition"], true);
    assert!(
        full_entry["codelets"].as_array().unwrap().len()
            > entry["codelets"].as_array().unwrap().len()
    );

    let benchmark = run(&[
        "criterion",
        volume_arg,
        "1000",
        "surface",
        "en",
        "dictionary",
    ]);
    assert_eq!(benchmark["iterations"], 1000);
    assert_eq!(benchmark["warmupIterations"], 5);
    assert_eq!(benchmark["entryCount"], 1);
    assert_eq!(benchmark["matchesPerIteration"], 1);
    assert!(benchmark["lookupMeanNs"].as_u64().is_some());
    assert!(benchmark["lookupsPerSecond"].as_f64().unwrap() > 0.0);
    fs::remove_dir_all(directory).expect("remove temp directory");
}
