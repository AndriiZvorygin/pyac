//! Digest-bound lookup **index**, Pyac key `lwat txik` (Open English WordNet
//! 2025 `n:06503777-n`), stored beside rather than inside a dictionary volume.
//! Its **computer address**, Pyac key `kyut hdiis` (Open English WordNet 2025
//! `n:06367922-n`), is the code used to locate stored information.

#[path = "index_pack/encode.rs"]
mod encode;
#[path = "index_pack/path.rs"]
mod path;
#[path = "index_pack/read.rs"]
mod read;

use std::ops::Range;
use unicode_normalization::UnicodeNormalization;

use super::reader::DictionaryReadError;

pub(super) use encode::encode_index_pack;
pub(super) use path::load_or_rebuild;

pub(super) const INDEX_SCHEMA: &str = "definition-terms-source-relations-surface-aliases/3";

/// Normalize a lexical **word form**, Pyac key `tlat hfam` (Open English
/// WordNet 2025 `n:06301417-n`), for derived lookup postings.
pub(super) fn normalize_surface(language: &str, surface: &str) -> String {
    if language == "pyac" {
        return surface
            .split_whitespace()
            .map(normalize_pyac_word)
            .collect::<Vec<_>>()
            .join(" ");
    }

    let mut normalized = String::new();
    for character in surface.nfc() {
        if character.is_whitespace() || is_hyphen_separator(character) {
            if !normalized.is_empty() && !normalized.ends_with(' ') {
                normalized.push(' ');
            }
        } else {
            normalized.push(character);
        }
    }
    if normalized.ends_with(' ') {
        normalized.pop();
    }
    normalized
}

