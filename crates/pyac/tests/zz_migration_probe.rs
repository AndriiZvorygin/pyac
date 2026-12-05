//! Throwaway probe: confirm the migration's real-data path before building it.
//! Parses the checked-in glyph source, then checks that catalog `pyacKey`
//! spellings lower to keys that actually exist in the volume.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn spelling_to_key(spelling: &str) -> Option<Vec<u16>> {
    let canonical = pyac::dictionary::canonical_pyac_spelling(spelling)?;
    canonical
        .split(' ')
        .map(pyac_vliw_core::word_code::encode)
        .collect::<Result<Vec<_>, _>>()
        .ok()
}

#[test]
fn zz_migration_probe() {
    let dictionary = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dictionary");
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dictionary).expect("read dictionary") {
        let entry = entry.expect("dir entry");
        if !entry.file_type().expect("file type").is_file() {
            continue;
        }
        let name = entry.file_name().to_str().expect("utf8").to_owned();
        if name.ends_with(".pya") {
            files.insert(name, fs::read_to_string(entry.path()).expect("read"));
        }
    }
    let source = pyac::dictionary::assemble_parts(&files).expect("assemble");
    let start = Instant::now();
    let volume = pyac::dictionary::parse_glyph_source(&source).expect("parse");
    println!(
        "entries={} source_bytes={} parse_ms={}",
        volume.entries.len(),
        source.len(),
        start.elapsed().as_millis()
    );

    let mut by_key: HashMap<&[u16], usize> = HashMap::new();
    for (i, entry) in volume.entries.iter().enumerate() {
        by_key.insert(&entry.key, i);
    }

    let mut found = 0;
    let mut missing = 0;
    for spelling in ["ba", "b6", "be", "bi", "myim", "hbit myim", "bjak hkuc", "bjan bvun"] {
        match spelling_to_key(spelling) {
            Some(key) => {
                let hit = by_key.contains_key(key.as_slice());
                if hit {
                    found += 1;
                } else {
                    missing += 1;
                }
                println!("spelling={spelling:?} found={hit}");
            }
            None => {
                missing += 1;
                println!("spelling={spelling:?} canonical=None");
            }
        }
    }
    println!("found={found} missing={missing}");
}