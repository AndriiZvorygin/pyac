//! Operation signatures live in one root-level glyph file per verb.

use std::collections::BTreeMap;

use pyac::dictionary::{PROFILE_SOURCE_FILE, foregather_parts};

use super::fixtures;

#[test]
fn operation_files_are_separate_and_named_for_their_signature_verb() {
    let Some(parts) = fixtures::parts() else {
        return;
    };
    // Operation files that don't collide with shard prefixes are separate files.
    // Two-char-named operations are merged into their corresponding shard.
    let operations: Vec<_> = parts
        .files
        .iter()
        .filter(|(name, _)| name != PROFILE_SOURCE_FILE && !is_shard_file(name))
        .collect();
    for (name, body) in &operations {
        assert!(name.ends_with(".pya"), "{name} is glyph source");
        assert!(body.lines().count() > 0, "{name} has dispatch records");
    }
    // Verify that at least some operation files exist as separate files.
    assert!(!operations.is_empty(), "expected separate operation files");
}

#[test]
fn operation_files_reassemble_under_their_owning_entries() {
    let (Some(parts), Some(expected)) = (fixtures::parts(), fixtures::volume()) else {
        return;
    };
    let files: BTreeMap<String, String> = parts.files.iter().cloned().collect();
    let source = foregather_parts(&files).expect("the glyph parts assemble");
    let assembled = pyac::dictionary::glyph_informationSource_parser(&source)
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
    // Count operation dispatch lines across ALL files (shards may contain merged operations).
    // Operation lines end with "srim li"; vocabulary records do not.
    let actual: usize = parts
        .files
        .iter()
        .filter(|(name, _)| name != PROFILE_SOURCE_FILE)
        .map(|(_, body)| {
            body.lines()
                .filter(|line| line.trim().ends_with("srim li"))
                .count()
        })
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
    // Build expected set: separate operation files for non-shard-colliding verbs,
    // plus shard files that contain merged operations for two-char verbs.
    let mut expected: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for entry in &volume.entries {
        for signature in &entry.operation_signatures {
            let verb_spelling = spelling(&signature.verb);
            let file_name = format!("{}.pya", verb_spelling.replace(' ', "_"));
            let stem = file_name.strip_suffix(".pya").unwrap_or(&file_name);
            if stem.len() == 2 && stem.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
                // This operation is merged into a shard; the shard file should exist.
                expected.insert(stem.to_owned() + ".pya");
            } else {
                expected.insert(file_name);
            }
        }
    }
    let actual: std::collections::BTreeSet<String> = names
        .into_iter()
        .filter(|name| *name != PROFILE_SOURCE_FILE)
        .map(str::to_owned)
        .collect();
    // Every expected file should exist in actual.
    for exp in &expected {
        assert!(actual.contains(exp), "missing expected file {exp}");
    }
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

fn is_shard_file(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".pya") else {
        return false;
    };
    stem.len() == 2 && stem.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
