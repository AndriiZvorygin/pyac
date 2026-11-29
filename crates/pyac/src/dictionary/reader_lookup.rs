//! Entry reads, index lookups, and the legacy (v2/v3) index paths.

use std::ops::Range;

use super::operation::{OperationParameter, OperationSignature, OperationSignatureKey};
use super::reader::{DictionaryFileReader, DictionaryReadError};
use super::reader_index::{
    DirectIndexLookup, lookup_legacy_operation, lookup_legacy_source, lookup_legacy_surface,
    lookup_v4,
};
use std::io::{Read, Seek};
use unicode_normalization::UnicodeNormalization;

impl<R: Read + Seek> DictionaryFileReader<R> {
    pub fn location(&mut self, key: &[u16]) -> Result<Option<Range<u32>>, DictionaryReadError> {
        if self.version_five || self.version_seven {
            let entries_end = self.section("entries")?.range().end;
            if let Some(index) = &self.sidecar_index {
                return Ok(index.canonical_range(key, entries_end));
            }
            let rows = self.canonical_keys_with_offsets()?;
            let Some(position) = rows.iter().position(|row| row.0 == key) else {
                return Ok(None);
            };
            let start = rows[position].1;
            let end = rows.get(position + 1).map_or(entries_end, |row| row.1);
            return Ok(Some(start..end));
        }
        if !self.version_four {
            return Ok(self.find_legacy_location(key)?.map(|(entry, _)| entry));
        }
        let section = self.section("canonical-index")?;
        let entries = self.section("entries")?;
        let entries_end = entries.codelet_start + entries.codelet_count;
        // One search, then one sequential index row. The entry's end is the next
        // row's offset; searching the whole index for it again is what made a full
        // read-back cost 10 s.
        let Some((offset, next)) =
            super::reader_index::canonical_row(&mut self.source, &section, key, entries_end)?
        else {
            return Ok(None);
        };
        if offset < entries.codelet_start || offset >= entries_end {
            return Err(DictionaryReadError::InvalidRecord(
                "canonical index points outside the entries section",
            ));
        }
        let next = next.min(entries_end);
        if next <= offset || next > entries_end {
            return Err(DictionaryReadError::InvalidRecord(
                "canonical index offsets are not strictly increasing within entries",
            ));
        }
        Ok(Some(offset..next))
    }
    pub fn lookup_surface(
        &mut self,
        language: &str,
        surface: &str,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if self.version_five || self.version_seven {
            let index = self
                .sidecar_index
                .as_ref()
                .ok_or(DictionaryReadError::MissingIndex)?;
            let normalized: String = surface.nfc().collect();
            return index
                .surface_keys(language, &normalized)
                .map_or(Ok(Vec::new()), |keys| index.offsets_for_keys(keys));
        }
        if self.version_four {
            let section = self.section("surface-index")?;
            let normalized: String = surface.nfc().collect();
            return lookup_v4(
                &mut self.source,
                &section,
                DirectIndexLookup::Surface(language, &normalized),
            );
        }
        let section = self.section("surface-index")?;
        let keys = lookup_legacy_surface(
            &mut self.source,
            &section,
            self.codelet_count,
            language,
            surface,
        )?;
        self.offsets_for_legacy_keys(&keys)
    }
    pub fn lookup_source(
        &mut self,
        dataset: &str,
        release: &str,
        identifier: &str,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if self.version_five || self.version_seven {
            let index = self
                .sidecar_index
                .as_ref()
                .ok_or(DictionaryReadError::MissingIndex)?;
            return index
                .source_keys(dataset, release, identifier)
                .map_or(Ok(Vec::new()), |keys| index.offsets_for_keys(keys));
        }
        if self.version_four {
            let section = self.section("source-index")?;
            return lookup_v4(
                &mut self.source,
                &section,
                DirectIndexLookup::Source(dataset, release, identifier),
            );
        }
        let section = self.section("source-index")?;
        let keys = lookup_legacy_source(
            &mut self.source,
            &section,
            self.codelet_count,
            dataset,
            release,
            identifier,
        )?;
        self.offsets_for_legacy_keys(&keys)
    }
    pub fn lookup_operation_signature(
        &mut self,
        key: &OperationSignatureKey,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if self.version_five || self.version_seven {
            let index = self
                .sidecar_index
                .as_ref()
                .ok_or(DictionaryReadError::MissingIndex)?;
            let signature = OperationSignature {
                verb: key.verb().to_vec(),
                mood: key.mood().to_vec(),
                arguments: key
                    .arguments()
                    .iter()
                    .cloned()
                    .map(|case_type| OperationParameter {
                        case_type,
                        tag_label: String::new(),
                        descriptive_specification: String::new(),
                    })
                    .collect(),
                results: Vec::new(),
            };
            let signature = super::volume_records::signature_words(&signature)
                .map_err(DictionaryReadError::Volume)?;
            return index
                .operation_keys(&signature)
                .map_or(Ok(Vec::new()), |keys| index.offsets_for_keys(keys));
        }
        if self.version_four {
            let section = self.section("operation-signature-index")?;
            return lookup_v4(
                &mut self.source,
                &section,
                DirectIndexLookup::Operation(key),
            );
        }
        let section = self.section("operation-signature-index")?;
        let keys = lookup_legacy_operation(&mut self.source, &section, self.codelet_count, key)?;
        self.offsets_for_legacy_keys(&keys)
    }
}
