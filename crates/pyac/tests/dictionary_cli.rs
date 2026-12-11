use std::collections::BTreeMap;
use std::fs;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use pyac::dictionary::{
    ArgumentSlot, DictionaryField, DictionaryFileReader, DictionaryMetadata, DictionaryReadError,
    DictionaryValue, DictionaryVolume, DictionaryVolumeEntry, LexicalForm, OperationParameter,
    OperationSignature, SourceGloss, SourceLink, companion_index_path, encode_dictionary,
    encode_dictionary_with_index, encode_text_sentence, read_dictionary,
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
/// Building its fixture from glyph rows would duplicate the source byte gate, and the source byte gate is already
/// the gate on source-to-volume. So the fixture is constructed as a model and
/// encoded, and the test reads it back through the command line.
fn fixture() -> DictionaryVolume {
    let definition = encode_text_sentence(
        &[0xa96a, 0x6c22],
        &[DictionaryField {
            grammatical_case: 0x245e,
            value: DictionaryValue::Text("Une entrée utilisée par le test CLI."),
        }],
    )
    .expect("encode definition");
    DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "Pyac dictionary".to_owned(),
            title: "CLI test volume".to_owned(),
            revision: 1,
            languages: vec!["fr".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries: vec![DictionaryVolumeEntry {
            identifier: vec![0xa96a, 0x6c22],
            translation: vec![
                LexicalForm {
                    language: "fr".to_owned(),
                    surface: "dictionnaire".to_owned(),
                    normalized: "dictionnaire".to_owned(),
                },
                LexicalForm {
                    language: "fr".to_owned(),
                    surface: "lexique".to_owned(),
                    normalized: "lexique".to_owned(),
                },
            ],
            unique_translation: Vec::new(),
            word_form: Vec::new(),
            source_links: vec![SourceLink {
                dataset: "wordnet".to_owned(),
                release: "OEWN 2025".to_owned(),
                identifier: "n:06311813-n".to_owned(),
                relation: "exact-sense".to_owned(),
            }],
            source_glosses: vec![SourceGloss {
                language: "fr".to_owned(),
                text: "Une entrée utilisée par le test CLI.".to_owned(),
                dataset: "wordnet".to_owned(),
                release: "OEWN 2025".to_owned(),
                identifier: "n:06311813-n".to_owned(),
            }],
            grammatical_form: Vec::new(),
            task_keys: Vec::new(),
            reference: Vec::new(),
            operation_signatures: vec![OperationSignature {
                verb: vec![0xa96a],
                mood: vec![0x217e],
                arguments: vec![OperationParameter {
                    case_type: ArgumentSlot {
                        grammatical_case: vec![0x245e],
                        noun_class: vec![0x225e],
                    },
                }],
                results: Vec::new(),
                rust_handler: None,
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
    editable.entries[0].translation[0].surface = "immunisé".to_owned();
    editable.entries[0].translation[0].normalized = "immunisé".to_owned();
    editable.entries[0].source_glosses[0].text = "Une entrée utilisée par le test CLI.".to_owned();
    editable.entries[0].definition = None;
    let (volume, index) = encode_dictionary_with_index(&editable).expect("encode both packs");
    fs::write(&volume_path, &volume).expect("write volume");
    fs::write(companion_index_path(&volume_path), index).expect("write companion");

    let mut indexed = DictionaryFileReader::open_with_index(&volume_path).expect("open indexed");
    let before = indexed
        .lookup_surface("fr", "immunisé")
        .expect("initial lookup");
    assert_eq!(before.len(), 1);

    // Change the surface while leaving the companion stale. Its digest forces
    // open_with_index to rebuild the lookup postings from the v8 rows.
    editable.entries[0].translation[0].surface = "vacciné".to_owned();
    editable.entries[0].translation[0].normalized = "vacciné".to_owned();
    let edited = encode_dictionary(&editable).expect("encode changed v8 volume");
    let decoded =
        read_dictionary(std::io::Cursor::new(edited.clone())).expect("decode edited volume");
    let edited_form = decoded.entries[0]
        .translation
        .iter()
        .find(|form| form.surface == "vacciné")
        .expect("edited translation survives");
    assert_eq!(edited_form.normalized, "vacciné");
    fs::write(&volume_path, &edited).expect("write direct edit");

    let mut rebuilt = DictionaryFileReader::open_with_index(&volume_path).expect("rebuild index");
    assert_eq!(rebuilt.lookup_surface("fr", "vacciné").unwrap(), before);
    assert!(rebuilt.lookup_surface("fr", "immunisé").unwrap().is_empty());
    assert_eq!(rebuilt.lookup_surface("fr", "lexique").unwrap(), before);

    let mut volume_only =
        DictionaryFileReader::open(std::io::Cursor::new(edited)).expect("open without companion");
    assert!(volume_only.read_dictionaryEntry(&[0xa96a, 0x6c22]).is_ok());
    assert!(matches!(
        volume_only.lookup_surface("fr", "vacciné"),
        Err(DictionaryReadError::MissingIndex)
    ));
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn definition_terms_and_source_relations_have_exact_index_lookups() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    fs::write(
        &volume_path,
        encode_dictionary(&fixture()).expect("encode volume"),
    )
    .expect("write volume");

    let mut reader = DictionaryFileReader::open_with_index(&volume_path).expect("open index");
    let expected = reader
        .lookup_surface("fr", "dictionnaire")
        .expect("lookup surface");
    assert_eq!(
        reader
            .locateAttempt_definitions("fr", "ENTRÉE utilisée!")
            .expect("search linked definitions"),
        expected
    );
    assert!(
        reader
            .locateAttempt_definitions("fr", "entrée absente")
            .expect("search with a missing term")
            .is_empty()
    );
    assert_eq!(
        reader
            .lookup_informationSource_relation("wordnet", "OEWN 2025", "n:06311813-n", "exact-sense")
            .expect("lookup exact relationship"),
        expected
    );
    assert!(
        reader
            .lookup_informationSource_relation("wordnet", "OEWN 2025", "n:06311813-n", "subsumed-by")
            .expect("lookup different relationship")
            .is_empty()
    );
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn surface_lookup_normalizes_computer_address_and_pyac_spelling_aliases() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    let mut volume = fixture();
    volume.metadata.languages = vec!["en".to_owned(), "fr".to_owned()];
    let pyac_words = vec![
        pyac_vliw_core::word_code::encode("kyut").expect("encode computer atom"),
        pyac_vliw_core::word_code::encode("hdiis").expect("encode address atom"),
    ];
    volume.entries[0].identifier = pyac_words.clone();
    volume.entries[0].translation.extend([LexicalForm {
        language: "en".to_owned(),
        surface: "computer address".to_owned(),
        normalized: "computer address".to_owned(),
    }]);
    assert_eq!(
        pyac_vliw_core::word_code::encode("hdi7s").expect("encode historical spelling"),
        pyac_words[1]
    );
    fs::write(
        &volume_path,
        encode_dictionary(&volume).expect("encode volume"),
    )
    .expect("write volume");
    let volume_arg = volume_path.to_str().expect("UTF-8 path");

    let spaced = run(&["surface", volume_arg, "en", "computer address"]);
    let hyphenated = run(&["surface", volume_arg, "en", "computer-address"]);
    assert_eq!(hyphenated["matches"], spaced["matches"]);

    let default_pyac = run(&["surface", volume_arg, "pyac", "kyut hdiis"]);
    let historical_pyac = run(&["surface", volume_arg, "pyac", "kyut hdi7s"]);
    assert_eq!(historical_pyac["matches"], default_pyac["matches"]);
    let mut ipa = String::new();
    for word in pyac_words {
        let mut buffer = [0u8; 32];
        let length = pyac_vliw_core::word_code::decode_ipa(word, &mut buffer)
            .expect("decode Pyac form to IPA");
        if !ipa.is_empty() {
            ipa.push(' ');
        }
        ipa.push_str(std::str::from_utf8(&buffer[..length]).expect("IPA is UTF-8"));
    }
    let ipa_pyac = run(&["surface", volume_arg, "pyac", &ipa]);
    assert_eq!(ipa_pyac["matches"], default_pyac["matches"]);
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn pyac_cli_uses_case_labeled_queries_and_system_locale() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    let mut volume = fixture();
    volume.metadata.languages = vec!["en".to_owned(), "fr".to_owned(), "pyac".to_owned()];
    volume.entries[0].identifier = vec![
        pyac_vliw_core::word_code::encode("kyut").expect("encode computer atom"),
        pyac_vliw_core::word_code::encode("hdiis").expect("encode address atom"),
    ];
    volume.entries[0].source_links[0].release = "OEWN 2025".to_owned();
    volume.entries[0].source_links[0].identifier = "n:06367922-n".to_owned();
    volume.entries[0].source_glosses[0].language = "en".to_owned();
    volume.entries[0].source_glosses[0].text =
        "(computer science) the code that identifies where a piece of information is stored"
            .to_owned();
    volume.entries[0].source_glosses[0].release = "OEWN 2025".to_owned();
    volume.entries[0].source_glosses[0].identifier = "n:06367922-n".to_owned();
    volume.entries[0].translation.extend([
        LexicalForm {
            language: "en".to_owned(),
            surface: "computer address".to_owned(),
            normalized: "computer address".to_owned(),
        },
        LexicalForm {
            language: "en".to_owned(),
            surface: "address".to_owned(),
            normalized: "address".to_owned(),
        },
    ]);
    fs::write(
        &volume_path,
        encode_dictionary(&volume).expect("encode volume"),
    )
    .expect("write volume");

    for (args, locale, expected) in [
        (
            &["dict", "from", "pyac", "kyut", "hdiis"][..],
            "en_CA.UTF-8",
            "computer address",
        ),
        (
            &["dict", "from", "computer-address"][..],
            "en_CA.UTF-8",
            "computer address",
        ),
        (
            &["dict", "from", "dictionnaire"][..],
            "fr_CA.UTF-8",
            "dictionnaire",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_pyac"))
            .args(args)
            .env("PYAC_REFERENCE_VOLUME", &volume_path)
            .env("LC_ALL", locale)
            .env_remove("LC_MESSAGES")
            .env_remove("LANGUAGE")
            .current_dir(&directory)
            .output()
            .expect("run pyac lookup");
        assert!(
            output.status.success(),
            "pyac failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("kyut hdiis"),
            "lookup omitted its Pyac form: {stdout}"
        );
        assert!(
            stdout.contains(expected),
            "lookup omitted {expected}: {stdout}"
        );
        // The WordNet citation and definition are separate records in the output format.
        // Check that both appear (the citation line contains the WordNet identifier,
        // and the definition line contains the expected text).
        assert!(stdout.contains("n:06367922-n"), "lookup omitted WordNet identifier: {stdout}");
        assert!(stdout.contains("(computer science) the code that identifies where a piece of information is stored"), "lookup omitted definition: {stdout}");
    }

    let help = Command::new(env!("CARGO_BIN_EXE_pyac"))
        .arg("--help")
        .output()
        .expect("run pyac help");
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("pyac dict from pyac hdiis"));
    assert!(help.contains("pyac dict from pyac kyut hdiis"));
    assert!(help.contains("system locale"));
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn pyac_lookup_follows_mirrored_grammar_forms_to_canonical_citations() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    let hnuc = pyac_vliw_core::word_code::encode("hnuc").expect("encode number concept");
    let do_word = pyac_vliw_core::word_code::encode("do").expect("encode grammar token");

    let mut volume = fixture();
    volume.metadata.languages = vec!["en".to_owned()];
    let mut number = volume.entries.remove(0);
    number.identifier = vec![hnuc];
    number.translation = vec![LexicalForm {
        language: "en".to_owned(),
        surface: "number".to_owned(),
        normalized: "number".to_owned(),
    }];
    number.source_links = vec![SourceLink {
        dataset: "wordnet".to_owned(),
        release: "fixture".to_owned(),
        identifier: "n:00000001-n".to_owned(),
        relation: "exact-sense".to_owned(),
    }];
    number.source_glosses = vec![SourceGloss {
        language: "en".to_owned(),
        text: "a test numeric concept".to_owned(),
        dataset: "wordnet".to_owned(),
        release: "fixture".to_owned(),
        identifier: "n:00000001-n".to_owned(),
    }];
    number.grammatical_form = vec![do_word];
    number.task_keys.clear();
    number.reference.clear();
    number.operation_signatures.clear();
    number.definition = None;

    let mut grammar_token = number.clone();
    grammar_token.identifier = vec![do_word];
    grammar_token.word_form = vec![vec![hnuc]];
    grammar_token.source_links.clear();
    grammar_token.source_glosses.clear();
    grammar_token.grammatical_form.clear();

    volume.entries = vec![grammar_token, number];
    fs::write(
        &volume_path,
        encode_dictionary(&volume).expect("encode reciprocal form links"),
    )
    .expect("write volume");

    for query in ["do", "hnuc"] {
        let output = Command::new(env!("CARGO_BIN_EXE_pyac"))
            .args(["dict", "from", "pyac", query])
            .env("PYAC_REFERENCE_VOLUME", &volume_path)
            .env("LC_ALL", "en_CA.UTF-8")
            .current_dir(&directory)
            .output()
            .expect("run Pyac grammar-form lookup");
        assert!(
            output.status.success(),
            "lookup failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        // The CLI outputs entries in Pyac record format, not labeled text.
        // Check that both the grammar token and lexical key appear in the output.
        assert!(stdout.contains("do"), "missing grammar token: {stdout}");
        assert!(stdout.contains("hnuc"), "missing lexical key: {stdout}");
        // The WordNet citation and definition are separate records.
        assert!(stdout.contains("n:00000001-n"), "missing WordNet identifier through {query}: {stdout}");
        assert!(stdout.contains("a test numeric concept"), "missing definition through {query}: {stdout}");
    }
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn sidecar_postings_frame_multiple_multiword_keys_across_codelets() {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("many.pyac");
    let dictionary_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root")
        .join("kwon");
    let mut files = BTreeMap::new();
    for item in fs::read_dir(dictionary_root).expect("read glyph source directory") {
        let item = item.expect("read glyph source entry");
        let name = item
            .file_name()
            .into_string()
            .expect("UTF-8 glyph file name");
        if name.ends_with(".pya") {
            files.insert(
                name,
                fs::read_to_string(item.path()).expect("read glyph source file"),
            );
        }
    }
    let source = pyac::dictionary::assemble_parts(&files).expect("assemble glyph source");
    let source = pyac::dictionary::glyph_informationSource_parser(&source).expect("parse glyph source");
    let keys: Vec<Vec<u16>> = source
        .entries
        .iter()
        .filter(|entry| entry.identifier.len() > 1)
        .take(96)
        .map(|entry| entry.identifier.clone())
        .collect();
    assert_eq!(keys.len(), 96, "need 96 canonical multiword keys");
    let volume = DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "Pyac dictionary".to_owned(),
            title: "Many-key test".to_owned(),
            revision: 1,
            languages: vec!["fr".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries: keys
            .into_iter()
            .map(|key| DictionaryVolumeEntry {
                identifier: key,
                translation: vec![LexicalForm {
                    language: "fr".to_owned(),
                    surface: "forme partagée".to_owned(),
                    normalized: "forme partagée".to_owned(),
                }],
                unique_translation: Vec::new(),
                word_form: Vec::new(),
                source_links: Vec::new(),
                source_glosses: Vec::new(),
                grammatical_form: Vec::new(),
                task_keys: Vec::new(),
                reference: Vec::new(),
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
        reader.lookup_surface("fr", "forme partagée").unwrap().len(),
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

    let surface = run(&["surface", volume_arg, "fr", "dictionnaire"]);
    let searched = run(&[
        "search-dictionaryEntry",
        volume_arg,
        "fr",
        "dictionnaire",
    ]);
    let offset = searched["matches"][0]["offset"].clone();
    assert_eq!(surface["matches"], serde_json::json!([offset]));
    assert_eq!(
        searched["matches"][0]["key"],
        serde_json::json!([0xa96a, 0x6c22])
    );
    let text = searched["matches"][0]["text"]
        .as_str()
        .expect("the search returns each entry as readable text, not codelet bytes");
    assert!(
        text.contains("dictionnaire"),
        "the readable text carries the entry's own surface: {text}"
    );
    assert!(searched["matches"][0]["text"].as_array().is_none());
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

    let definition_matches = run(&["definition-search", volume_arg, "fr", "ENTRÉE utilisée!"]);
    assert_eq!(
        definition_matches["matches"][0]["key"],
        serde_json::json!([0xa96a, 0x6c22])
    );
    let relation_matches = run(&[
        "relation",
        volume_arg,
        "wordnet",
        "OEWN 2025",
        "n:06311813-n",
        "exact-sense",
    ]);
    assert_eq!(
        relation_matches["matches"][0]["key"],
        serde_json::json!([0xa96a, 0x6c22])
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
        "fr",
        "dictionnaire",
    ]);
    assert_eq!(benchmark["iterations"], 1000);
    assert_eq!(benchmark["warmupIterations"], 5);
    assert_eq!(benchmark["entryCount"], 1);
    assert_eq!(benchmark["matchesPerIteration"], 1);
    assert!(benchmark["lookupMeanNs"].as_u64().is_some());
    assert!(benchmark["lookupsPerSecond"].as_f64().unwrap() > 0.0);
    fs::remove_dir_all(directory).expect("remove temp directory");
}
