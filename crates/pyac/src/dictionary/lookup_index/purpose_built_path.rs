//! Named after `hcim jric` ("purpose-built path", unique translation).
//! Pyac key: `hcim jric`. Dictionary lookup: *a path constructed for a specific purpose*.

use std::fs::{self, File};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::super::decode::read_dictionary_with_computerAddress;
use super::super::lector::{DictionaryFileReader, DictionaryReadError};
use super::super::legal_record::{PROFILE_VERSION_V8, PROFILE_VERSION_V9};
use super::{INDEX_SCHEMA, SidecarIndex, decode_index_pack, encode_index_pack};

pub fn load_or_rebuild<R: std::io::Read + std::io::Seek>(
    volume_path: &Path,
    volume_bytes: &[u8],
    reader: &mut DictionaryFileReader<R>,
) -> Result<SidecarIndex, DictionaryReadError> {
    let path = sidecar_path(volume_path);
    let checksum = checksum(volume_bytes);
    if let Ok(bytes) = fs::read(&path)
        && let Ok(index) = decode_index_pack(&bytes)
        && index.digest == checksum
        && valid_for(&index, reader)
    {
        return Ok(index);
    }

    if reader.metadata_version() != PROFILE_VERSION_V8
        && reader.metadata_version() != PROFILE_VERSION_V9
    {
        return Err(DictionaryReadError::InvalidRecord(
            "sidecar indexes require a v8 volume",
        ));
    }
    let (volume, rows) = read_dictionary_with_computerAddress(Cursor::new(volume_bytes))?;
    let entries = volume.entries;
    let offsets = rows.into_iter().map(|row| row.1).collect::<Vec<_>>();
    let encoded = encode_index_pack(volume_bytes, &entries, &offsets)?;
    computerDataRecord_atomic(&path, &encoded)?;
    let rebuilt = decode_index_pack(&encoded)?;
    if !valid_for(&rebuilt, reader) {
        return Err(DictionaryReadError::InvalidRecord(
            "rebuilt sidecar does not match the volume layout",
        ));
    }
    Ok(rebuilt)
}

fn valid_for<R: std::io::Read + std::io::Seek>(
    index: &SidecarIndex,
    reader: &DictionaryFileReader<R>,
) -> bool {
    let Ok(entries) = reader.section_continuousInterval("entries") else {
        return false;
    };
    if index.schema != INDEX_SCHEMA
        || index.canonical.len() != reader.dictionaryEntry_amount()
        || index
            .canonical
            .first()
            .is_none_or(|row| row.1 != entries.start)
        || index
            .canonical
            .last()
            .is_none_or(|row| row.1 >= entries.end)
        || index
            .canonical
            .iter()
            .any(|row| row.1 < entries.start || row.1 >= entries.end)
    {
        return false;
    }
    index
        .surfaces
        .iter()
        .flat_map(|row| &row.keys)
        .chain(index.sources.iter().flat_map(|row| &row.keys))
        .chain(index.relations.iter().flat_map(|row| &row.keys))
        .chain(index.definition_terms.iter().flat_map(|row| &row.keys))
        .chain(index.operations.iter().flat_map(|row| &row.keys))
        .all(|key| {
            index
                .canonical
                .binary_search_by(|row| row.0.cmp(key))
                .is_ok()
        })
}

pub fn sidecar_path(volume_path: &Path) -> PathBuf {
    volume_path.with_extension("idx.pyac")
}

/// **checksum**, Pyac key `hnuc pfen` (Open English WordNet 2025 `n:05834416-n`):
/// *"a digit representing the sum of the digits in an instance of digital data"*.
/// The SHA-256 of the volume, written as lowercase hex so it compares as text:
/// the sidecar index records it, and a rebuild is skipped only when the stored
/// value matches the volume on disk.
fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Writes `bytes` to `path`
/// through a temporary file and a rename.
fn computerDataRecord_atomic(path: &Path, bytes: &[u8]) -> Result<(), DictionaryReadError> {
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let mut file = File::create(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)?;
    Ok(())
}
