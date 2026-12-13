//! Named after `lwat nyein` ("index provider", unique translation).
//! Pyac key: `lwat nyein`. Dictionary lookup: *something that provides an index*.

use super::operation_signature::{self, OperationPosting};
use super::{
    DictionaryEntry, DictionaryIndexError, OperationSignature, OperationSignatureKey, SourceLink,
};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone)]
struct SurfacePosting {
    entry_index: usize,
    language: String,
    normalized: String,
}

#[derive(Debug, Clone)]
struct SourcePosting {
    entry_index: usize,
    link_index: usize,
}

/// Read-only indexes over validated entry descriptors and their future VLIW ranges.
/// This index does not itself parse or load a dictionary image.
#[derive(Debug, Clone)]
pub struct DictionaryIndex {
    entries: Vec<DictionaryEntry>,
    surface_postings: Vec<SurfacePosting>,
    source_postings: Vec<SourcePosting>,
    operation_postings: Vec<OperationPosting>,
}

impl DictionaryIndex {
    pub fn new(
        pack_codelets: usize,
        mut entries: Vec<DictionaryEntry>,
    ) -> Result<Self, DictionaryIndexError> {
        for entry in &mut entries {
            for signature in &mut entry.operation_signatures {
                signature
                    .arguments
                    .sort_unstable_by(|left, right| left.case_type.cmp(&right.case_type));
            }
        }
        for entry in &entries {
            order_dictionaryEntry(entry, pack_codelets)?;
        }
        entries.sort_unstable_by(|left, right| left.identifier.cmp(&right.identifier));
        for pair in entries.windows(2) {
            if pair[0].identifier == pair[1].identifier {
                return Err(DictionaryIndexError::DuplicateKey(pair[0].identifier.clone()));
            }
        }
        let mut ranges = entries
            .iter()
            .map(|entry| {
                (
                    entry.codelet_start as usize,
                    entry.codelet_start as usize + entry.codelet_count as usize,
                    entry.identifier.as_slice(),
                )
            })
            .collect::<Vec<_>>();
        ranges.sort_unstable_by_key(|range| range.0);
        for pair in ranges.windows(2) {
            if pair[0].1 > pair[1].0 {
                return Err(DictionaryIndexError::OverlappingCodeletRanges {
                    first_key: pair[0].2.to_vec(),
                    second_key: pair[1].2.to_vec(),
                });
            }
        }
        for entry in &entries {
            for reference in &entry.reference {
                if entries
                    .binary_search_by(|candidate| candidate.identifier.cmp(reference))
                    .is_err()
                {
                    return Err(DictionaryIndexError::MissingReference {
                        key: entry.identifier.clone(),
                        reference: reference.clone(),
                    });
                }
            }
            for form in &entry.word_form {
                if form.is_empty() || super::lookup_index::linguisticCommunicationProcess_word_form_surface(form).is_none() {
                    return Err(DictionaryIndexError::InvalidWordForm {
                        key: entry.identifier.clone(),
                        form: form.clone(),
                    });
                }
            }
            for grammatical_form in &entry.grammatical_form {
                let reference = vec![*grammatical_form];
                let Ok(form_entry_index) =
                    entries.binary_search_by(|candidate| candidate.identifier.cmp(&reference))
                else {
                    return Err(DictionaryIndexError::MissingReference {
                        key: entry.identifier.clone(),
                        reference,
                    });
                };
                let form_entry = &entries[form_entry_index];
                if !form_entry.word_form.iter().any(|form| form == &entry.identifier) {
                    return Err(DictionaryIndexError::UnmirroredGrammaticalForm {
                        key: entry.identifier.clone(),
                        form: form_entry.identifier.clone(),
                    });
                }
            }
        }

        let surface_count = entries
            .iter()
            .map(|entry| {
                entry.translation.len()
                    + entry.word_form.len()
                    + entry.grammatical_form.len()
                    + 1
            })
            .sum();
        let source_count = entries.iter().map(|entry| entry.source_links.len()).sum();
        let operation_count = entries
            .iter()
            .map(|entry| entry.operation_signatures.len())
            .sum();
        let mut surface_postings = Vec::with_capacity(surface_count);
        let mut source_postings = Vec::with_capacity(source_count);
        let mut operation_postings = Vec::with_capacity(operation_count);
        for (entry_index, entry) in entries.iter().enumerate() {
            for form in &entry.translation {
                surface_postings.push(SurfacePosting {
                    entry_index,
                    language: form.language.clone(),
                    normalized: super::lookup_index::normalise_surface(&form.language, &form.surface),
                });
            }
            for word_form in &entry.word_form {
                if let Some(surface) = super::lookup_index::linguisticCommunicationProcess_word_form_surface(word_form) {
                    surface_postings.push(SurfacePosting {
                        entry_index,
                        language: "pyac".to_owned(),
                        normalized: super::lookup_index::normalise_surface("pyac", &surface),
                    });
                }
            }
            if let Some(surface) = super::lookup_index::linguisticCommunicationProcess_word_form_surface(&entry.identifier) {
                surface_postings.push(SurfacePosting {
                    entry_index,
                    language: "pyac".to_owned(),
                    normalized: super::lookup_index::normalise_surface("pyac", &surface),
                });
            }
            for grammatical_form in &entry.grammatical_form {
                if let Some(surface) =
                    super::lookup_index::linguisticCommunicationProcess_word_form_surface(&[*grammatical_form])
                {
                    surface_postings.push(SurfacePosting {
                        entry_index,
                        language: "pyac".to_owned(),
                        normalized: super::lookup_index::normalise_surface("pyac", &surface),
                    });
                }
            }
            for link_index in 0..entry.source_links.len() {
                source_postings.push(SourcePosting {
                    entry_index,
                    link_index,
                });
            }
            for signature_index in 0..entry.operation_signatures.len() {
                operation_postings.push(OperationPosting {
                    entry_index,
                    signature_index,
                });
            }
        }
        surface_postings.sort_unstable_by(|left, right| {
            (&left.language, &left.normalized, left.entry_index).cmp(&(
                &right.language,
                &right.normalized,
                right.entry_index,
            ))
        });
        surface_postings.dedup_by(|left, right| {
            left.language == right.language
                && left.normalized == right.normalized
                && left.entry_index == right.entry_index
        });
        source_postings.sort_unstable_by(|left, right| {
            let left_link = &entries[left.entry_index].source_links[left.link_index];
            let right_link = &entries[right.entry_index].source_links[right.link_index];
            (
                &left_link.dataset,
                &left_link.release,
                &left_link.identifier,
                left.entry_index,
                left.link_index,
            )
                .cmp(&(
                    &right_link.dataset,
                    &right_link.release,
                    &right_link.identifier,
                    right.entry_index,
                    right.link_index,
                ))
        });
        operation_postings.sort_unstable_by(|left, right| {
            operation_signature::compare_signatureMark(
                &entries[left.entry_index].operation_signatures[left.signature_index],
                &entries[right.entry_index].operation_signatures[right.signature_index],
            )
            .then(left.entry_index.cmp(&right.entry_index))
            .then(left.signature_index.cmp(&right.signature_index))
        });

        Ok(Self {
            entries,
            surface_postings,
            source_postings,
            operation_postings,
        })
    }

