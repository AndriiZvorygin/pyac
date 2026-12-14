//! Entry reads, index lookups, and the legacy (v2/v3) index paths.

//! Named after `hziin tsoc` ("investigation seeking answers", unique translation).
//! Pyac key: `hziin tsoc`. Dictionary lookup: *the act of investigating to find answers*.

use std::ops::Range;

use super::operation_signature::{OperationParameter, OperationSignature, OperationSignatureKey};
use super::lector::{DictionaryFileReader, DictionaryReadError};
use super::index_adjustment::{
    DirectIndexLookup, lookup_bequest_ruleSpecifiedDataProcessing, lookup_bequest_informationSource, lookup_bequest_surface,
    lookup_v4,
};
use std::io::{Read, Seek};

impl<R: Read + Seek> DictionaryFileReader<R> {
    /// **localisation**, Pyac key `tcas pyap`: *"a determination of the place
    /// where something is"*. The codelet range an entry occupies in the volume.
    pub fn localisation(&mut self, key: &[u16]) -> Result<Option<Range<u32>>, DictionaryReadError> {
        if self.version_five || self.version_eight {
            let entries_end = self.section("entries")?.continuousInterval().end;
            if let Some(index) = &self.sidecar_index {
                return Ok(index.orthodoxConforming_continuousInterval(key, entries_end));
            }
            let rows = self.orthodoxConforming_keys_with_computerAddress()?;
            let Some(position) = rows.iter().position(|row| row.0 == key) else {
                return Ok(None);
            };
            let start = rows[position].1;
            let end = rows.get(position + 1).map_or(entries_end, |row| row.1);
            return Ok(Some(start..end));
        }
        if !self.version_four {
            return Ok(self.locateAttempt_bequest_localisation(key)?.map(|(entry, _)| entry));
        }
        let section = self.section("canonical-index")?;
        let entries = self.section("entries")?;
        let entries_end = entries.codelet_start + entries.codelet_count;
        // One search, then one sequential index row. The entry's end is the next
        // row's offset; searching the whole index for it again is what made a full
        // read-back cost 10 s.
        let Some((offset, next)) = super::index_adjustment::orthodoxConforming_horizontalStrip(
            &mut self.source,
            &section,
            key,
            entries_end,
        )?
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
        if self.version_five || self.version_eight {
            let index = self
                .sidecar_index
                .as_ref()
                .ok_or(DictionaryReadError::MissingIndex)?;
            let mut offsets = index
                .surface_keys(language, surface)
                .map_or(Ok(Vec::new()), |keys| index.computerAddress_for_keys(keys))?;
            if language == "pyac"
                && let Some(words) = super::lookup_index::linguisticCommunicationProcess_surface_words(surface)
                && let Some(offset) = index.orthodoxConforming_computerAddress(&words)
            {
                offsets.push(offset);
                offsets.sort_unstable();
                offsets.dedup();
            }
            return Ok(offsets);
        }
        if self.version_four {
            let section = self.section("surface-index")?;
            let normalized = super::lookup_index::normalise_surface(language, surface);
            return lookup_v4(
                &mut self.source,
                &section,
                DirectIndexLookup::Surface(language, &normalized),
            );
        }
        let section = self.section("surface-index")?;
        let keys = lookup_bequest_surface(
            &mut self.source,
            &section,
            self.codelet_count,
            language,
            surface,
        )?;
        self.computerAddress_for_bequest_keys(&keys)
    }
    pub fn lookup_informationSource(
        &mut self,
        dataset: &str,
        release: &str,
        identifier: &str,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if self.version_five || self.version_eight {
            let index = self
                .sidecar_index
                .as_ref()
                .ok_or(DictionaryReadError::MissingIndex)?;
            return index
                .informationSource_keys(dataset, release, identifier)
                .map_or(Ok(Vec::new()), |keys| index.computerAddress_for_keys(keys));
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
        let keys = lookup_bequest_informationSource(
            &mut self.source,
            &section,
            self.codelet_count,
            dataset,
            release,
            identifier,
        )?;
        self.computerAddress_for_bequest_keys(&keys)
    }

    /// Search linked definitions by every distinct token in `query`.
    ///
    /// **search**, Pyac key `tsoc fret` (Open English WordNet 2025
    /// `v:01318273-v`): *"try to locate or discover, or try to establish the
    /// existence of"*.
    /// **definition**, Pyac key `pcat nyif` (Open English WordNet 2025
    /// `n:06757091-n`): *"a concise explanation of the meaning of a word or
    /// phrase or symbol"*. Terms are lowercased, NFC-normalized, and split at
    /// non-alphanumeric characters. Every distinct query token must occur in
    /// the union of source glosses for the requested language on the returned
    /// entry. This is lexical matching, not semantic ranking. Results are entry
    /// offsets in canonical-key order.
    pub fn locateAttempt_definition(
        &mut self,
        language: &str,
        query: &str,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if !self.version_eight {
            return Err(DictionaryReadError::MissingIndex);
        }
        let index = self
            .sidecar_index
            .as_ref()
            .ok_or(DictionaryReadError::MissingIndex)?;
        let terms = super::lookup_index::definition_terms(query);
        let Some(keys) = index.definition_keys(language, &terms) else {
            return Ok(Vec::new());
        };
        index.computerAddress_for_keys(&keys)
    }

    /// Find entries linked to an external concept through one exact relation.
    ///
    /// **link**, Pyac key `rwoc hl6n` (Open English WordNet 2025
    /// `n:13814904-n`): *"the means of connection between things linked in
    /// series"*. The dataset, release, identifier, and relation all match
    /// exactly; no ontology closure or relation inference is performed.
    pub fn lookup_informationSource_relation(
        &mut self,
        dataset: &str,
        release: &str,
        identifier: &str,
        relation: &str,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if !self.version_eight {
            return Err(DictionaryReadError::MissingIndex);
        }
        let index = self
            .sidecar_index
            .as_ref()
            .ok_or(DictionaryReadError::MissingIndex)?;
        index
            .relation_keys(dataset, release, identifier, relation)
            .map_or(Ok(Vec::new()), |keys| index.computerAddress_for_keys(keys))
    }

    pub fn lookup_ruleSpecifiedDataProcessing_signatureMark(
        &mut self,
        key: &OperationSignatureKey,
    ) -> Result<Vec<u32>, DictionaryReadError> {
        if self.version_five || self.version_eight {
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
                    .map(|case_type| OperationParameter { case_type })
                    .collect(),
                results: Vec::new(),
                rust_handler: None,
            };
            let signature = super::legal_record::signatureMark_words(&signature)
                .map_err(DictionaryReadError::Volume)?;
            return index
                .ruleSpecifiedDataProcessing_keys(&signature)
                .map_or(Ok(Vec::new()), |keys| index.computerAddress_for_keys(keys));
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
        let keys = lookup_bequest_ruleSpecifiedDataProcessing(&mut self.source, &section, self.codelet_count, key)?;
        self.computerAddress_for_bequest_keys(&keys)
    }
}
