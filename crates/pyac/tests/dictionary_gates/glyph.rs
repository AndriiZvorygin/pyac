//! The Pyac renderer gate: `decode_linguisticCommunicationProcess_informationSource` preserves the decoded entry model.
//!
//! The test parses the complete rendering and compares every entry and record
//! with the decoded volume. The next gate compares the rebuilt volume bytes.

use super::fixtures;
use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_sentence};

#[test]
fn rendering_and_parsing_reproduces_every_entry() {
    let Some(model) = fixtures::volume() else {
        return;
    };
    let text = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(model).expect("render pyac");

    assert!(
        text.lines()
            .nth(2)
            .is_some_and(|line| line.ends_with("tlat kwon ksuh")),
        "the first entry starts with its dictionary-entry declaration"
    );
    assert!(text.contains("zi.kyit."), "text values must be zi frames");

    let reparsed = pyac::dictionary::glyph_informationSource_parser(&text).expect("parse every glyph line");
    assert_eq!(
        reparsed, *model,
        "every rendered entry and record must survive glyph parsing"
    );
}

#[test]
fn compact_semantic_rows_round_trip_verbatim() {
    let ca = pyac_vliw_core::word_code::encode("ca").expect("encode Pyac form key");
    let source = format!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n\
         lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.fr.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n\
         ca na tlat kwon ksuh\n\
         zi.kyit.fr.kyit.zi byah zi.kyit.hello.kyit.zi ka ryan li\n\
         ve 1 {ca} ka tlat hfam li\n\
         prah\n"
    );

    let volume = pyac::dictionary::glyph_informationSource_parser(&source).expect("parse compact source");
    let rendered = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&volume).expect("render compact source");
    assert_eq!(
        rendered, source,
        "the renderer must preserve every authored row"
    );

    let rebuilt = pyac::dictionary::encode_dictionary(&volume).expect("compile compact source");
    let decoded = pyac::dictionary::read_dictionary(std::io::Cursor::new(rebuilt))
        .expect("read the compiled v9 volume");
    assert_eq!(
        pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&decoded).expect("render decoded volume"),
        source,
        "the compiled volume must retain the authored predicates and row sentences"
    );
}

/// **unique-translation**, the `nwuk ryan` predicate: the disambiguating English handle.
///
/// A plain `ryan` surface can be shared by many keys, so the dictionary needs a row
/// whose predicate is the compound `nwuk ryan` and whose surface resolves back to this
/// key alone. This gate pins the whole loop for that row: it must parse into
/// `unique_forms`, render back to the same text, and survive compile/read unchanged.
#[test]
fn the_unique_translation_row_round_trips_verbatim() {
    let source = concat!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n",
        "lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.en.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n",
        "ca na tlat kwon ksuh\n",
        "zi.kyit.en.kyit.zi byah zi.kyit.immune.kyit.zi ka ryan li\n",
        "zi.kyit.en.kyit.zi byah zi.kyit.immune to a particular infection.kyit.zi ka nwuk ryan li\n",
        "prah\n",
    );

    let volume = pyac::dictionary::glyph_informationSource_parser(source).expect("parse unique-translation");
    assert_eq!(
        volume.entries.len(),
        1,
        "the source declares exactly one entry"
    );
    let entry = &volume.entries[0];
    assert_eq!(
        entry.translation.len(),
        1,
        "the plain `ryan` row is a lexical form"
    );
    assert_eq!(
        entry.unique_translation.len(),
        1,
        "the `nwuk ryan` row is a unique form"
    );
    assert_eq!(entry.unique_translation[0].language, "en");
    assert_eq!(
        entry.unique_translation[0].surface,
        "immune to a particular infection"
    );

    let rendered = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&volume).expect("render unique-translation");
    assert_eq!(
        rendered, source,
        "the renderer must preserve the `nwuk ryan` row verbatim"
    );

    let rebuilt = pyac::dictionary::encode_dictionary(&volume).expect("compile unique-translation");
    let decoded = pyac::dictionary::read_dictionary(std::io::Cursor::new(rebuilt))
        .expect("read the compiled v9 volume");
    assert_eq!(
        pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&decoded).expect("render decoded volume"),
        source,
        "the compiled volume must retain the `nwuk ryan` predicate and row"
    );
}