/// Parse a **computer address**, Pyac key `kyut hdiis` (Open English WordNet 2025
/// `n:06367922-n`), as one or more HNUC word identities.
pub(super) fn pyac_surface_words(surface: &str) -> Option<Vec<u16>> {
    let words = surface
        .split_whitespace()
        .map(|word| {
            pyac_vliw_core::word_code::encode(word)
                .or_else(|_| pyac_vliw_core::word_code::encode_ipa(word))
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (!words.is_empty()).then_some(words)
}

fn normalize_pyac_word(word: &str) -> String {
    let identity = pyac_vliw_core::word_code::encode(word)
        .or_else(|_| pyac_vliw_core::word_code::encode_ipa(word));
    let Ok(identity) = identity else {
        return word.nfc().collect();
    };
    let mut reading = [0u8; 5];
    let Ok(length) = pyac_vliw_core::word_code::decode_tone_approximation(identity, &mut reading)
    else {
        return word.nfc().collect();
    };
    String::from_utf8(reading[..length].to_vec()).expect("word codec emits ASCII")
}

/// Render a canonical **word form**, Pyac key `tlat hfam` (Open English
/// WordNet 2025 `n:06301417-n`), for language-tagged surface retrieval.
pub(super) fn pyac_word_form_surface(key: &[u16]) -> Option<String> {
    let mut surface = String::new();
    for (position, word) in key.iter().enumerate() {
        let mut reading = [0u8; 5];
        let length =
            pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut reading).ok()?;
        if position > 0 {
            surface.push(' ');
        }
        surface.push_str(std::str::from_utf8(&reading[..length]).ok()?);
    }
    (!surface.is_empty()).then_some(surface)
}

fn is_hyphen_separator(character: char) -> bool {
    matches!(
        character,
        '-' | '\u{2010}'..='\u{2014}' | '\u{2212}' | '\u{fe63}' | '\u{ff0d}'
    )
}

/// Companion path used by `DictionaryFileReader::open_with_index`.
pub fn companion_index_path(volume_path: &std::path::Path) -> std::path::PathBuf {
    path::sidecar_path(volume_path)
}

#[derive(Default)]
pub(super) struct SidecarIndex {
    pub(super) digest: String,
    pub(super) schema: String,
    pub(super) canonical: Vec<(Vec<u16>, u32)>,
    pub(super) surfaces: Vec<SurfaceRecord>,
    pub(super) sources: Vec<SourceRecord>,
    pub(super) relations: Vec<RelationRecord>,
    pub(super) definition_terms: Vec<DefinitionTermRecord>,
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

pub(super) struct RelationRecord {
    pub(super) identifier: String,
    pub(super) dataset: String,
    pub(super) release: String,
    pub(super) relation: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct DefinitionTermRecord {
    pub(super) term: String,
    pub(super) language: String,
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

    pub(super) fn canonical_key_at_offset(&self, offset: u32) -> Option<&[u16]> {
        self.canonical
            .binary_search_by_key(&offset, |row| row.1)
            .ok()
            .map(|position| self.canonical[position].0.as_slice())
    }

    pub(super) fn canonical_offset(&self, key: &[u16]) -> Option<u32> {
        self.canonical
            .binary_search_by(|row| row.0.as_slice().cmp(key))
            .ok()
            .map(|position| self.canonical[position].1)
    }

    pub(super) fn surface_keys(&self, language: &str, surface: &str) -> Option<&[Vec<u16>]> {
        let normalized = normalize_surface(language, surface);
        let form: Vec<u16> = normalized.encode_utf16().collect();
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

    pub(super) fn relation_keys(
        &self,
        dataset: &str,
        release: &str,
        identifier: &str,
        relation: &str,
    ) -> Option<&[Vec<u16>]> {
        self.relations
            .binary_search_by(|row| {
                (
                    row.identifier.as_str(),
                    row.dataset.as_str(),
                    row.release.as_str(),
                    row.relation.as_str(),
                )
                    .cmp(&(identifier, dataset, release, relation))
            })
            .ok()
            .map(|position| self.relations[position].keys.as_slice())
    }

    pub(super) fn definition_keys(
        &self,
        language: &str,
        terms: &[String],
    ) -> Option<Vec<Vec<u16>>> {
        let mut matching: Option<Vec<Vec<u16>>> = None;
        for term in terms {
            let keys = self
                .definition_terms
                .binary_search_by(|row| {
                    (row.term.as_str(), row.language.as_str()).cmp(&(term.as_str(), language))
                })
                .ok()
                .map(|position| self.definition_terms[position].keys.as_slice())?;
            matching = Some(match matching {
                None => keys.to_vec(),
                Some(previous) => intersect_sorted_keys(&previous, keys),
            });
            if matching.as_ref().is_some_and(Vec::is_empty) {
                break;
            }
        }
        matching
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

/// Tokenize definition text and queries with the same deterministic rules:
/// lowercase Unicode, normalize to NFC, and split on non-alphanumeric characters.
pub(super) fn definition_terms(value: &str) -> Vec<String> {
    use unicode_normalization::UnicodeNormalization;

    let lowercase: String = value.chars().flat_map(char::to_lowercase).collect();
    let normalized: String = lowercase.nfc().collect();
    let mut terms = Vec::new();
    let mut current = String::new();
    for character in normalized.chars() {
        if character.is_alphanumeric() {
            current.push(character);
        } else if !current.is_empty() {
            terms.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        terms.push(current);
    }
    terms.sort_unstable();
    terms.dedup();
    terms
}

fn intersect_sorted_keys(left: &[Vec<u16>], right: &[Vec<u16>]) -> Vec<Vec<u16>> {
    let (mut left_index, mut right_index) = (0, 0);
    let mut intersection = Vec::new();
    while left_index < left.len() && right_index < right.len() {
        match left[left_index].cmp(&right[right_index]) {
            std::cmp::Ordering::Less => left_index += 1,
            std::cmp::Ordering::Greater => right_index += 1,
            std::cmp::Ordering::Equal => {
                intersection.push(left[left_index].clone());
                left_index += 1;
                right_index += 1;
            }
        }
    }
    intersection
}

pub(super) use read::decode_index_pack;
