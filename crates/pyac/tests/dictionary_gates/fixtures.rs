//! The artifacts every dictionary gate reads, derived once per test binary.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pyac::dictionary::{DictionaryParts, DictionaryVolume};

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .expect("the crate lives two levels below the workspace root")
}

pub fn source() -> Option<&'static str> {
    static SOURCE: OnceLock<Option<String>> = OnceLock::new();
    SOURCE.get_or_init(read_committed_source).as_deref()
}

fn read_committed_source() -> Option<String> {
    let directory = workspace_root().join("kwon");
    let mut files = BTreeMap::new();
    for item in std::fs::read_dir(directory).ok()? {
        let item = item.ok()?;
        if !item.file_type().ok()?.is_file() {
            continue;
        }
        let name = item.file_name().into_string().ok()?;
        if name.ends_with(".en.pya") {
            panic!("English-form dictionary source is retired: {name}");
        }
        if name.ends_with(".pya") {
            files.insert(name, std::fs::read_to_string(item.path()).ok()?);
        }
    }
    if files.is_empty() {
        return None;
    }
    Some(pyac::dictionary::foregather_parts(&files).expect("committed glyph parts must assemble"))
}

pub fn committed_parts() -> Option<&'static BTreeMap<String, String>> {
    static PARTS: OnceLock<Option<BTreeMap<String, String>>> = OnceLock::new();
    PARTS
        .get_or_init(|| {
            let directory = workspace_root().join("kwon");
            let mut files = BTreeMap::new();
            for item in std::fs::read_dir(directory).ok()? {
                let item = item.ok()?;
                if !item.file_type().ok()?.is_file() {
                    continue;
                }
                let name = item.file_name().into_string().ok()?;
                if name.ends_with(".pya") {
                    files.insert(name, std::fs::read_to_string(item.path()).ok()?);
                }
            }
            Some(files)
        })
        .as_ref()
}

pub fn volume() -> Option<&'static DictionaryVolume> {
    static VOLUME: OnceLock<Option<DictionaryVolume>> = OnceLock::new();
    VOLUME
        .get_or_init(|| {
            if let Some(path) = reference_volume() {
                if let Ok(file) = std::fs::File::open(path) {
                    if let Ok(volume) = pyac::dictionary::read_dictionary(file) {
                        return Some(volume);
                    }
                }
            }
            Some(
                pyac::dictionary::glyph_informationSource_parser(source()?)
                    .expect("committed glyph source must parse"),
            )
        })
        .as_ref()
}

pub fn compiled_source() -> Option<&'static [u8]> {
    static COMPILED: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    COMPILED
        .get_or_init(|| {
            let volume = pyac::dictionary::glyph_informationSource_parser(source()?)
                .expect("committed glyph source must parse");
            Some(
                pyac::dictionary::encode_dictionary(&volume)
                    .expect("committed glyph source must encode"),
            )
        })
        .as_deref()
}

pub fn published_bytes() -> Option<&'static [u8]> {
    static BYTES: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    BYTES
        .get_or_init(|| std::fs::read(reference_volume()?).ok())
        .as_deref()
}

pub fn reference_volume() -> Option<&'static Path> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(super::common::reference_volume).as_deref()
}

pub fn rendered_source() -> Option<&'static str> {
    static RENDERED: OnceLock<Option<String>> = OnceLock::new();
    RENDERED
        .get_or_init(|| {
            Some(
                pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(volume()?)
                    .expect("dictionary volume must render as glyph source"),
            )
        })
        .as_deref()
}

pub fn parts() -> Option<&'static DictionaryParts> {
    static PARTS: OnceLock<Option<DictionaryParts>> = OnceLock::new();
    PARTS
        .get_or_init(|| {
            let volume = volume()?;
            Some(
                pyac::dictionary::apportion_dictionary(volume)
                    .expect("a usable dictionary volume must apportion into glyph parts"),
            )
        })
        .as_ref()
}

pub fn assert_identical(actual: &[u8], expected: &[u8], what: &str) {
    if actual == expected {
        return;
    }
    let first = actual
        .iter()
        .zip(expected.iter())
        .position(|(left, right)| left != right);
    panic!(
        "{what}: expected {} bytes, got {}, first difference at {first:?}",
        expected.len(),
        actual.len()
    );
}
