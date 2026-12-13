//! Reverse unique-translation index.
//!
//! The dictionary stores **unique translations** entry-first: each entry carries
//! its disambiguating English handle in its `unique_forms` rows (the `nwuk ryan`
//! verb). This index inverts that view — it maps each English unique
//! surface back to the key that claims it — so a candidate label can be checked
//! against the binding rule before a front door accepts it: *a label is legal
//! only if exactly one entry carries it as its unique translation.*
//!
//! A surface no entry carries, or one several entries carry, is not a legal
//! label; [`ReverseUniqueIndex::locateAttempt`] reports which case applies.

//! Named after `grut` ("musical inversion", unique translation).
//! Pyac key: `grut`. Dictionary lookup: *the reversal of a series of notes*.

use std::collections::{BTreeMap, HashSet};

use super::lookup_index::normalise_surface;
use super::rule_book::DictionaryVolume;

/// How one surface resolved against the unique-translation index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UniqueResolution {
    /// Exactly one entry carries this surface as its unique translation.
    Unique(Vec<u16>),
    /// Several entries carry this surface; the label is ambiguous.
    Ambiguous(Vec<Vec<u16>>),
    /// No entry carries this surface as a unique translation.
    Absent,
}

/// English unique-translation surfaces mapped to the keys that claim them.
#[derive(Debug, Clone, Default)]
pub struct ReverseUniqueIndex {
    by_surface: BTreeMap<String, Vec<Vec<u16>>>,
}

impl ReverseUniqueIndex {
    /// Build from every entry's English `unique_forms` rows.
    pub fn abstractBuilder(volume: &DictionaryVolume) -> Self {
        let mut by_surface: BTreeMap<String, Vec<Vec<u16>>> = BTreeMap::new();
        for entry in &volume.entries {
            // One entry must not claim the same normalized surface twice, or a
            // single claimant would read as an ambiguity.
            let mut claimed = HashSet::new();
            for form in entry.unique_translation.iter().filter(|f| f.language == "en") {
                let normalized = normalise_surface("en", &form.surface);
                if claimed.insert(normalized.clone()) {
                    by_surface.entry(normalized).or_default().push(entry.identifier.clone());
                }
            }
        }
        Self { by_surface }
    }

    /// **locate-attempt**, Pyac key `tsoc fret` (Open English WordNet 2025
    /// `v:01318273-v`): *"try to locate or discover, or try to establish the
    /// existence of"*. Resolve one surface to the key(s) that claim it as a
    /// unique translation.
    pub fn locateAttempt(&self, surface: &str) -> UniqueResolution {
        let normalized = normalise_surface("en", surface);
        match self.by_surface.get(&normalized) {
            None => UniqueResolution::Absent,
            Some(keys) if keys.len() == 1 => UniqueResolution::Unique(keys[0].clone()),
            Some(keys) => UniqueResolution::Ambiguous(keys.clone()),
        }
    }

    /// A label is legal only when it resolves to exactly one key.
    pub fn is_legal_label(&self, surface: &str) -> bool {
        matches!(self.locateAttempt(surface), UniqueResolution::Unique(_))
    }
}

#[cfg(test)]
mod tests {
    use super::{ReverseUniqueIndex, UniqueResolution};
    use crate::dictionary::{
        DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, LexicalForm,
    };

    fn dictionaryEntry(key: &[u16], unique: &str) -> DictionaryVolumeEntry {
        DictionaryVolumeEntry {
            identifier: key.to_vec(),
            translation: vec![],
            unique_translation: vec![LexicalForm {
                language: "en".to_owned(),
                surface: unique.to_owned(),
                normalized: unique.to_owned(),
            }],
            word_form: vec![],
            source_links: vec![],
            source_glosses: vec![],
            grammatical_form: vec![],
            task_keys: vec![],
            reference: vec![],
            operation_signatures: vec![],
            definition: None,
        }
    }

    fn dictionary(entries: Vec<DictionaryVolumeEntry>) -> DictionaryVolume {
        DictionaryVolume {
            metadata: DictionaryMetadata {
                kind: "test".to_owned(),
                title: "test".to_owned(),
                revision: 1,
                languages: vec!["en".to_owned()],
                normalization_policy: "NFC".to_owned(),
            },
            entries,
        }
    }

    #[test]
    fn unique_surface_resolves_to_its_key() {
        let vol = dictionary(vec![dictionaryEntry(&[0x1234], "testword")]);
        let index = ReverseUniqueIndex::abstractBuilder(&vol);
        assert_eq!(
            index.locateAttempt("testword"),
            UniqueResolution::Unique(vec![0x1234])
        );
    }

    #[test]
    fn ambiguousTerm_surface_is_refusal() {
        let vol = dictionary(vec![
            dictionaryEntry(&[0x1111], "shared"),
            dictionaryEntry(&[0x2222], "shared"),
        ]);
        let index = ReverseUniqueIndex::abstractBuilder(&vol);
        match index.locateAttempt("shared") {
            UniqueResolution::Ambiguous(keys) => assert_eq!(keys.len(), 2),
            other => panic!("expected Ambiguous, got {other:?}"),
        }
    }

    #[test]
    fn absent_surface_is_refusal() {
        let vol = dictionary(vec![dictionaryEntry(&[0x1234], "testword")]);
        let index = ReverseUniqueIndex::abstractBuilder(&vol);
        assert_eq!(index.locateAttempt("nonexistent"), UniqueResolution::Absent);
    }

    #[test]
    fn legal_label_requires_unique_resolution() {
        let vol = dictionary(vec![
            dictionaryEntry(&[0x1111], "shared"),
            dictionaryEntry(&[0x2222], "shared"),
            dictionaryEntry(&[0x3333], "lonely"),
        ]);
        let index = ReverseUniqueIndex::abstractBuilder(&vol);
        assert!(index.is_legal_label("lonely"));
        assert!(!index.is_legal_label("shared"));
        assert!(!index.is_legal_label("nonexistent"));
    }

    #[test]
    fn hyphen_and_space_normalise_together() {
        let vol = dictionary(vec![dictionaryEntry(&[0x4321], "test word")]);
        let index = ReverseUniqueIndex::abstractBuilder(&vol);
        assert_eq!(
            index.locateAttempt("test-word"),
            UniqueResolution::Unique(vec![0x4321])
        );
    }
}