use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use pyac::dictionary::{
    DictionaryFileReader, DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, LexicalForm,
    SourceLink, companion_index_path, encode_dictionary_with_index,
};
use pyac::sentence_lowering::{FormStatus, LoweringError, lower_english_paragraph};

fn temporary_directory() -> std::path::PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "pyac-sentence-lowering-{}-{timestamp}",
        std::process::id()
    ))
}

fn word(spelling: &str) -> u16 {
    pyac_vliw_core::word_code::encode(spelling).expect("fixture Pyac word")
}

fn entry(key: &str, surface: &str, part_of_speech: char) -> DictionaryVolumeEntry {
    DictionaryVolumeEntry {
        identifier: key.split_whitespace().map(word).collect(),
        translation: vec![LexicalForm {
            language: "en".to_owned(),
            surface: surface.to_owned(),
            normalized: surface.to_lowercase(),
        }],
        unique_translation: Vec::new(),
        word_form: Vec::new(),
        source_links: vec![SourceLink {
            dataset: "wordnet".to_owned(),
            release: "fixture".to_owned(),
            identifier: format!("{part_of_speech}:00000001-{part_of_speech}"),
            relation: "exact-sense".to_owned(),
        }],
        source_glosses: Vec::new(),
        grammatical_form: Vec::new(),
        task_keys: Vec::new(),
        reference: Vec::new(),
        operation_signatures: Vec::new(),
        definition: None,
    }
}

fn reader() -> (std::path::PathBuf, DictionaryFileReader<fs::File>) {
    reader_with_entries(vec![
        entry("hdiis", "dog", 'n'),
        entry("tyac", "sees", 'v'),
        entry("hyis", "see", 'v'),
        entry("kwon", "cat", 'n'),
        entry("kyut hdiis", "computer address", 'n'),
        entry("hwap", "café", 'n'),
        entry("hyac", "house", 'n'),
        entry("myim", "teacher", 'n'),
        entry("flut", "knows", 'v'),
        entry("cwas", "sleeps", 'v'),
    ])
}

fn reader_with_entries(
    entries: Vec<DictionaryVolumeEntry>,
) -> (std::path::PathBuf, DictionaryFileReader<fs::File>) {
    let directory = temporary_directory();
    fs::create_dir_all(&directory).expect("create temporary dictionary directory");
    let path = directory.join("dictionary.pyac");
    let volume = DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: "Pyac dictionary".to_owned(),
            title: "Sentence-lowering fixture".to_owned(),
            revision: 1,
            languages: vec!["en".to_owned()],
            normalization_policy: "NFC".to_owned(),
        },
        entries,
    };
    let (volume_bytes, index_bytes) =
        encode_dictionary_with_index(&volume).expect("encode fixture dictionary");
    fs::write(&path, volume_bytes).expect("write fixture volume");
    fs::write(companion_index_path(&path), index_bytes).expect("write fixture index");
    let reader = DictionaryFileReader::open_with_index(&path).expect("open fixture dictionary");
    (directory, reader)
}

