#![forbid(unsafe_code)]
// A hyphenated dictionary gloss is one concept, spelled as one camelCase
// word: `dictionary-entry` is `dictionaryEntry`. That is deliberate, so the
// usual snake_case lint does not apply to it.
#![allow(non_snake_case)]

mod assimilative_intake;
pub mod conceptual_category;
pub mod dictionary;
pub mod enumeration_book;
pub mod evaluate;
pub mod front_matter;
pub mod mind_call;
pub mod operation_registry;
pub mod pack_together;
mod repositing;
pub mod semantic;
pub mod sentence_encode;
pub mod sequential;
pub mod unembellished_statement;
mod visual_aspect;

pub use repositing::{PyacStorageSections, StorageSectionError, preparation_storage_section};

pub use crate::evaluate::{
    IwspError, IwspEvaluator, IwspScore, MAX_IWSP_WIDTH, SealedIwspEvaluator,
};
pub use crate::visual_aspect::{PyacPackView, decode_pack_view};
pub use enumeration_book::{CatalogError, PyacCatalog, catalog_pya_parser};
pub use unembellished_statement::{
    DateInstruction, VectorElements, VectorInstruction, dataArrangementFormat_timestamp,
    decode_quote_header, decode_timestamp, decode_vector, implement_timestamp,
    implement_timestamp_constituentUnit, implement_vector, implement_vector_constituentUnit,
    index_word,
};
mod execution;

pub use execution::formal_event::implement_sharedPossession_computerProgram;
pub use execution::formal_event::computerProgram_error;
pub use execution::pack::{
    implement_cluster, implement_cluster_sequential, implement_cluster_with_parallelism,
};
pub use semantic::{
    ConditionalNumberInstruction, GOLDEN_NUMERIC_PLUS_CODELET, NumericArithmeticInstruction,
    NumericInvertInstruction, NumericOperandCase, NumericOperator, NumericPlusInstruction,
    NumericVectorArithmeticInstruction, NumericVectorOperand, SemanticError,
    decode_conditional_numericalQuantity, decode_numericalQuantity_additiveInverse,
    decode_numericalQuantity_arithmetic, decode_numericalQuantity_plus,
    decode_numericalQuantity_vector_arithmetic, implement_conditional_numericalQuantity,
    implement_conditional_numericalQuantity_constituentUnit,
    implement_numericalQuantity_additiveInverse,
    implement_numericalQuantity_additiveInverse_constituentUnit,
    implement_numericalQuantity_arithmetic, implement_numericalQuantity_arithmetic_constituentUnit,
    implement_numericalQuantity_plus, implement_numericalQuantity_plus_constituentUnit,
    implement_numericalQuantity_vector_arithmetic,
};

use std::fmt::{Display, Formatter};

pub const FORMAT_VERSION: u16 = 1;
pub const WORD_BITS: u16 = 16;
pub const WORDS_PER_CODELET: usize = 16;
pub const HEADER_BYTES: usize = 32;
pub const CODELET_BYTES: usize = WORDS_PER_CODELET * 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyacPack {
    pub version: u16,
    pub word_bits: u16,
    pub words_per_codelet: u16,
    pub codelet_bytes: u32,
    pub codelets: Vec<[u16; WORDS_PER_CODELET]>,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PyacError {
    TooManyCodelets,
    TruncatedPack,
    InvalidHeader,
    UnsupportedVersion(u16),
    UnsupportedWordLayout {
        word_bits: u16,
        words_per_codelet: u16,
    },
    LengthMismatch {
        expected: usize,
        declared: u32,
        actual: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumericPackExecutionError {
    pub index: usize,
    pub source: SemanticError,
}

impl NumericPackExecutionError {
    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the short designator naming this error.
    pub fn label(&self) -> &'static str {
        self.source.label()
    }
}

impl Display for NumericPackExecutionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "numeric codelet {} failed: {}",
            self.index, self.source
        )
    }
}

impl std::error::Error for NumericPackExecutionError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PyacValue {
    Unsigned(u64),
    Signed(i64),
    Float32(u32),
    Float64(u64),
    Fixed16(u16),
    Boolean(bool),
    DateEpochMs(u64),
    Vector(VectorElements),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackExecutionError {
    pub index: usize,
    pub source: SemanticError,
}

/// A section result; `section_index` is its source ordinal, while vector order
/// from `implement_cluster_section` records completion order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyacSectionResult {
    pub section_index: usize,
    pub name_words: Vec<u16>,
    pub value: PyacValue,
}