#[test]
fn word_and_grammatical_forms_are_reciprocal_pyac_links() {
    use pyac::dictionary::{DictionaryEntry, DictionaryIndex};

    let hnuc = pyac_vliw_core::word_code::encode("hnuc").expect("encode number concept");
    let do_word = pyac_vliw_core::word_code::encode("do").expect("encode grammar word");
    let source = format!(
        concat!(
            "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n",
            "lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.en.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n",
            "wo do na tlat kwon ksuh\n",
            "ve 1 {hnuc} ka tlat hfam li\n",
            "hnuc na tlat kwon ksuh\n",
            "wo do ka hgaf hfam li\n",
            "prah\n",
        ),
        hnuc = hnuc,
    );
    let parsed = pyac::dictionary::glyph_informationSource_parser(&source)
        .expect("word and grammatical-form links use accusative targets");
    assert_eq!(parsed.entries[0].word_form, vec![vec![hnuc]]);
    assert_eq!(parsed.entries[1].grammatical_form, vec![do_word]);
    let rendered = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&parsed).expect("render both forms");
    assert!(rendered.contains(&format!("ve 1 {hnuc} ka tlat hfam li")));
    assert!(rendered.contains("wo do ka hgaf hfam li"));

    let rebuilt = pyac::dictionary::encode_dictionary(&parsed).expect("compile both form links");
    let decoded = pyac::dictionary::read_dictionary(std::io::Cursor::new(rebuilt))
        .expect("decode both form links");
    assert_eq!(decoded.entries[0].word_form, vec![vec![hnuc]]);
    assert_eq!(decoded.entries[1].grammatical_form, vec![do_word]);
    let decoded_source = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&decoded).expect("render decoded");
    assert!(decoded_source.contains(&format!("ve 1 {hnuc} ka tlat hfam li")));
    assert!(decoded_source.contains("wo do ka hgaf hfam li"));

    let indexed_entries = decoded
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| DictionaryEntry {
            identifier: entry.identifier.clone(),
            codelet_start: index as u32,
            codelet_count: 1,
            translation: entry.translation.clone(),
            word_form: entry.word_form.clone(),
            source_links: entry.source_links.clone(),
            grammatical_form: entry.grammatical_form.clone(),
            task_keys: Vec::new(),
            reference: Vec::new(),
            operation_signatures: Vec::new(),
        })
        .collect();
    let index = DictionaryIndex::new(decoded.entries.len(), indexed_entries)
        .expect("index both directions of the form relation");
    let do_hits = index
        .by_surface("pyac", "do")
        .map(|entry| entry.identifier.as_slice())
        .collect::<Vec<_>>();
    assert!(do_hits.iter().any(|key| *key == [do_word]));
    assert!(do_hits.iter().any(|key| *key == [hnuc]));
    let hnuc_hits = index
        .by_surface("pyac", "hnuc")
        .map(|entry| entry.identifier.as_slice())
        .collect::<Vec<_>>();
    assert!(hnuc_hits.iter().any(|key| *key == [hnuc]));
    assert!(hnuc_hits.iter().any(|key| *key == [do_word]));
}

