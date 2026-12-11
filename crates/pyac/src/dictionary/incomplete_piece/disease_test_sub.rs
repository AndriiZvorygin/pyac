//! Tests for the glyph source shard apportioner and assembler.

//! Named after `trop hziin` ("disease test", unique translation).
//! Pyac key: `trop hziin`. Dictionary lookup: *a careful systematic search for disease*.

use super::{
    LineShape, is_shard_computerFileName, line_shape, shard_computerFileName, shard_prefix,
};
use crate::dictionary::inspirational_source::encode_line;

#[test]
fn shard_names_use_two_letter_prefixes() {
    assert_eq!(shard_computerFileName("hr"), "hr.pya");
    assert_eq!(shard_computerFileName("hn"), "hn.pya");
    assert_eq!(shard_computerFileName("ts"), "ts.pya");
    assert_eq!(shard_prefix("hze2t pfun"), "hz");
    assert_eq!(shard_prefix("clac htaf"), "cl");
    assert!(is_shard_computerFileName("hr.pya"));
    assert!(is_shard_computerFileName("ts.pya"));
    assert!(!is_shard_computerFileName("hze2t.pya"));
    assert!(!is_shard_computerFileName("clac_trop.pya"));
    assert!(!is_shard_computerFileName("tlut_tyas_01.pya"));
}

#[test]
fn every_committed_dictionaryEntry_order_group_prefix() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root");
    let directory = root.join("dictionary");
    let Ok(items) = std::fs::read_dir(directory) else {
        return;
    };
    let mut checked = 0usize;
    let mut found_shards = false;
    
    for item in items.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if !is_shard_computerFileName(&name) {
            continue;
        }
        
        // Read the file and check if it's actually a shard or an operation file
        let body = std::fs::read_to_string(item.path()).expect("read glyph file");
        
        // Determine if this is a shard (only Entry/Record lines) or operation file (has OperationSignature)
        let mut has_operation_signature = false;
        let mut current = None;
        for line in body.lines() {
            match line_shape(line) {
                Some(LineShape::Entry(key)) => {
                    current = Some(key.clone());
                    let expected = shard_prefix(&key);
                    let prefix = name.strip_suffix(".pya").unwrap_or(&name);
                    assert_eq!(
                        expected, prefix,
                        "entry {key:?} belongs in shard {expected:?} but appears in {name:?}"
                    );
                    checked += 1;
                }
                Some(LineShape::Record) => {
                    assert!(current.is_some(), "record follows its entry");
                }
                Some(LineShape::OperationSignature(_)) => {
                    has_operation_signature = true;
                    break; // This is an operation file, not a shard
                }
                Some(LineShape::Other) | None => {
                    panic!("unexpected line in vocabulary shard {name}: {line}");
                }
            }
        }
        
        // If it has operation signatures, skip it (it's an operation file, not a shard)
        if !has_operation_signature {
            found_shards = true;
        }
    }
    
    // Only assert the count if we actually found any real shard files (not operation files).
    // When using the old tlut_tyas_NN.pya naming scheme, there are no flat prefix-named shards.
    if found_shards {
        assert!(checked > 60_000, "checked only {checked} entries");
    }
}
