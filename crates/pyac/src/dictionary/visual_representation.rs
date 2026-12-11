//! Named after `hpum pfic` ("visual representation", unique translation).
//! Pyac key: `hpum pfic`. Dictionary lookup: *the visual appearance of something*.

use std::fmt::{Display, Formatter};
use std::ops::Range;

use super::operation_signature::OperationSignature;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictionaryIndexError {
    EmptyKey,
    DuplicateKey(Vec<u16>),
    InvalidCodeletRange {
        key: Vec<u16>,
        start: u32,
        count: u32,
        pack_codelets: usize,
    },
    OverlappingCodeletRanges {
        first_key: Vec<u16>,
        second_key: Vec<u16>,
    },
    EmptyLexicalField {
        key: Vec<u16>,
        field: &'static str,
    },
    InvalidNormalization {
        key: Vec<u16>,
        surface: String,
        normalized: String,
    },
    InvalidWordForm {
        key: Vec<u16>,
        form: Vec<u16>,
    },
    UnmirroredGrammaticalForm {
        key: Vec<u16>,
        form: Vec<u16>,
    },
    EmptySourceField {
        key: Vec<u16>,
        field: &'static str,
    },
    MissingReference {
        key: Vec<u16>,
        reference: Vec<u16>,
    },
    InvalidOperationSignature {
        key: Vec<u16>,
        reason: &'static str,
    },
}

impl Display for DictionaryIndexError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyKey => formatter.write_str("dictionary entry has an empty Pyac key"),
            Self::DuplicateKey(key) => write!(formatter, "duplicate Pyac dictionary key {key:?}"),
            Self::InvalidCodeletRange {
                key,
                start,
                count,
                pack_codelets,
            } => write!(
                formatter,
                "entry {key:?} has invalid codelet range {start}..+{count} in a {pack_codelets}-codelet pack"
            ),
            Self::OverlappingCodeletRanges {
                first_key,
                second_key,
            } => write!(
                formatter,
                "dictionary entries {first_key:?} and {second_key:?} have overlapping codelet ranges"
            ),
            Self::EmptyLexicalField { key, field } => {
                write!(formatter, "entry {key:?} has an empty lexical {field}")
            }
            Self::InvalidNormalization { key, .. } => write!(
                formatter,
                "entry {key:?} normalized form must be the NFC form of its exact surface"
            ),
            Self::InvalidWordForm { key, form } => {
                write!(
                    formatter,
                    "entry {key:?} has an invalid Pyac word form {form:?}"
                )
            }
            Self::UnmirroredGrammaticalForm { key, form } => write!(
                formatter,
                "entry {key:?} grammatical form {form:?} has no reciprocal tlat hfam link"
            ),
            Self::EmptySourceField { key, field } => {
                write!(formatter, "entry {key:?} has an empty source-link {field}")
            }
            Self::MissingReference { key, reference } => {
                write!(
                    formatter,
                    "entry {key:?} references missing Pyac key {reference:?}"
                )
            }
            Self::InvalidOperationSignature { key, reason } => {
                write!(
                    formatter,
                    "entry {key:?} has an invalid operation signature: {reason}"
                )
            }
        }
    }
}

impl std::error::Error for DictionaryIndexError {}

/// Language-tagged **translation** surface, Pyac key `ryan`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalForm {
    pub language: String,
    pub surface: String,
    pub normalized: String,
}

/// **link**, Pyac key `rwoc hl6n` (`pyash dict from pyac rwoc hl6n`): *"the
/// means of connection between things linked in series"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLink {
    pub dataset: String,
    pub release: String,
    pub identifier: String,
    pub relation: String,
}

/// **concept-sense**, Pyac key `kfen pcat` (`pyash dict from pyac kfen pcat`):
/// *"the meaning of a word or expression"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceGloss {
    pub language: String,
    pub text: String,
    pub dataset: String,
    pub release: String,
    pub identifier: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryEntry {
    pub identifier: Vec<u16>,
    pub codelet_start: u32,
    pub codelet_count: u32,
    pub translation: Vec<LexicalForm>,
    /// Alternate Pyac **word forms**, Pyac key `tlat hfam` (Open English
    /// WordNet 2025 `n:06301417-n`): *"the phonological or orthographic sound
    /// or appearance of a word"*.
    pub word_form: Vec<Vec<u16>>,
    pub source_links: Vec<SourceLink>,
    /// **grammatical form**, Pyac key `hgaf hfam` (Zim Wiktionary
    /// `en_all_nopic_2026-08`, `grammatical_form`), indexed as a Pyac spelling.
    pub grammatical_form: Vec<u16>,
    pub task_keys: Vec<Vec<u16>>,
    pub reference: Vec<Vec<u16>>,
    pub operation_signatures: Vec<OperationSignature>,
}

impl DictionaryEntry {
    pub fn constituentUnit_continuousInterval(&self) -> Range<usize> {
        let start = self.codelet_start as usize;
        start..start + self.codelet_count as usize
    }
}