fn map_independent_section<T, F>(section_count: usize, worker_count: usize, implement: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    if section_count == 0 {
        return Vec::new();
    }
    let worker_count = worker_count.max(1).min(section_count);
    if worker_count == 1 {
        return (0..section_count).map(implement).collect();
    }

    let next_section = std::sync::atomic::AtomicUsize::new(0);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let sender = sender.clone();
            let implement = &implement;
            let next_section = &next_section;
            scope.spawn(move || {
                loop {
                    let section_index =
                        next_section.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if section_index >= section_count {
                        break;
                    }
                    if sender.send(implement(section_index)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);
        receiver.into_iter().collect()
    })
}

impl PackExecutionError {
    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the short designator naming this error.
    pub fn label(&self) -> &'static str {
        self.source.label()
    }
}

impl Display for PackExecutionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "PyAC codelet {} failed: {}",
            self.index, self.source
        )
    }
}

impl std::error::Error for PackExecutionError {}

impl PyacError {
    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the short designator naming this error.
    pub fn label(&self) -> &'static str {
        match self {
            Self::TooManyCodelets => "too-many-codelets",
            Self::TruncatedPack => "truncated-pack",
            Self::InvalidHeader => "invalid-header",
            Self::UnsupportedVersion(_) => "unsupported-version",
            Self::UnsupportedWordLayout { .. } => "unsupported-word-layout",
            // A length that is not a whole number of codelets is its own failure, not
            // a truncation: the file may be the wrong size for any reason. Both used
            // to report `truncated-pack`, which hid which one happened.
            Self::LengthMismatch { .. } => "length-mismatch",
        }
    }
}

impl Display for PyacError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooManyCodelets => {
                formatter.write_str("PyAC codelet count exceeds the 32-bit header field")
            }
            Self::TruncatedPack => {
                formatter.write_str("PyAC pack is shorter than its declared header")
            }
            Self::InvalidHeader => formatter.write_str("PyAC header sentence is not canonical"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "PyAC pack version {version} is unsupported")
            }
            Self::UnsupportedWordLayout {
                word_bits,
                words_per_codelet,
            } => write!(
                formatter,
                "PyAC word layout is unsupported: {word_bits} bits, {words_per_codelet} words"
            ),
            Self::LengthMismatch {
                expected,
                declared,
                actual,
            } => write!(
                formatter,
                "PyAC length mismatch: expected {expected}, declared {declared}, actual {actual}"
            ),
        }
    }
}

impl std::error::Error for PyacError {}

/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Writes `value` into `bytes` at
/// `offset` as two little-endian bytes.
fn computerDataRecord_u16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Writes `value` into `bytes` at
/// `offset` as four little-endian bytes.
#[allow(dead_code)]
fn computerDataRecord_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

#[allow(dead_code)]
fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Pack codelets behind a one-codelet Pyac header sentence.
///
/// The header is `pyac na do hyik mwah hyif hwus li` — see `pack_header`. It carries
/// the format version and nothing else: the codelet count is `(len - 32) / 32`, so a
/// truncated pack is detectable rather than merely declared wrong.
///
/// The header occupies exactly one codelet, so the payload still begins at
/// `HEADER_BYTES` and the GPU path's `pack[HEADER_BYTES..]` borrow is unchanged.
pub fn encode_pack(codelets: &[[u16; WORDS_PER_CODELET]]) -> Result<Vec<u8>, PyacError> {
    let payload_bytes = codelets
        .len()
        .checked_mul(CODELET_BYTES)
        .ok_or(PyacError::TooManyCodelets)?;
    let total_bytes = HEADER_BYTES
        .checked_add(payload_bytes)
        .ok_or(PyacError::TooManyCodelets)?;
    u32::try_from(total_bytes).map_err(|_| PyacError::TooManyCodelets)?;
    let mut bytes = vec![0; total_bytes];

    front_matter::computerDataRecord(&mut bytes, FORMAT_VERSION)?;

    for (codelet_index, codelet) in codelets.iter().enumerate() {
        let start = HEADER_BYTES + codelet_index * CODELET_BYTES;
        for (word_index, word) in codelet.iter().enumerate() {
            computerDataRecord_u16(&mut bytes, start + word_index * 2, *word);
        }
    }
    Ok(bytes)
}

