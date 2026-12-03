use std::fmt::{Display, Formatter};

use super::operation::OperationSignature;
use super::volume_records::{encode_entry_v9, profile_records_v9};
use super::{DictionaryIndex, DictionaryIndexError, LexicalForm, SourceGloss, SourceLink};
use crate::{PyacError, WORDS_PER_CODELET, encode_pack};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryMetadata {
    /// Human-readable dictionary kind placed in the profile marker's `ob` case.
    pub kind: String,
    pub title: String,
    pub revision: u32,
    pub languages: Vec<String>,
    pub normalization_policy: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryVolumeEntry {
    pub key: Vec<u16>,
    /// Language-tagged **translation** surfaces, encoded with `ryan` rows.
    pub lexical_forms: Vec<LexicalForm>,
    /// Alternate Pyac **word forms**, Pyac key `tlat hfam` (Open English
    /// WordNet 2025 `n:06301417-n`): *"the phonological or orthographic sound
    /// or appearance of a word"*.
    pub word_forms: Vec<Vec<u16>>,
    /// **link**, Pyac key `rwoc hl6n`: *"the means of connection between things
    /// linked in series"*.
    pub source_links: Vec<SourceLink>,
    /// **concept-sense**, Pyac key `kfen pcat`: *"the meaning of a word or
    /// expression"*.
    pub source_glosses: Vec<SourceGloss>,
    /// **grammatical form**, Pyac key `hgaf hfam` (Zim Wiktionary
    /// `en_all_nopic_2026-08`, `grammatical_form`), linked to the corresponding
    /// grammar token by spelling.
    pub grammatical_forms: Vec<u16>,
    pub task_keys: Vec<Vec<u16>>,
    pub references: Vec<Vec<u16>>,
    /// **operation-signature**, Pyac key `nyak srim` (`pyash dict from pyac nyak
    /// srim`): *"a distinguishing style"*.
    pub operation_signatures: Vec<OperationSignature>,
    /// Already-lowered ordinary Pyash sentence codelets; copied without reinterpretation.
    pub definition: Option<Vec<[u16; WORDS_PER_CODELET]>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryVolume {
    pub metadata: DictionaryMetadata,
    pub entries: Vec<DictionaryVolumeEntry>,
}

#[derive(Debug)]
pub enum DictionaryVolumeError {
    InvalidMetadata(&'static str),
    InvalidEntry(&'static str),
    TooManyCodelets,
    ConflictingExactWordNetSenses {
        key: Vec<u16>,
        release: String,
        identifiers: Vec<String>,
    },
    Wire(super::wire::DictionaryWireError),
    Pack(PyacError),
    Index(DictionaryIndexError),
}

impl Display for DictionaryVolumeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMetadata(reason) => {
                write!(formatter, "invalid dictionary metadata: {reason}")
            }
            Self::InvalidEntry(reason) => write!(formatter, "invalid dictionary entry: {reason}"),
            Self::TooManyCodelets => {
                formatter.write_str("dictionary volume exceeds 32-bit codelet ranges")
            }
            Self::ConflictingExactWordNetSenses {
                key,
                release,
                identifiers,
            } => write!(
                formatter,
                "dictionary key {key:?} links to multiple exact WordNet senses of one part of speech in {release}: {identifiers:?}"
            ),
            Self::Wire(error) => {
                write!(formatter, "dictionary sentence encoding failed: {error:?}")
            }
            Self::Pack(error) => write!(formatter, "dictionary pack encoding failed: {error}"),
            Self::Index(error) => write!(formatter, "dictionary index validation failed: {error}"),
        }
    }
}

impl std::error::Error for DictionaryVolumeError {}

impl From<super::wire::DictionaryWireError> for DictionaryVolumeError {
    fn from(error: super::wire::DictionaryWireError) -> Self {
        Self::Wire(error)
    }
}
impl From<PyacError> for DictionaryVolumeError {
    fn from(error: PyacError) -> Self {
        Self::Pack(error)
    }
}
impl From<DictionaryIndexError> for DictionaryVolumeError {
    fn from(error: DictionaryIndexError) -> Self {
        Self::Index(error)
    }
}

fn validate_metadata(metadata: &DictionaryMetadata) -> Result<(), DictionaryVolumeError> {
    if metadata.kind.trim().is_empty() || metadata.title.trim().is_empty() {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "kind and title are required",
        ));
    }
    if metadata.languages.is_empty()
        || metadata
            .languages
            .iter()
            .any(|language| language.trim().is_empty() || language.contains(','))
    {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "language tags must be non-empty and comma-free",
        ));
    }
    if metadata.normalization_policy != "NFC" {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "v1 normalization policy is NFC",
        ));
    }
    if metadata
        .languages
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != metadata.languages.len()
    {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "language tags must be unique",
        ));
    }
    Ok(())
}