#[test]
fn simple_complete_sentence_lowers_to_the_exact_pyac_codelet() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(&mut reader, "en", "The dog sees the cat.")
        .expect("complete simple sentence lowers");

    assert_eq!(lowered.sentences.len(), 1);
    let sentence = &lowered.sentences[0];
    assert_eq!(sentence.clause.subject.key, [word("hdiis")]);
    assert_eq!(sentence.clause.verb.key, [word("tyac")]);
    assert_eq!(
        sentence
            .clause
            .object
            .as_ref()
            .map(|phrase| phrase.key.as_slice()),
        Some([word("kwon")].as_slice())
    );
    assert!(sentence.clause.object_clause.is_none());

    let expected = [
        0x0055,
        word("hdiis"),
        word("na"),
        word("kwon"),
        word("ka"),
        word("tyac"),
        word("li"),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    assert_eq!(sentence.codelets, [expected]);
    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    assert_eq!(pack.codelets, [expected]);
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn object_complement_clause_lowers_as_a_complete_nested_pyac_clause() {
    let (directory, mut reader) = reader();
    let lowered =
        lower_english_paragraph(&mut reader, "en", "The teacher knows that the dog sleeps.")
            .expect("supported object complement lowers");

    assert_eq!(lowered.sentences.len(), 1);
    let outer = &lowered.sentences[0];
    assert_eq!(outer.clause.subject.key, [word("myim")]);
    assert_eq!(outer.clause.verb.key, [word("flut")]);
    assert!(outer.clause.object.is_none());
    let nested = outer
        .clause
        .object_clause
        .as_deref()
        .expect("nested clause");
    assert_eq!(nested.subject.key, [word("hdiis")]);
    assert_eq!(nested.verb.key, [word("cwas")]);
    assert!(nested.object.is_none());
    assert!(nested.object_clause.is_none());
    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    let mut expected_words = [[0u32; pyac::WORDS_PER_CODELET]; 4];
    let expected_count = pyac_vliw_core::text_encode::encode_sentence(
        "myim na la hdiis na cwas li ko ka flut li",
        &mut expected_words,
    )
    .expect("fixture's canonical nested Pyac sentence");
    let expected_codelets = expected_words[..expected_count]
        .iter()
        .map(|codelet| std::array::from_fn(|index| codelet[index] as u16))
        .collect::<Vec<_>>();
    assert_eq!(outer.codelets, expected_codelets);
    assert_eq!(pack.codelets, expected_codelets);

    let flat_words = pack
        .codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied().map(u32::from))
        .collect::<Vec<_>>();
    let (decoded, _) = pyac_vliw_core::decode_sentence(&flat_words, pack.codelets.len(), 0)
        .expect("nested clause decodes through the Rust sentence parser");
    assert_eq!(
        decoded
            .fields()
            .iter()
            .map(|field| field.case)
            .collect::<Vec<_>>(),
        [u32::from(word("na")), u32::from(word("ka")),]
    );
    assert_eq!(decoded.mood(), u32::from(word("li")));
    let object = decoded.field(u32::from(word("ka"))).expect("object field");
    assert_eq!(flat_words[object.start + 1], u32::from(word("la")));
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn multiple_complete_sentences_keep_paragraph_order() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(
        &mut reader,
        "en",
        "The dog sees the cat. The cat sees the dog.",
    )
    .expect("both complete sentences lower");

    assert_eq!(lowered.sentences.len(), 2);
    assert_eq!(lowered.sentences[0].clause.subject.key, [word("hdiis")]);
    assert_eq!(lowered.sentences[1].clause.subject.key, [word("kwon")]);
    assert_eq!(pyac::decode_pack(&lowered.bytes).unwrap().codelets.len(), 2);
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn hyphenated_compound_resolves_as_one_exact_phrase() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(&mut reader, "en", "The computer-address sees the cat.")
        .expect("hyphenated compound resolves as an exact phrase");
    let subject = &lowered.sentences[0].clause.subject;
    assert_eq!(subject.surface, "computer address");
    assert_eq!(subject.key, [word("kyut"), word("hdiis")]);
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn perlative_oblique_keeps_the_in_relation_in_its_pyac_case() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(&mut reader, "en", "The dog sees the cat in the house.")
        .expect("the perlative phrase lowers as a grammatical field");

    let clause = &lowered.sentences[0].clause;
    assert_eq!(clause.obliques.len(), 1);
    assert_eq!(clause.obliques[0].phrase.surface, "house");
    assert_eq!(clause.obliques[0].phrase.key, [word("hyac")]);
    assert_eq!(clause.obliques[0].case_word, 0x495f);

    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    let flat_words = pack
        .codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied().map(u32::from))
        .collect::<Vec<_>>();
    let (decoded, _) = pyac_vliw_core::decode_sentence(&flat_words, pack.codelets.len(), 0)
        .expect("the oblique sentence decodes");
    assert_eq!(
        decoded
            .fields()
            .iter()
            .map(|field| field.case)
            .collect::<Vec<_>>(),
        [u32::from(word("na")), u32::from(word("ka")), 0x495f,]
    );
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn multiple_obliques_preserve_their_distinct_case_relations() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(
        &mut reader,
        "en",
        "The dog sleeps in the house with the cat.",
    )
    .expect("intransitive clauses can carry multiple case-marked phrases");

    let clause = &lowered.sentences[0].clause;
    assert!(clause.object.is_none());
    assert_eq!(
        clause
            .obliques
            .iter()
            .map(|oblique| oblique.case_word)
            .collect::<Vec<_>>(),
        [0x495f, 0x490f],
        "in/on/under use the shared perlative identity; with is comitative"
    );
    assert_eq!(clause.obliques[0].phrase.surface, "house");
    assert_eq!(clause.obliques[1].phrase.surface, "cat");

    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    let flat_words = pack
        .codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied().map(u32::from))
        .collect::<Vec<_>>();
    let (decoded, _) = pyac_vliw_core::decode_sentence(&flat_words, pack.codelets.len(), 0)
        .expect("the two-oblique sentence decodes");
    assert_eq!(
        decoded
            .fields()
            .iter()
            .map(|field| field.case)
            .collect::<Vec<_>>(),
        [u32::from(word("na")), 0x495f, 0x490f]
    );
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn coordinated_noun_phrase_uses_the_conjunction_word_inside_its_case_field() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(&mut reader, "en", "The dog and the cat see the house.")
        .expect("a coordinated noun phrase lowers as one grammatical role");

    let subject = &lowered.sentences[0].clause.subject;
    assert_eq!(subject.key, [word("hdiis")]);
    assert_eq!(subject.conjunction_word, Some(word("wa")));
    assert_eq!(
        subject.conjunct_key.as_deref(),
        Some([word("kwon")].as_slice())
    );

    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    let flat_words = pack
        .codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied().map(u32::from))
        .collect::<Vec<_>>();
    let (decoded, _) = pyac_vliw_core::decode_sentence(&flat_words, pack.codelets.len(), 0)
        .expect("the coordinated sentence decodes");
    let subject_field = decoded.field(u32::from(word("na"))).expect("subject field");
    assert_eq!(subject_field.length, 3);
    assert_eq!(
        &flat_words[subject_field.start + 1..subject_field.start + subject_field.length + 1],
        &[
            u32::from(word("hdiis")),
            u32::from(word("wa")),
            u32::from(word("kwon")),
        ],
        "the conjunction remains inside the nominative phrase"
    );
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn shared_head_relative_clause_lowers_inside_the_noun_phrase_field() {
    let (directory, mut reader) = reader();
    let lowered = lower_english_paragraph(&mut reader, "en", "The dog that sees the cat sleeps.")
        .expect("a subject relative clause can omit its shared head");

    let clause = &lowered.sentences[0].clause;
    assert_eq!(clause.subject.key, [word("hdiis")]);
    let relative = clause
        .subject
        .relative_clause
        .as_deref()
        .expect("relative clause attaches to the shared noun head");
    assert_eq!(relative.verb.key, [word("tyac")]);
    assert_eq!(
        relative.object.as_ref().map(|phrase| phrase.key.as_slice()),
        Some([word("kwon")].as_slice())
    );
    assert_eq!(clause.verb.key, [word("cwas")]);

    let pack = pyac::decode_pack(&lowered.bytes).expect("canonical Pyac pack");
    let flat_words = pack
        .codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied().map(u32::from))
        .collect::<Vec<_>>();
    let (decoded, _) = pyac_vliw_core::decode_sentence(&flat_words, pack.codelets.len(), 0)
        .expect("the relative clause decodes as part of the subject field");
    let subject_field = decoded.field(u32::from(word("na"))).expect("subject field");
    assert_eq!(subject_field.length, 7);
    let subject_words = &flat_words[subject_field.start + 1..subject_field.start + 8];
    assert_eq!(subject_words[0], u32::from(word("hdiis")));
    assert_eq!(subject_words[1], u32::from(word("la")));
    assert_eq!(subject_words[6], u32::from(word("ko")));
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn decomposed_unicode_is_normalized_without_losing_source_offsets() {
    let (directory, mut reader) = reader();
    let source = "The cafe\u{301} sees the cat.";
    let lowered = lower_english_paragraph(&mut reader, "en", source)
        .expect("decomposed accent normalizes to the authored surface");
    let subject = &lowered.sentences[0].clause.subject;
    assert_eq!(subject.surface, "café");
    assert_eq!(&source[subject.source_span.clone()], "The cafe\u{301}");
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn unresolved_required_word_withholds_the_whole_sentence() {
    let (directory, mut reader) = reader();
    let result = lower_english_paragraph(&mut reader, "en", "The dog eats the cat.");
    match result {
        Err(LoweringError::UnresolvedSentence { forms, .. }) => assert!(
            forms
                .iter()
                .any(|form| { form.surface == "eats" && form.status == FormStatus::Unknown })
        ),
        result => panic!("unknown required verb must withhold the sentence: {result:?}"),
    }
    fs::remove_dir_all(directory).expect("remove fixture directory");
}

#[test]
fn ambiguous_required_form_reports_every_candidate_key() {
    let mut entries = vec![
        entry("hdiis", "dog", 'n'),
        entry("tyac", "sees", 'v'),
        entry("kwon", "cat", 'n'),
    ];
    entries.push(entry("hxut", "sees", 'v'));
    let (directory, mut reader) = reader_with_entries(entries);
    let result = lower_english_paragraph(&mut reader, "en", "The dog sees the cat.");
    match result {
        Err(LoweringError::UnresolvedSentence { forms, .. }) => assert!(forms.iter().any(|form| {
            form.surface == "sees"
                && form.status == FormStatus::Ambiguous
                && form.candidate_keys.len() == 2
        })),
        result => panic!("ambiguous verb must withhold the sentence: {result:?}"),
    }
    fs::remove_dir_all(directory).expect("remove fixture directory");
}