#[test]
fn runtime_grammar_words_have_reciprocal_lexical_root_links() {
    let Some(volume) = fixtures::volume() else {
        return;
    };

    // Every sentence case, mood, clause marker, and runtime type/structure
    // marker has a lexical root. Source-gloss positions use Sequence-way
    // `pwoh`; quantity cases and context have their own lexical roots.
    let pairs = [
        ("na", "hnak"),
        ("ka", "hkak"),
        ("ta", "htak"),
        ("wu", "hwik"),
        ("ti", "hnik"),
        ("ma", "htac"),
        ("yi", "htik"),
        ("yu", "hyak"),
        ("mwah", "hmak"),
        ("pwah", "hpak"),
        ("swih", "swik"),
        ("da", "hpin"),
        ("te", "hwin"),
        ("ga", "hnac"),
        ("so", "hsuk"),
        ("pwih", "hpik"),
        ("twah", "hlak"),
        ("twih", "hlik"),
        ("lwoh", "kwek"),
        ("tloh", "tlik"),
        ("lwih", "twak"),
        ("lwah", "lwak"),
        ("sweh", "bwik"),
        ("bveh", "bvik"),
        ("tsiih", "tsef"),
        ("myah", "htuk"),
        ("srah", "twik"),
        ("tweh", "twik"),
        ("txih", "twek"),
        ("kxeh", "kxak"),
        ("sai", "swaf"),
        ("nwah", "tcik"),
        ("twoh", "kwik"),
        ("dzeh", "bwit hkuc"),
        ("kwuh", "ksan hteut"),
        ("pwuh", "nwun"),
        ("fyuh", "klok hxit"),
        ("kfuh", "rwoc rwuc"),
        ("jlah", "hsuk"),
        ("pwoh", "kwek"),
        ("fwuh", "syat"),
        ("pweh", "hcos"),
        ("dwoh", "dlain gjat"),
        ("bweh", "myoc hdun"),
        ("li", "hyit"),
        ("tu", "htim"),
        ("cu", "hcut"),
        ("si", "hsit"),
        ("ri", "hyut"),
        ("di", "htam"),
        ("ksuh", "ksim"),
        ("prah", "tyaf"),
        ("la", "hyan"),
        ("ko", "hkuk"),
        ("do", "hnuc"),
        ("fe", "hwit"),
        ("no", "htut"),
        ("wa", "hwan"),
        ("ba", "hnam"),
        ("gi", "hnim"),
        ("ve", "dlek"),
        ("zi", "kyit"),
        ("wo", "tlat"),
        ("bluh", "bluin"),
        ("po", "pluc"),
        ("pu", "hpac"),
        ("tl6h", "tlom"),
        ("fyih", "hlin"),
        ("tc6h", "tyus"),
        ("tsah", "hmat"),
    ];
    assert_eq!(
        pairs.len(),
        70,
        "keep the grammar vocabulary inventory explicit"
    );

    for (grammar, root_spelling) in pairs {
        let grammar = pyac_vliw_core::word_code::encode(grammar)
            .unwrap_or_else(|error| panic!("encode grammar word: {error:?}"));
        let root = root_spelling
            .split_whitespace()
            .map(|word| {
                pyac_vliw_core::word_code::encode(word).unwrap_or_else(|error| {
                    panic!("encode lexical root {root_spelling:?}: {error:?}")
                })
            })
            .collect::<Vec<_>>();
        let grammar_entry = volume
            .entries
            .iter()
            .find(|entry| entry.identifier == [grammar])
            .unwrap_or_else(|| panic!("missing grammar entry {grammar:#06x}"));
        assert!(
            grammar_entry.word_form.contains(&root),
            "grammar entry {grammar:#06x} lacks its tlat hfam link to {root_spelling}"
        );
        let root_entry = volume
            .entries
            .iter()
            .find(|entry| entry.identifier == root)
            .unwrap_or_else(|| panic!("missing lexical root {root_spelling}"));
        assert!(
            root_entry.grammatical_form.contains(&grammar),
            "lexical root {root_spelling} lacks its hgaf hfam link to {grammar:#06x}"
        );
    }
}