fn canonicalize_entry(entry: &mut DictionaryVolumeEntry) {
    entry.lexical_forms.sort_by(|left, right| {
        let left_normalized: String = left.surface.nfc().collect();
        let right_normalized: String = right.surface.nfc().collect();
        (&left.language, left_normalized, &left.surface).cmp(&(
            &right.language,
            right_normalized,
            &right.surface,
        ))
    });
    entry.lexical_forms.dedup();
    entry.word_forms.sort();
    entry.word_forms.dedup();
    entry.source_links.sort_by(|left, right| {
        (
            &left.dataset,
            &left.release,
            &left.identifier,
            &left.relation,
        )
            .cmp(&(
                &right.dataset,
                &right.release,
                &right.identifier,
                &right.relation,
            ))
    });
    entry.source_links.dedup();
    entry.source_glosses.sort_by(|left, right| {
        (
            &left.language,
            &left.dataset,
            &left.release,
            &left.identifier,
            &left.text,
        )
            .cmp(&(
                &right.language,
                &right.dataset,
                &right.release,
                &right.identifier,
                &right.text,
            ))
    });
    entry.source_glosses.dedup();
    entry.grammatical_forms.sort_unstable();
    entry.grammatical_forms.dedup();
    entry.task_keys.sort();
    entry.task_keys.dedup();
    entry.references.sort();
    entry.references.dedup();
    for signature in &mut entry.operation_signatures {
        signature
            .arguments
            .sort_by(|left, right| left.case_type.cmp(&right.case_type));
        signature.results.sort_by(|left, right| {
            (
                &left.noun_class,
                &left.tag_label,
                &left.descriptive_specification,
            )
                .cmp(&(
                    &right.noun_class,
                    &right.tag_label,
                    &right.descriptive_specification,
                ))
        });
    }
    entry.operation_signatures.sort_by(|left, right| {
        left.verb
            .cmp(&right.verb)
            .then(left.mood.cmp(&right.mood))
            .then(left.rust_handler.cmp(&right.rust_handler))
            .then_with(|| {
                left.arguments
                    .iter()
                    .map(|arg| {
                        (
                            &arg.case_type,
                            &arg.tag_label,
                            &arg.descriptive_specification,
                        )
                    })
                    .cmp(right.arguments.iter().map(|arg| {
                        (
                            &arg.case_type,
                            &arg.tag_label,
                            &arg.descriptive_specification,
                        )
                    }))
            })
            .then_with(|| {
                left.results
                    .iter()
                    .map(|result| {
                        (
                            &result.noun_class,
                            &result.tag_label,
                            &result.descriptive_specification,
                        )
                    })
                    .cmp(right.results.iter().map(|result| {
                        (
                            &result.noun_class,
                            &result.tag_label,
                            &result.descriptive_specification,
                        )
                    }))
            })
    });
}

/// The part of speech a WordNet identifier names. The accepted snapshot keeps
/// one sense per Pyash key and part of speech, so senses of different parts of
/// speech may sit on one key. Two senses of the same part of speech do not.
fn wordnet_part_of_speech(identifier: &str) -> &str {
    match identifier.split_once(':') {
        Some((part_of_speech, _))
            if part_of_speech.len() == 1
                && matches!(part_of_speech, "n" | "v" | "a" | "r" | "s") =>
        {
            part_of_speech
        }
        _ => identifier,
    }
}

/// Encode the model back into volume bytes.
///
/// **encode**, Pyac key `kfon` (`pyash dict from pyac kfon`): *"convert
/// information into code"*.
pub fn encode_dictionary(volume: &DictionaryVolume) -> Result<Vec<u8>, DictionaryVolumeError> {
    Ok(encode_dictionary_parts(volume, false)?.0)
}

/// Encode the content volume and its digest-bound lookup companion.
pub fn encode_dictionary_with_index(
    volume: &DictionaryVolume,
) -> Result<(Vec<u8>, Vec<u8>), DictionaryVolumeError> {
    let (volume, index) = encode_dictionary_parts(volume, true)?;
    Ok((volume, index.expect("requested companion index")))
}

