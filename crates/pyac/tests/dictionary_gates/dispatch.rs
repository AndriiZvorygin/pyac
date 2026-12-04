//! Operation signatures live in one root-level glyph file per verb.

use std::collections::BTreeMap;

use pyac::dictionary::{PROFILE_SOURCE_FILE, assemble_parts};

use super::fixtures;

#[test]
fn operation_files_are_separate_and_named_for_their_signature_verb() {
    let Some(parts) = fixtures::parts() else {
        return;
    };
    let operations: Vec<_> = parts
        .files
        .iter()
        .filter(|(name, _)| name != PROFILE_SOURCE_FILE && !name.starts_with("tlut_tyas_"))
        .collect();
    assert_eq!(operations.len(), 96, "one operation file per verb");
    for (name, body) in operations {
        assert!(name.ends_with(".pya"), "{name} is glyph source");
        assert!(body.lines().count() > 0, "{name} has dispatch records");
        assert!(
            body.lines().any(|line| line.ends_with("tlat kwon ksuh")),
            "{name} starts each owner block with a dictionary-entry declaration"
        );
    }
}

#[test]
fn operation_files_reassemble_under_their_owning_entries() {
    let (Some(parts), Some(expected)) = (fixtures::parts(), fixtures::volume()) else {
        return;
    };
    let files: BTreeMap<String, String> = parts.files.iter().cloned().collect();
    let source = assemble_parts(&files).expect("the glyph parts assemble");
    let assembled = pyac::dictionary::parse_glyph_source(&source)
        .expect("dispatch lines attach to their declared entry");
    let expected_signatures: usize = expected
        .entries
        .iter()
        .map(|entry| entry.operation_signatures.len())
        .sum();
    let actual_signatures: usize = assembled
        .entries
        .iter()
        .map(|entry| entry.operation_signatures.len())
        .sum();
    assert_eq!(actual_signatures, expected_signatures);
    assert_eq!(assembled.entries.len(), expected.entries.len());
    let expected_bytes = pyac::dictionary::encode_dictionary(expected).expect("expected volume");
    let actual_bytes = pyac::dictionary::encode_dictionary(&assembled).expect("assembled volume");
    fixtures::assert_identical(
        &actual_bytes,
        &expected_bytes,
        "parts with dispatch reassembled",
    );
}

#[test]
fn every_operation_record_is_preserved() {
    let (Some(parts), Some(volume)) = (fixtures::parts(), fixtures::volume()) else {
        return;
    };
    let expected: usize = volume
        .entries
        .iter()
        .flat_map(|entry| &entry.operation_signatures)
        .map(|signature| 1 + signature.results.len())
        .sum();
    let actual: usize = parts
        .files
        .iter()
        .filter(|(name, _)| name != PROFILE_SOURCE_FILE && !name.starts_with("tlut_tyas_"))
        .map(|(_, body)| body.lines().filter(|line| !line.ends_with("ksuh")).count())
        .sum();
    assert!(
        parts
            .files
            .iter()
            .all(|(_, body)| !body.lines().any(|line| line.ends_with("so hrut li"))),
        "argument names and descriptions belong in the signature types, not hrut rows"
    );
    assert_eq!(
        actual, expected,
        "apportion lost or duplicated operation records"
    );
}

#[test]
fn every_signature_has_a_file_named_for_its_verb() {
    let (Some(parts), Some(volume)) = (fixtures::parts(), fixtures::volume()) else {
        return;
    };
    let names: std::collections::BTreeSet<&str> =
        parts.files.iter().map(|(name, _)| name.as_str()).collect();
    let expected: std::collections::BTreeSet<String> = volume
        .entries
        .iter()
        .flat_map(|entry| &entry.operation_signatures)
        .map(|signature| format!("{}.pya", spelling(&signature.verb).replace(' ', "_")))
        .collect();
    let actual: std::collections::BTreeSet<String> = names
        .into_iter()
        .filter(|name| *name != PROFILE_SOURCE_FILE && !name.starts_with("tlut_tyas_"))
        .map(str::to_owned)
        .collect();
    assert_eq!(actual, expected, "one operation file per signature verb");
    assert_eq!(actual.len(), 96);
}

fn spelling(key: &[u16]) -> String {
    key.iter()
        .map(|word| {
            let mut bytes = [0u8; 8];
            let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut bytes)
                .expect("spell key");
            std::str::from_utf8(&bytes[..length])
                .expect("word spelling is UTF-8")
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
