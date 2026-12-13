//! Named after `crun dwut` ("legal record", unique translation).
//! Pyac key: `crun dwut`. Dictionary lookup: *an official document recording legal proceedings*.

use super::operation_signature::{ArgumentSlot, OperationSignature};
use super::rule_book::{DictionaryMetadata, DictionaryVolumeError};
use super::data_arrangement_format::{Field, Value, encode_text_sentence};
use super::spelling::{ACCUSATIVE, COMITATIVE, DESTINATION, ESSIVE, SOURCE};
use super::{DictionaryEntry, DictionaryVolumeEntry};
use crate::WORDS_PER_CODELET;

pub(crate) const PROFILE_SUBJECT: [u16; 2] = [0x680b, 0x6c22]; // lyin kwon: machine-readable dictionary.
pub(super) const CONTENTS_SUBJECT: [u16; 2] = [0x8893, 0x2c30]; // dvis hnok.
pub(super) const INDEX_SUBJECT: [u16; 2] = [0xa92b, 0x28ea]; // lwat txik.
pub(super) const PROFILE_VERSION_V2: &str = "pyac-vliw-dictionary/2";
pub(super) const PROFILE_VERSION_V3: &str = "pyac-vliw-dictionary/3";
pub(super) const PROFILE_VERSION: &str = "pyac-vliw-dictionary/4";
pub(super) const PROFILE_VERSION_V5: &str = "pyac-vliw-dictionary/5";
pub(super) const PROFILE_VERSION_V8: &str = "pyac-vliw-dictionary/8";
pub(super) const PROFILE_VERSION_V9: &str = "pyac-vliw-dictionary/9";
pub(super) const TOC_ROLES: [&str; 7] = [
    "metadata",
    "canonical-index",
    "surface-index",
    "source-index",
    "entry-location-index",
    "operation-signature-index",
    "entries",
];
pub(super) const TOC_ROLES_V4: [&str; 5] = [
    "canonical-index",
    "surface-index",
    "source-index",
    "operation-signature-index",
    "entries",
];
#[derive(Clone)]
pub(super) struct EncodedEntry {
    pub(super) entry: DictionaryEntry,
    pub(super) codelets: Vec<[u16; WORDS_PER_CODELET]>,
}

fn sentence(
    subject: &[u16],
    fields: &[Field<'_>],
) -> Result<Vec<[u16; WORDS_PER_CODELET]>, DictionaryVolumeError> {
    Ok(encode_text_sentence(subject, fields)?)
}

fn textualMatter_field(case: u16, value: &str) -> Field<'_> {
    Field {
        grammatical_case: case,
        value: Value::Text(value),
    }
}

fn vector_field(case: u16, value: &[u16]) -> Field<'_> {
    Field {
        grammatical_case: case,
        value: Value::Uint16Vector(value),
    }
}

pub(super) fn signatureMark_words(
    signature: &OperationSignature,
) -> Result<Vec<u16>, DictionaryVolumeError> {
    let mut words = Vec::new();
    add_linearSequence(&mut words, &signature.verb)?;
    add_linearSequence(&mut words, &signature.mood)?;
    let count = u16::try_from(signature.arguments.len())
        .map_err(|_| DictionaryVolumeError::InvalidEntry("too many operation arguments"))?;
    words.push(count);
    for argument in &signature.arguments {
        addenda_argument_type(&mut words, &argument.case_type)?;
    }
    Ok(words)
}

fn add_linearSequence(output: &mut Vec<u16>, words: &[u16]) -> Result<(), DictionaryVolumeError> {
    output.push(u16::try_from(words.len()).map_err(|_| {
        DictionaryVolumeError::InvalidEntry("operation signature component exceeds 65535 words")
    })?);
    output.extend(words);
    Ok(())
}

fn addenda_argument_type(
    output: &mut Vec<u16>,
    key: &ArgumentSlot,
) -> Result<(), DictionaryVolumeError> {
    add_linearSequence(output, &key.grammatical_case)?;
    add_linearSequence(output, &key.noun_class)
}

/// Encode the v9 profile pair: the kind marker, then the metadata record.
///
/// The profile is the volume's metadata, Pyac identifier `hze2t` (the profile
/// file `kwon/hze2t.pya`): *"data about data"*.
///
/// **record-book**, Pyac identifier `lwat hpuk`: *"a compilation of the known
/// facts regarding something or someone"*. The metadata record compiles the
/// volume's known facts.
pub(super) fn metadata_recordBook_v9(
    metadata: &DictionaryMetadata,
) -> Result<(Vec<[u16; WORDS_PER_CODELET]>, Vec<[u16; WORDS_PER_CODELET]>), DictionaryVolumeError> {
    let marker = sentence(
        PROFILE_SUBJECT.as_slice(),
        &[textualMatter_field(ACCUSATIVE, &metadata.kind)],
    )?;
    let revision = [metadata.revision as u16, (metadata.revision >> 16) as u16];
    let languages = metadata.languages.join(",");
    let metadata_record = sentence(
        PROFILE_SUBJECT.as_slice(),
        &[
            textualMatter_field(ACCUSATIVE, &metadata.title),
            vector_field(ESSIVE, &revision),
            textualMatter_field(SOURCE, &languages),
            textualMatter_field(DESTINATION, &metadata.normalization_policy),
            textualMatter_field(COMITATIVE, PROFILE_VERSION_V9),
        ],
    )?;
    Ok((marker, metadata_record))
}

pub(super) fn encode_dictionaryEntry_v9(
    entry: &DictionaryVolumeEntry,
) -> Result<EncodedEntry, DictionaryVolumeError> {
    if entry.identifier.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry("key must be non-empty"));
    }
    let source = super::interpret::dictionaryEntry_base(entry).map_err(|error| {
        DictionaryVolumeError::InvalidEntry(Box::leak(error.to_string().into_boxed_str()))
    })?;
    let mut output = Vec::new();
    for (line, text) in source.lines().enumerate() {
        let (codelets, _) = super::inspirational_source::encode_line(text, line + 1).map_err(|error| {
            DictionaryVolumeError::InvalidEntry(Box::leak(error.to_string().into_boxed_str()))
        })?;
        output.extend(codelets);
    }
    if output.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "entry must contain its declaration",
        ));
    }
    let descriptor = DictionaryEntry {
        identifier: entry.identifier.clone(),
        codelet_start: 0,
        codelet_count: u32::try_from(output.len())
            .map_err(|_| DictionaryVolumeError::TooManyCodelets)?,
        translation: entry.translation.clone(),
        word_form: entry.word_form.clone(),
        source_links: entry.source_links.clone(),
        grammatical_form: entry.grammatical_form.clone(),
        task_keys: entry.task_keys.clone(),
        reference: entry.reference.clone(),
        operation_signatures: entry.operation_signatures.clone(),
    };
    Ok(EncodedEntry {
        entry: descriptor,
        codelets: output,
    })
}
