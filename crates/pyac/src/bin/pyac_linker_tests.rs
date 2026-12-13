#![allow(non_snake_case)]
use super::*;
use pyac::dictionary::{DictionaryMetadata, LexicalForm};

fn dictionaryEntry(key: u16) -> DictionaryVolumeEntry {
    DictionaryVolumeEntry {
        identifier: vec![key],
        translation: vec![LexicalForm {
            language: "en".to_owned(),
            surface: "shared".to_owned(),
            normalized: "shared".to_owned(),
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

#[test]
fn unitOne_seriesLink_plan_cannot_assign_unitOne_sense_to_two_entries() {
    let directory = std::env::temp_dir().join(format!(
        "pyac-linker-plan-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("entries-s.json"),
        r#"{"shared":{"n":{"sense":[{"synset":"00000001-n"}]}}}"#,
    )
    .unwrap();
    std::fs::write(
        directory.join("noun.test.json"),
        r#"{"00000001-n":{"definition":["a shared test meaning"],"hypernym":[]}}"#,
    )
    .unwrap();

    let graph = WordNetGraph::open(&directory).unwrap();
    let volume = DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "test".to_owned(),
            title: "test".to_owned(),
            revision: 1,
            languages: vec!["en".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        // Input order is deliberately reversed. The lexicographically first key is
        // the stable owner when two entries claim the same exact sense.
        entries: vec![dictionaryEntry(2), dictionaryEntry(1)],
    };
    let report = planMaking(&volume, &graph, None, |key| {
        Ok(match key[0] {
            1 => "first".to_owned(),
            _ => "second".to_owned(),
        })
    });

    let selected = report
        .applied
        .iter()
        .filter_map(|decision| decision.chosen())
        .map(|candidate| candidate.identifier.as_str())
        .collect::<Vec<_>>();
    assert_eq!(selected, ["n:00000001-n"]);
    assert_eq!(report.claimed_elsewhere, ["second"]);
    std::fs::remove_dir_all(directory).unwrap();
}