#[test]
fn every_marked_grammar_atom_has_a_reciprocal_root_link() {
    let Some(volume) = fixtures::volume() else {
        return;
    };
    let grammar_entries = volume
        .entries
        .iter()
        .filter(|entry| {
            entry
                .translation
                .iter()
                .any(|form| form.language == "en" && form.surface.ends_with('_'))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        grammar_entries.len(),
        502,
        "update the grammar atom inventory"
    );

    for grammar in grammar_entries {
        let [grammar_word] = grammar.identifier.as_slice() else {
            panic!("grammar atom keys must be one Pyac word: {:?}", grammar.identifier);
        };
        assert!(
            !grammar.word_form.is_empty(),
            "grammar atom {:?} has no tlat hfam root link",
            grammar.identifier
        );
        for root_key in &grammar.word_form {
            let root = volume
                .entries
                .iter()
                .find(|entry| entry.identifier == *root_key)
                .unwrap_or_else(|| {
                    panic!(
                        "grammar atom {:?} targets missing root {root_key:?}",
                        grammar.identifier
                    )
                });
            assert!(
                root.grammatical_form.contains(grammar_word),
                "root {root_key:?} lacks its hgaf hfam link back to {:?}",
                grammar.identifier
            );
        }
    }
}

#[test]
fn glyph_source_rejects_prior_profile_versions() {
    let ca = pyac_vliw_core::word_code::encode("ca").expect("encode Pyac form key");
    let source = format!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n\
         lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.pyac.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/7.kyit.zi mwah hwus li\n\
         ca na tlat kwon ksuh\n\
         ve 1 {ca} ka tlat hfam li\n\
         prah\n"
    );
    assert!(
        pyac::dictionary::glyph_informationSource_parser(&source).is_err(),
        "source from a prior profile version must be rejected"
    );
}

#[test]
fn translation_surface_uses_accusative_value_case() {
    let source = concat!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n",
        "lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.en.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n",
        "ca na tlat kwon ksuh\n",
        "zi.kyit.en.kyit.zi swih zi.kyit.hello.kyit.zi so ryan li\n",
        "prah\n",
    );
    assert!(
        pyac::dictionary::glyph_informationSource_parser(source).is_err(),
        "a translation surface is an accusative value, not a source"
    );
}

#[test]
fn a_source_gloss_atindex_must_resolve_inside_its_entry() {
    let source = concat!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n",
        "lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.en.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n",
        "ca na tlat kwon ksuh\n",
        "zi.kyit.wordnet.kyit.zi byah zi.kyit.release.kyit.zi so zi.kyit.n:1.kyit.zi ma zi.kyit.exact-sense.kyit.zi yu rwoc hl6n li\n",
        "zi.kyit.en.kyit.zi byah zi.kyit.gloss.kyit.zi ka do hyik pwoh pcat nyif li\n",
        "prah\n",
    );
    let error = pyac::dictionary::glyph_informationSource_parser(source)
        .expect_err("index one is outside the single-row source list");
    assert!(error.to_string().contains("atindex does not resolve"));
}

#[test]
fn the_retired_component_vector_row_is_rejected() {
    let source = concat!(
        "lyin kwon na zi.kyit.reference.kyit.zi ka hwus li\n",
        "lyin kwon na zi.kyit.fixture.kyit.zi ka ve 2 1 0 swih zi.kyit.en.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li\n",
        "ca na tlat kwon ksuh\n",
        "ve 1 43370 so hxik pfun li\n",
        "prah\n",
    );
    assert!(
        pyac::dictionary::glyph_informationSource_parser(source).is_err(),
        "v8 does not reconstruct component metadata from hxik pfun rows"
    );
}

/// The glyph form is a source tree: rendering it, compiling that, and rendering
/// again must reproduce both the same volume and the same text.
///
/// This is the gate that makes "glyph is the standard source form" true rather
/// than aspirational. It exercises the whole loop — `decode_linguisticCommunicationProcess_informationSource` writes the
/// text, `glyph_informationSource_parser` reads it back, `encode_dictionary` rebuilds the bytes
/// — and it is the only test that needs all three.
#[test]
fn the_glyph_source_recompiles_to_the_published_volume() {
    let (Some(model), Some(published)) = (fixtures::volume(), fixtures::published_bytes()) else {
        return;
    };

    let text = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(model).expect("render pyac");
    let reparsed = pyac::dictionary::glyph_informationSource_parser(&text).expect("parse the glyph source");
    assert_eq!(
        reparsed.entries.len(),
        model.entries.len(),
        "every entry must survive the round trip"
    );

    let rebuilt = pyac::dictionary::encode_dictionary(&reparsed).expect("encode");
    fixtures::assert_identical(&rebuilt, published, "glyph source recompiled to the volume");

    // And the text is stable, so the renderer and the parser agree on every word.
    let again = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&reparsed).expect("render again");
    assert_eq!(
        text, again,
        "rendering the recompiled volume must give the same text"
    );
}