pub fn decode_pack(bytes: &[u8]) -> Result<PyacPack, PyacError> {
    let view = decode_pack_view(bytes)?;
    let mut codelets = Vec::with_capacity(view.constituentUnit_count());
    for index in 0..view.constituentUnit_count() {
        codelets.push(
            view.constituentUnit(index)
                .expect("validated codelet range"),
        );
    }
    Ok(PyacPack {
        version: view.version(),
        word_bits: view.word_bits(),
        words_per_codelet: view.words_per_constituentUnit(),
        codelet_bytes: view.constituentUnit_byte(),
        codelets,
        bytes: bytes.to_vec(),
    })
}

pub fn implement_numericalQuantity_arithmetic_cluster(
    pack: &PyacPack,
) -> Result<Vec<u64>, NumericPackExecutionError> {
    pack.codelets
        .iter()
        .enumerate()
        .map(|(index, codelet)| {
            implement_numericalQuantity_arithmetic_constituentUnit(codelet)
                .map_err(|source| NumericPackExecutionError { index, source })
        })
        .collect()
}

/// Implements independent named sections across available CPU threads.
/// Results are returned in completion order and retain their source ordinals.
pub fn implement_cluster_section(
    pack: &PyacPack,
) -> Result<Vec<PyacSectionResult>, PackExecutionError> {
    let prepared_storage =
        preparation_storage_section(&pack.codelets).map_err(|_| PackExecutionError {
            index: 0,
            source: SemanticError::MalformedStorageSection,
        })?;
    let repositing = pyac_vliw_core::StorageView::new(
        &prepared_storage.descriptors,
        &prepared_storage.names,
        &prepared_storage.payload,
    );
    let codelet_count = prepared_storage.executable_codelet_count;
    let words = pack.codelets[..codelet_count].as_flattened();
    let worker_count = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1);
    implement_cluster_section_with_storage(&words, codelet_count, repositing, worker_count)
}

pub(crate) fn implement_cluster_section_with_storage(
    words: &[impl pyac_vliw_core::VliwWord + Sync],
    codelet_count: usize,
    repositing: pyac_vliw_core::StorageView<'_>,
    worker_count: usize,
) -> Result<Vec<PyacSectionResult>, PackExecutionError> {
    if !pyac_vliw_core::has_programlet_section_header(words, codelet_count) {
        return Err(PackExecutionError {
            index: 0,
            source: SemanticError::UnsupportedProgramlet,
        });
    }
    let mut sections = vec![pyac_vliw_core::ProgramletSection::EMPTY; codelet_count];
    let section_name_slot_count = codelet_count.checked_mul(2).ok_or(PackExecutionError {
        index: 0,
        source: SemanticError::ProgramletProgramCapacity,
    })?;
    let mut section_name_slots = vec![0; section_name_slot_count];
    let section_count = pyac_vliw_core::scan_numeric_programlet_sections(
        words,
        codelet_count,
        &mut sections,
        &mut section_name_slots,
    )
    .map_err(|error| PackExecutionError {
        index: 0,
        source: computerProgram_error(error),
    })?;

    let worker_count = worker_count.max(1);
    let action_worker_count = worker_count.div_ceil(section_count.max(1));
    let section_worker_count = (worker_count / action_worker_count).min(section_count.max(1));
    map_independent_section(section_count, section_worker_count, |section_index| {
        let section = sections[section_index];
        let start = section.codelet_start as usize;
        let value =
            execution::formal_event::implement_sharedPossession_computerProgram_with_parallelism(
                words,
                start,
                section.codelet_count as usize,
                start,
                &repositing,
                action_worker_count,
            );
        value.map(|value| PyacSectionResult {
            section_index,
            name_words: section.name_words[..section.name_length as usize]
                .iter()
                .map(|word| *word as u16)
                .collect(),
            value,
        })
    })
    .into_iter()
    .collect()
}

#[cfg(test)]
#[path = "execution/tests.rs"]
mod tests;