fn encode_dictionary_parts(
    volume: &DictionaryVolume,
    with_index: bool,
) -> Result<(Vec<u8>, Option<Vec<u8>>), DictionaryVolumeError> {
    validate_metadata(&volume.metadata)?;
    let mut metadata_copy = volume.metadata.clone();
    metadata_copy.languages.sort();
    let mut input_entries = volume.entries.clone();
    input_entries.iter_mut().for_each(canonicalize_entry);
    input_entries.sort_unstable_by(|left, right| left.key.cmp(&right.key));
    for entry in &input_entries {
        let mut exact_wordnet_senses = std::collections::BTreeMap::<
            &str,
            std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>>,
        >::new();
        for link in &entry.source_links {
            if link.dataset == "wordnet" && link.relation == "exact-sense" {
                exact_wordnet_senses
                    .entry(&link.release)
                    .or_default()
                    .entry(wordnet_part_of_speech(&link.identifier))
                    .or_default()
                    .insert(&link.identifier);
            }
        }
        if let Some((release, identifiers)) = exact_wordnet_senses
            .into_iter()
            .filter_map(|(release, by_part_of_speech)| {
                by_part_of_speech
                    .into_iter()
                    .find(|(_, identifiers)| identifiers.len() > 1)
                    .map(|(_, identifiers)| (release, identifiers))
            })
            .next()
        {
            return Err(DictionaryVolumeError::ConflictingExactWordNetSenses {
                key: entry.key.clone(),
                release: release.to_owned(),
                identifiers: identifiers.into_iter().map(str::to_owned).collect(),
            });
        }
        for gloss in &entry.source_glosses {
            if gloss.language.trim().is_empty()
                || gloss.text.trim().is_empty()
                || gloss.dataset.trim().is_empty()
                || gloss.release.trim().is_empty()
                || gloss.identifier.trim().is_empty()
            {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "source gloss language, text, and source identity are required",
                ));
            }
            let mut matching_links = entry.source_links.iter().filter(|link| {
                link.dataset == gloss.dataset
                    && link.release == gloss.release
                    && link.identifier == gloss.identifier
            });
            if matching_links.next().is_none() {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "source gloss must identify a source linked to the entry",
                ));
            }
            if matching_links.next().is_some() {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "source gloss identity must select exactly one source-link row",
                ));
            }
        }
    }
    if input_entries
        .iter()
        .flat_map(|entry| &entry.lexical_forms)
        .any(|form| {
            metadata_copy
                .languages
                .binary_search(&form.language)
                .is_err()
        })
    {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "every lexical form language must be declared by the volume",
        ));
    }
    if input_entries
        .iter()
        .flat_map(|entry| &entry.source_glosses)
        .any(|gloss| {
            metadata_copy
                .languages
                .binary_search(&gloss.language)
                .is_err()
        })
    {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "every source gloss language must be declared by the volume",
        ));
    }
    let (marker, metadata) = profile_records_v9(&metadata_copy)?;
    // Encode each entry once; the sidecar rows use the resulting starts.
    let mut encoded_entries = input_entries
        .iter()
        .map(encode_entry_v9)
        .collect::<Result<Vec<_>, _>>()?;
    let entries_start = marker.len() + metadata.len();
    let mut actual_entries = Vec::with_capacity(encoded_entries.len());
    let mut entry_offsets = Vec::with_capacity(encoded_entries.len());
    let mut descriptors = Vec::with_capacity(encoded_entries.len());
    let mut entry_start = entries_start;
    for actual in &mut encoded_entries {
        let count = actual.codelets.len();
        actual.entry.codelet_start =
            u32::try_from(entry_start).map_err(|_| DictionaryVolumeError::TooManyCodelets)?;
        actual.entry.codelet_count =
            u32::try_from(count).map_err(|_| DictionaryVolumeError::TooManyCodelets)?;
        entry_offsets.push(actual.entry.codelet_start);
        descriptors.push(actual.entry.clone());
        entry_start += count;
    }
    actual_entries.extend(encoded_entries);
    let entries_count = actual_entries
        .iter()
        .map(|item| item.codelets.len())
        .sum::<usize>();
    let total_count = entries_start + entries_count;
    if total_count > u32::MAX as usize {
        return Err(DictionaryVolumeError::TooManyCodelets);
    }
    let index = DictionaryIndex::new(total_count, descriptors)?;

    let mut codelets = Vec::with_capacity(total_count);
    codelets.extend(marker);
    codelets.extend(metadata);
    for group in actual_entries {
        codelets.extend(group.codelets);
    }
    debug_assert_eq!(codelets.len(), total_count);
    let _validated_index = index;
    let volume_bytes = encode_pack(&codelets)?;
    let index_bytes = if with_index {
        Some(super::index_pack::encode_index_pack(
            &volume_bytes,
            &input_entries,
            &entry_offsets,
        )?)
    } else {
        None
    };
    Ok((volume_bytes, index_bytes))
}