/// A definition body is a dependent clause, and the glyph form must render it.
///
/// The published volume carries **no** definitions, so this gate could not see the
/// gap: `pyac.rs` had no `definition` branch at all, and an entry with a body
/// rendered without it. The fixture here is built the same way
/// `dictionary_source_corpus` builds one — a lowered sentence as the body — so the
/// case exists even though the shipped volume does not exercise it.
#[test]
fn a_definition_body_renders_as_a_clause_and_re_encodes() {
    use pyac::dictionary::{
        DictionaryField, DictionaryValue, DictionaryVolume, DictionaryVolumeEntry,
        encode_text_sentence,
    };

    let body = encode_text_sentence(
        &[0x2a5e],
        &[DictionaryField {
            grammatical_case: 0x245e,
            value: DictionaryValue::Text("a body".into()),
        }],
    )
    .expect("lower the body");
    let body: Vec<[u16; 16]> = body;

    let mut volume = fixtures::volume()
        .cloned()
        .unwrap_or_else(|| DictionaryVolume {
            metadata: pyac::dictionary::DictionaryMetadata {
                kind: "reference".into(),
                title: "fixture".into(),
                revision: 1,
                languages: vec!["en".into()],
                normalization_policy: "NFC".into(),
            },
            entries: Vec::new(),
        });
    volume.entries = vec![DictionaryVolumeEntry {
        identifier: vec![0x6909],
        translation: Vec::new(),
        unique_translation: Vec::new(),
        word_form: Vec::new(),
        source_links: Vec::new(),
        source_glosses: Vec::new(),
        grammatical_form: Vec::new(),
        task_keys: Vec::new(),
        reference: Vec::new(),
        operation_signatures: Vec::new(),
        definition: Some(body.clone()),
    }];

    let text = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&volume).expect("render pyac");
    // The source opens with the two profile sentences and the entry declaration, so
    // the definition's record is the fourth line.
    let line = text.lines().nth(3).expect("the definition renders a line");
    assert!(
        line.starts_with("la ") && line.contains(" ko "),
        "a definition body must render as a dependent clause, got: {line}"
    );

    let mut codelets = [[0u32; CODELET_WIDTH]; 128];
    let filled = encode_sentence(line, &mut codelets).expect("the line parses");
    // Payload only: word 0 of a codelet is its head bitmap, not a sentence word, so
    // flattening whole codelets would interleave a bitmap into the comparison.
    let payload = |run: &[[u32; CODELET_WIDTH]]| -> Vec<u32> {
        run.iter()
            .flat_map(|codelet| codelet[1..].iter().copied())
            .collect()
    };
    let produced = payload(&codelets[..filled]);
    let body_words: Vec<u32> = {
        let mut words: Vec<u32> = payload(
            &body
                .iter()
                .map(|codelet| codelet.map(u32::from))
                .collect::<Vec<_>>(),
        );
        while words.last() == Some(&0) {
            words.pop();
        }
        words
    };

    // The clause is embedded in the record's sentence, so the two codelet runs are
    // not equal: the body's own head bitmap and verb pair do not survive being
    // placed inside a larger sentence. What must survive is the body itself, in
    // order, inside the clause.
    assert!(
        produced
            .windows(body_words.len())
            .any(|run| run == body_words.as_slice()),
        "the rendered clause must contain the body's words in order"
    );
    assert!(
        produced.contains(&0x257e) && produced.contains(&0x305e),
        "the clause markers `la` and `ko` must reach the codelet"
    );
}