    /// **dictionary-entry**, Pyac key `tlat kwon` (Open English WordNet 2025
    /// `n:06311813-n`): *"the entry in a dictionary of information about a word"*.
    /// Every dictionary entry the index holds, in key order.
    pub fn dictionaryEntry(&self) -> &[DictionaryEntry] {
        &self.entries
    }

    /// Bytes reserved by the sorted posting arrays, excluding entries and allocator overhead.
    pub fn posting_storage_byte(&self) -> usize {
        self.surface_postings.capacity() * std::mem::size_of::<SurfacePosting>()
            + self.source_postings.capacity() * std::mem::size_of::<SourcePosting>()
            + self.operation_postings.capacity() * std::mem::size_of::<OperationPosting>()
    }

    pub fn by_key(&self, key: &[u16]) -> Option<&DictionaryEntry> {
        self.entries
            .binary_search_by(|entry| entry.identifier.as_slice().cmp(key))
            .ok()
            .map(|index| &self.entries[index])
    }

    pub fn by_surface(
        &self,
        language: &str,
        surface: &str,
    ) -> impl Iterator<Item = &DictionaryEntry> {
        let normalized = super::lookup_index::normalise_surface(language, surface);
        let start = self.surface_postings.partition_point(|posting| {
            (posting.language.as_str(), posting.normalized.as_str())
                < (language, normalized.as_str())
        });
        self.surface_postings[start..]
            .iter()
            .take_while(move |posting| {
                posting.language == language && posting.normalized == normalized
            })
            .map(|posting| &self.entries[posting.entry_index])
    }

    /// Matches verb, mood, and the unordered case/type argument set.
    pub fn by_ruleSpecifiedDataProcessing_signatureMark(
        &self,
        key: &OperationSignatureKey,
    ) -> impl Iterator<Item = (&DictionaryEntry, &OperationSignature)> {
        let start = self.operation_postings.partition_point(|posting| {
            operation_signature::compare_signatureMark_to_key(
                &self.entries[posting.entry_index].operation_signatures[posting.signature_index],
                key,
            )
            .is_lt()
        });
        self.operation_postings[start..]
            .iter()
            .take_while(move |posting| {
                operation_signature::compare_signatureMark_to_key(
                    &self.entries[posting.entry_index].operation_signatures
                        [posting.signature_index],
                    key,
                )
                .is_eq()
            })
            .map(|posting| {
                (
                    &self.entries[posting.entry_index],
                    &self.entries[posting.entry_index].operation_signatures
                        [posting.signature_index],
                )
            })
    }

