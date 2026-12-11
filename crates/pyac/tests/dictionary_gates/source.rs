//! The bootstrap gate: the glyph source parts compile to the published volume.

use super::fixtures;

#[test]
fn compiling_the_parts_reproduces_the_published_volume() {
    let (Some(compiled), Some(published)) =
        (fixtures::compiled_source(), fixtures::published_bytes())
    else {
        return;
    };
    fixtures::assert_identical(compiled, published, "compile parts");
}

#[test]
fn the_authored_parts_parse_at_full_scale() {
    let Some(volume) = fixtures::volume() else {
        return;
    };
    assert!(
        volume.entries.len() > 60_000,
        "expected the whole vocabulary, parsed {} entries",
        volume.entries.len()
    );
    assert!(
        !volume.metadata.languages.is_empty(),
        "the profile must declare languages"
    );
    for entry in &volume.entries {
        assert!(!entry.identifier.is_empty(), "an entry has no key");
        assert!(
            !entry.translation.is_empty()
                || !entry.source_links.is_empty()
                || !entry.source_glosses.is_empty()
                || !entry.grammatical_form.is_empty()
                || !entry.task_keys.is_empty()
                || !entry.reference.is_empty()
                || !entry.operation_signatures.is_empty()
                || entry.definition.is_some(),
            "entry {:?} has no record beyond its declaration",
            entry.identifier
        );
    }
}

#[test]
fn compiling_the_parts_is_deterministic() {
    let Some(compiled) = fixtures::compiled_source() else {
        return;
    };
    let volume = pyac::dictionary::read_dictionary(std::io::Cursor::new(compiled.to_vec()))
        .expect("the compiled volume decodes");
    let first = pyac::dictionary::encode_dictionary(&volume).expect("the model encodes");
    let second = pyac::dictionary::encode_dictionary(&volume).expect("the model encodes again");
    assert_eq!(first, second, "compile is not deterministic");
}

#[test]
fn a_compiled_source_decodes_and_reencodes_identically() {
    let Some(compiled) = fixtures::compiled_source() else {
        return;
    };
    let volume = pyac::dictionary::read_dictionary(std::io::Cursor::new(compiled.to_vec()))
        .expect("the compiled volume decodes");
    assert!(volume.entries.len() > 60_000);
    let reencoded = pyac::dictionary::encode_dictionary(&volume).expect("the model reencodes");
    fixtures::assert_identical(&reencoded, compiled, "compile -> decode -> encode");
}
