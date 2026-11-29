//! The Pyac renderer gate: `decode_pyac_source` preserves the decoded entry model.
//!
//! Each rendered line is a record (`wo <key> na <value><case> … hwus li`). The
//! test parses the complete rendering and compares every entry and record with
//! the decoded volume. The next gate compares the rebuilt volume bytes.
//!
//! It is the gate that distinguishes the glyph form from English-with-`zi`-frames:
//! the glyph form starts with `wo`, never `su name`.

use super::fixtures;
use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_sentence};

#[test]
fn rendering_as_pyac_and_parsing_reproduces_every_entry() {
    let Some(model) = fixtures::volume() else {
        return;
    };
    let text = pyac::dictionary::decode_pyac_source(model).expect("render pyac");

    // A glyph render must not *begin* a line with the English subject form. The
    // line start, not a substring: a surface value may contain "su ".
    for line in text.lines().take(1000) {
        assert!(
            !line.starts_with("su "),
            "pyac line starts with English subject: {line}"
        );
    }
    assert!(text.contains("zi.kyit."), "text values must be zi frames");

    let reparsed = pyac::dictionary::parse_glyph_source(&text).expect("parse every glyph line");
    assert_eq!(
        reparsed, *model,
        "every rendered entry and record must survive glyph parsing"
    );
}

/// The glyph form is a source tree: rendering it, compiling that, and rendering
/// again must reproduce both the same volume and the same text.
///
/// This is the gate that makes "glyph is the standard source form" true rather
/// than aspirational. It exercises the whole loop — `decode_pyac_source` writes the
/// text, `parse_glyph_source` reads it back, `encode_dictionary` rebuilds the bytes
/// — and it is the only test that needs all three.
#[test]
fn the_glyph_source_recompiles_to_the_published_volume() {
    let (Some(model), Some(published)) = (fixtures::volume(), fixtures::published_bytes()) else {
        return;
    };

    let text = pyac::dictionary::decode_pyac_source(model).expect("render pyac");
    let reparsed = pyac::dictionary::parse_glyph_source(&text).expect("parse the glyph source");
    assert_eq!(
        reparsed.entries.len(),
        model.entries.len(),
        "every entry must survive the round trip"
    );

    let rebuilt = pyac::dictionary::encode_dictionary(&reparsed).expect("encode");
    fixtures::assert_identical(&rebuilt, published, "glyph source recompiled to the volume");

    // And the text is stable, so the renderer and the parser agree on every word.
    let again = pyac::dictionary::decode_pyac_source(&reparsed).expect("render again");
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
        key: vec![0x6909],
        lexical_forms: Vec::new(),
        source_links: Vec::new(),
        source_glosses: Vec::new(),
        component_keys: Vec::new(),
        task_keys: Vec::new(),
        references: Vec::new(),
        operation_signatures: Vec::new(),
        definition: Some(body.clone()),
    }];

    let text = pyac::dictionary::decode_pyac_source(&volume).expect("render pyac");
    // The source opens with the two profile sentences and the entry declaration, so
    // the definition's record is the fourth line.
    let line = text.lines().nth(3).expect("the definition renders a line");
    assert!(
        line.contains(" la ") && line.contains(" ko "),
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