    pub fn by_informationSource(
        &self,
        dataset: &str,
        release: &str,
        identifier: &str,
    ) -> impl Iterator<Item = (&DictionaryEntry, &SourceLink)> {
        let source_key = (dataset, release, identifier);
        let start = self.source_postings.partition_point(|posting| {
            let link = &self.entries[posting.entry_index].source_links[posting.link_index];
            (
                link.dataset.as_str(),
                link.release.as_str(),
                link.identifier.as_str(),
            ) < source_key
        });
        self.source_postings[start..]
            .iter()
            .take_while(move |posting| {
                let link = &self.entries[posting.entry_index].source_links[posting.link_index];
                (
                    link.dataset.as_str(),
                    link.release.as_str(),
                    link.identifier.as_str(),
                ) == source_key
            })
            .map(|posting| {
                (
                    &self.entries[posting.entry_index],
                    &self.entries[posting.entry_index].source_links[posting.link_index],
                )
            })
    }

    /// Selects language/task entries and includes all referenced entries transitively.
    pub fn project(
        &self,
        language: Option<&str>,
        task_key: Option<&[u16]>,
    ) -> Vec<&DictionaryEntry> {
        let mut included = vec![false; self.entries.len()];
        let mut pending = Vec::new();
        for (index, entry) in self.entries.iter().enumerate() {
            let has_language = language.is_none_or(|language| {
                entry
                    .translation
                    .iter()
                    .any(|form| form.language == language)
            });
            let has_task = task_key.is_none_or(|key| {
                entry
                    .task_keys
                    .iter()
                    .any(|candidate| candidate.as_slice() == key)
            });
            if has_language && has_task {
                included[index] = true;
                pending.push(index);
            }
        }
        while let Some(index) = pending.pop() {
            for key in &self.entries[index].reference {
                let referenced = self
                    .entries
                    .binary_search_by(|entry| entry.identifier.cmp(key))
                    .expect("references were validated when the index was built");
                if !included[referenced] {
                    included[referenced] = true;
                    pending.push(referenced);
                }
            }
        }
        self.entries
            .iter()
            .zip(included)
            .filter_map(|(entry, include)| include.then_some(entry))
            .collect()
    }
}

fn order_dictionaryEntry(
    entry: &DictionaryEntry,
    pack_codelets: usize,
) -> Result<(), DictionaryIndexError> {
    if entry.identifier.is_empty() {
        return Err(DictionaryIndexError::EmptyKey);
    }
    for signature in &entry.operation_signatures {
        if let Some(reason) = operation_signature::validityConfirmation_signatureMark(signature) {
            return Err(DictionaryIndexError::InvalidOperationSignature {
                key: entry.identifier.clone(),
                reason,
            });
        }
    }
    let start = entry.codelet_start as usize;
    let count = entry.codelet_count as usize;
    if count == 0
        || start
            .checked_add(count)
            .is_none_or(|end| end > pack_codelets)
    {
        return Err(DictionaryIndexError::InvalidCodeletRange {
            key: entry.identifier.clone(),
            start: entry.codelet_start,
            count: entry.codelet_count,
            pack_codelets,
        });
    }
    for form in &entry.translation {
        for (field, value) in [
            ("language", form.language.as_str()),
            ("surface", form.surface.as_str()),
            ("normalized form", form.normalized.as_str()),
        ] {
            if value.is_empty() {
                return Err(DictionaryIndexError::EmptyLexicalField {
                    key: entry.identifier.clone(),
                    field,
                });
            }
        }
        let expected: String = form.surface.nfc().collect();
        if form.normalized != expected {
            return Err(DictionaryIndexError::InvalidNormalization {
                key: entry.identifier.clone(),
                surface: form.surface.clone(),
                normalized: form.normalized.clone(),
            });
        }
    }
    for link in &entry.source_links {
        for (field, value) in [
            ("dataset", link.dataset.as_str()),
            ("release", link.release.as_str()),
            ("identifier", link.identifier.as_str()),
            ("relation", link.relation.as_str()),
        ] {
            if value.is_empty() {
                return Err(DictionaryIndexError::EmptySourceField {
                    key: entry.identifier.clone(),
                    field,
                });
            }
        }
    }
    Ok(())
}
