use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{SurfaceResolution, locateAttempt_longest_phrases, locateAttempt_surface};
use crate::dictionary::{
    DictionaryFileReader, DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, LexicalForm,
    companion_index_path, encode_dictionary_with_index,
};

/// Build a scratch directory path unique to this process and clock reading.
/// **temp**, Pyac identifier `tric` (*"not permanent; not lasting; impermanent"*)
/// grounds the `temp` part: the directory is created for one test and removed.
fn temp_fileDirectory() -> std::path::PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "pyac-absorption-{}-{timestamp}",
        std::process::id()
    ))
}

fn dictionaryEntry(key: Vec<u16>, surface: &str) -> DictionaryVolumeEntry {
    DictionaryVolumeEntry {
        identifier: key,
        translation: vec![LexicalForm {
            language: "en".to_owned(),
            surface: surface.to_owned(),
            normalized: surface.to_owned(),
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
    }
}

fn reader() -> (std::path::PathBuf, DictionaryFileReader<fs::File>) {
    let directory = temp_fileDirectory();
    fs::create_dir_all(&directory).expect("create temp directory");
    let volume_path = directory.join("dictionary.pyac");
    let address = ["kyut", "hdiis"]
        .into_iter()
        .map(|word| pyac_vliw_core::word_code::encode(word).expect("encode key word"))
        .collect();
    let first_lead = vec![pyac_vliw_core::word_code::encode("hdiis").unwrap()];
    let second_lead = vec![pyac_vliw_core::word_code::encode("tyac").unwrap()];
    let volume = DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "Pyac dictionary".to_owned(),
            title: "Absorption test volume".to_owned(),
            revision: 1,
            languages: vec!["en".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries: vec![
            dictionaryEntry(address, "computer address"),
            dictionaryEntry(first_lead, "lead"),
            dictionaryEntry(second_lead, "lead"),
        ],
    };
    let (volume_bytes, index_bytes) =
        encode_dictionary_with_index(&volume).expect("encode fixture volume and index");
    fs::write(&volume_path, volume_bytes).expect("write dictionary volume");
    fs::write(companion_index_path(&volume_path), index_bytes).expect("write dictionary index");
    let reader = DictionaryFileReader::open_with_index(&volume_path).expect("open dictionary");
    (directory, reader)
}

#[test]
fn exact_surface_resolution_returns_the_unique_linguisticCommunicationProcess_key() {
    let (directory, mut reader) = reader();
    let resolution =
        locateAttempt_surface(&mut reader, "en", "computer address").expect("resolve exact form");
    assert_eq!(
        resolution,
        SurfaceResolution::Unique {
            key: ["kyut", "hdiis"]
                .into_iter()
                .map(|word| pyac_vliw_core::word_code::encode(word).unwrap())
                .collect(),
        }
    );
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn many_surface_choice_keep_distinct_dictionaryEntry() {
    let (directory, mut reader) = reader();
    let resolution =
        locateAttempt_surface(&mut reader, "en", "lead").expect("resolve ambiguous form");
    assert_eq!(
        resolution,
        SurfaceResolution::Ambiguous {
            keys: vec![
                vec![pyac_vliw_core::word_code::encode("hdiis").unwrap()],
                vec![pyac_vliw_core::word_code::encode("tyac").unwrap()],
            ],
        }
    );
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn missing_surface_resolution_is_explicitly_unknown() {
    let (directory, mut reader) = reader();
    let resolution =
        locateAttempt_surface(&mut reader, "en", "unlisted").expect("resolve missing form");
    assert_eq!(resolution, SurfaceResolution::Unknown);
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn longest_exact_compound_wins_over_shorter_unknown_words() {
    let (directory, mut reader) = reader();
    let matches = locateAttempt_longest_phrases(&mut reader, "en", &["computer", "address"])
        .expect("resolve phrase sequence");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].token_range, 0..2);
    assert_eq!(matches[0].surface, "computer address");
    assert!(matches!(
        &matches[0].resolution,
        SurfaceResolution::Unique { key }
            if key == &[
                pyac_vliw_core::word_code::encode("kyut").unwrap(),
                pyac_vliw_core::word_code::encode("hdiis").unwrap(),
            ]
    ));
    fs::remove_dir_all(directory).expect("remove temp directory");
}

#[test]
fn an_ambiguous_longest_phrase_is_not_replaced_by_a_shorter_guess() {
    let (directory, mut reader) = reader();
    let matches = locateAttempt_longest_phrases(&mut reader, "en", &["lead"])
        .expect("resolve phrase sequence");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].token_range, 0..1);
    assert!(matches!(
        matches[0].resolution,
        SurfaceResolution::Ambiguous { .. }
    ));
    fs::remove_dir_all(directory).expect("remove temp directory");
}
