//! Digest-bound lookup data stored beside, rather than inside, a dictionary volume.

#[path = "index_pack/encode.rs"]
mod encode;
#[path = "index_pack/path.rs"]
mod path;
#[path = "index_pack/read.rs"]
mod read;

use std::ops::Range;

use super::reader::DictionaryReadError;

pub(super) use encode::encode_index_pack;
pub(super) use path::load_or_rebuild;

/// Companion path used by `DictionaryFileReader::open_with_index`.
pub fn companion_index_path(volume_path: &std::path::Path) -> std::path::PathBuf {
    path::sidecar_path(volume_path)
}

#[derive(Default)]
pub(super) struct SidecarIndex {
    pub(super) digest: String,
    pub(super) canonical: Vec<(Vec<u16>, u32)>,
    pub(super) surfaces: Vec<SurfaceRecord>,
    pub(super) sources: Vec<SourceRecord>,
    pub(super) operations: Vec<OperationRecord>,
}

pub(super) struct SurfaceRecord {
    pub(super) surface: Vec<u16>,
    pub(super) language: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct SourceRecord {
    pub(super) identifier: String,
    pub(super) dataset: String,
    pub(super) release: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct OperationRecord {
    pub(super) signature: Vec<u16>,
    pub(super) keys: Vec<Vec<u16>>,
}

impl SidecarIndex {
    pub(super) fn canonical_range(&self, key: &[u16], entries_end: u32) -> Option<Range<u32>> {
        let position = self
            .canonical
            .binary_search_by(|row| row.0.as_slice().cmp(key))
            .ok()?;
        let start = self.canonical[position].1;
        let end = self
            .canonical
            .get(position + 1)
            .map_or(entries_end, |row| row.1);
        Some(start..end)
    }

    pub(super) fn canonical_keys(&self) -> Vec<Vec<u16>> {
        self.canonical.iter().map(|row| row.0.clone()).collect()
    }

    pub(super) fn canonical_rows(&self) -> Vec<(Vec<u16>, u32)> {
        self.canonical.clone()
    }

    pub(super) fn surface_keys(&self, language: &str, surface: &str) -> Option<&[Vec<u16>]> {
        let form: Vec<u16> = surface.encode_utf16().collect();
        self.surfaces
            .binary_search_by(|row| {
                row.surface
                    .cmp(&form)
                    .then_with(|| row.language.as_str().cmp(language))
            })
            .ok()
            .map(|position| self.surfaces[position].keys.as_slice())
    }

    pub(super) fn source_keys(
        &self,
        dataset: &str,
        release: &str,
        identifier: &str,
    ) -> Option<&[Vec<u16>]> {
        self.sources
            .binary_search_by(|row| {
                (
                    row.identifier.as_str(),
                    row.dataset.as_str(),
                    row.release.as_str(),
                )
                    .cmp(&(identifier, dataset, release))
            })
            .ok()
            .map(|position| self.sources[position].keys.as_slice())
    }

    pub(super) fn operation_keys(&self, signature: &[u16]) -> Option<&[Vec<u16>]> {
        self.operations
            .binary_search_by(|row| row.signature.as_slice().cmp(signature))
            .ok()
            .map(|position| self.operations[position].keys.as_slice())
    }

    pub(super) fn offsets_for_keys(
        &self,
        keys: &[Vec<u16>],
    ) -> Result<Vec<u32>, DictionaryReadError> {
        keys.iter()
            .map(|key| {
                self.canonical
                    .binary_search_by(|row| row.0.cmp(key))
                    .ok()
                    .map(|position| self.canonical[position].1)
                    .ok_or(DictionaryReadError::InvalidRecord(
                        "sidecar posting names an unknown canonical key",
                    ))
            })
            .collect()
    }
}

pub(super) use read::decode_index_pack;
