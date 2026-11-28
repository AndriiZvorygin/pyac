//! The Pyac renderer gate: `decode_pyac_source` re-encodes to the published codelets.
//!
//! Each rendered line is a record (`wo <key> na <value><case> … hwus li`). This
//! encodes every line with the ported tablet parser and compares the flattened
//! codelets to the entry's published codelets, entry by entry.
//!
//! It is the gate that distinguishes the glyph form from English-with-`zi`-frames:
//! the glyph form starts with `wo`, never `su name`.

use super::fixtures;

use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_sentence};

#[test]
fn rendering_as_pyac_and_re_encoding_reproduces_the_published_codelets() {
    let (Some(model), Some(path)) = (fixtures::volume(), fixtures::reference_volume()) else {
        return;
    };
    let mut reader =
        pyac::dictionary::DictionaryFileReader::open(std::fs::File::open(path).expect("open"))
            .expect("read volume");
    // Read the entry bodies forward, in index order. `read_entry(key)` searches the
    // index for every key, and the walk is already ordered.
    let rows = reader
        .canonical_keys_with_offsets()
        .expect("canonical index with offsets");
    let entries_end = reader
        .section_range("entries")
        .expect("entries section")
        .end;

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

    // Every line belongs to an entry, in order; walk entries and their line counts.
    let mut lines = text.lines();
    // The source opens with the two profile sentences (kind marker, then metadata).
    // They are structure the volume stores outside the entries section, so this gate
    // does not compare them here — `a_definition_body_renders_as_a_clause_and_re_encodes`
    // and the compile round trip cover the tree as a whole.
    lines.next().expect("the kind marker");
    lines.next().expect("the metadata record");
    let (mut checked, mut matched) = (0usize, 0usize);
    for (position, entry) in model.entries.iter().enumerate() {
        // Each entry is declared before its records: `wo <key> na hwus ksuh`.
        let declaration = lines.next().expect("an entry declaration");
        assert!(
            declaration.ends_with("hwus ksuh"),
            "an entry declaration must close with the declarative mood: {declaration}"
        );
        let signatures: usize = entry
            .operation_signatures
            .iter()
            .map(|signature| 1 + signature.arguments.len() + signature.results.len())
            .sum();
        let count = entry.lexical_forms.len()
            + entry.source_links.len()
            + entry.source_glosses.len()
            + entry.component_keys.len()
            + entry.task_keys.len()
            + entry.references.len()
            + signatures;
        if count == 0 {
            continue;
        }
        let mut produced: Vec<u32> = Vec::new();
        for _ in 0..count {
            let line = lines.next().expect("a rendered line");
            let mut codelets = [[0u32; CODELET_WIDTH]; 128];
            let filled = encode_sentence(line, &mut codelets).expect("line parses");
            produced.extend(codelets[..filled].iter().flatten().copied());
        }
        let next = rows
            .get(position + 1)
            .map_or(entries_end, |(_, start)| *start);
        let published: Vec<u32> = reader
            .entry_codelets_at(rows[position].1, next)
            .expect("entry")
            .iter()
            .flatten()
            .map(|word| *word as u32)
            .collect();
        checked += 1;
        if produced == published {
            matched += 1;
        }
    }

    assert!(checked > 60_000, "checked only {checked} entries");
    // Exact, not 99.9%. The floor was 99.9% while the renderer could silently drop
    // a record sort it had no branch for — and it did: definitions were missing
    // entirely, invisible because the published volume carries none. A gate that
    // tolerates a thousandth of the volume failing is the gate that hid that.
    assert_eq!(
        matched, checked,
        "pyac render reproduced {matched} of {checked} entries; every entry must re-encode"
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
