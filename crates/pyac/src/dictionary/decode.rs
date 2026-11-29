//! Reverse of `encode_dictionary`: read a volume back into the editable model.
//!
//! The encoder emits, for each entry, a run of sentences of the form
//! `subject <value> <case> …`. Values precede their case words, so decoding is
//! positional: read a value, then assert the case word that follows it. The
//! record kind falls out of how many fields the sentence has and what type each
//! carries, which is exactly what the encoder varied.
//!
//! Authored definitions are the one thing not reconstructed. Their codelets are
//! already lowered and the encoder copies them verbatim, so a sentence that
//! belongs to a definition is copied back verbatim too. Re-lowering it would not
//! be the inverse.
//!
//! `read_volume` is only trustworthy if `encode_dictionary` reproduces the
//! input bytes. `tests/dictionary_gates/volume.rs` asserts that; do not build an
//! edit command on this without it passing, because a lossy decode corrupts
//! every entry it touches and reports success.

use std::io::{Read, Seek};

use super::operation::OperationResult;
use super::reader::DictionaryFileReader;
use super::reader_codec::{Sentence, take_record_subject, take_text};
use super::volume::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
};
use super::words::{COMITATIVE, DESTINATION, ESSIVE, INSTRUMENTAL, REALIS, SOURCE};
use crate::WORDS_PER_CODELET;

#[path = "decode_fields.rs"]
mod fields;
use fields::{Field, decode_signature, decode_slot, is_record_sentence, read_fields};

/// Read every entry of a v4 or v5 volume into the editable model.
///
/// **read**, Pyac key `tyac` (`pyash dict from pyac tyac`): *"interpret something
/// that is written or printed"*. This is the deserialize step, not `decode` —
/// `decode` is reserved for turning the coded volume into ordinary source text
/// (`hkom tyac`, *"convert code into ordinary language"*).
pub fn read_volume<R: Read + Seek>(source: R) -> Result<DictionaryVolume, DictionaryVolumeError> {
    Ok(read_volume_with_offsets(source)?.0)
}

pub(super) fn read_volume_with_offsets<R: Read + Seek>(
    source: R,
) -> Result<(DictionaryVolume, Vec<(Vec<u16>, u32)>), DictionaryVolumeError> {
    let mut reader = DictionaryFileReader::open(source).map_err(|error| fail(error.to_string()))?;
    if ![
        super::volume_records::PROFILE_VERSION,
        super::volume_records::PROFILE_VERSION_V5,
    ]
    .contains(&reader.profile_version())
    {
        return Err(DictionaryVolumeError::InvalidEntry(
            "decode requires a pyac-vliw-dictionary/4 or /5 volume",
        ));
    }
    let metadata = DictionaryMetadata {
        kind: reader.metadata().kind.clone(),
        title: reader.metadata().title.clone(),
        revision: reader.metadata().revision,
        languages: reader.metadata().languages.clone(),
        normalization_policy: reader.metadata().normalization_policy.clone(),
    };
    let rows = reader
        .canonical_keys_with_offsets()
        .map_err(|error| fail(error.to_string()))?;
    let entries_end = reader
        .section_range("entries")
        .map_err(|error| fail(error.to_string()))?
        .end;

    // Walk the entries section forward, once, in the order the canonical index
    // gives. Taking the next entry's offset from the index means no per-entry
    // index search, and the reads run sequentially, which is what lets the
    // reader stream instead of seek.
    let mut entries = Vec::with_capacity(rows.len());
    for (position, (key, offset)) in rows.iter().enumerate() {
        let next = rows
            .get(position + 1)
            .map_or(entries_end, |(_, next)| *next);
        let codelets = reader
            .entry_codelets_at(*offset, next)
            .map_err(|error| fail(error.to_string()))?;
        let sentences = reader
            .sentences_at(*offset..next)
            .map_err(|error| fail(error.to_string()))?;
        entries.push(decode_entry(key, &codelets, &sentences)?);
    }
    Ok((DictionaryVolume { metadata, entries }, rows))
}

/// `DictionaryVolumeError` carries `&'static str` but reader errors are dynamic.
/// Decode failures are terminal — the caller reports and exits — so leaking the
/// message once is acceptable and keeps the public error type unchanged.
fn fail(message: String) -> DictionaryVolumeError {
    DictionaryVolumeError::InvalidEntry(Box::leak(message.into_boxed_str()))
}

pub(super) fn decode_entry(
    key: &[u16],
    codelets: &[[u16; WORDS_PER_CODELET]],
    sentences: &[Sentence],
) -> Result<DictionaryVolumeEntry, DictionaryVolumeError> {
    let mut entry = DictionaryVolumeEntry {
        key: key.to_vec(),
        lexical_forms: Vec::new(),
        source_links: Vec::new(),
        source_glosses: Vec::new(),
        component_keys: Vec::new(),
        task_keys: Vec::new(),
        references: Vec::new(),
        operation_signatures: Vec::new(),
        definition: None,
    };
    let mut definition: Vec<[u16; WORDS_PER_CODELET]> = Vec::new();
    // Arguments and results attach to the signature that precedes them, exactly
    // as the encoder emits them.
    let mut pending_signature = false;
    let mut codelet_offset = 0usize;

    for sentence in sentences {
        // A definition is already-lowered ordinary Pyash, not a `gi`-subject
        // record. Copy its codelets verbatim instead of parsing them as a record
        // — re-lowering would not be the inverse of copying.
        let span = codelet_offset..codelet_offset + sentence.consumed as usize;
        codelet_offset = span.end;
        if is_entry_marker(sentence, key)? {
            continue;
        }
        if !is_record_sentence(sentence) {
            definition.extend_from_slice(&codelets[span]);
            continue;
        }
        let fields = match read_fields(sentence) {
            Ok(fields) => fields,
            Err(_) => {
                definition.extend_from_slice(&codelets[span]);
                continue;
            }
        };
        let cases: Vec<u16> = fields.iter().map(Field::case).collect();
        match (cases.as_slice(), fields.as_slice()) {
            (
                [ESSIVE, SOURCE, DESTINATION],
                [
                    Field::Text(_, language),
                    Field::Text(_, surface),
                    Field::Text(_, normalized),
                ],
            ) => {
                entry.lexical_forms.push(super::model::LexicalForm {
                    language: language.clone(),
                    surface: surface.clone(),
                    normalized: normalized.clone(),
                });
            }
            (
                [ESSIVE, SOURCE, DESTINATION, INSTRUMENTAL],
                [
                    Field::Text(_, dataset),
                    Field::Text(_, release),
                    Field::Text(_, identifier),
                    Field::Text(_, relation),
                ],
            ) => {
                entry.source_links.push(super::model::SourceLink {
                    dataset: dataset.clone(),
                    release: release.clone(),
                    identifier: identifier.clone(),
                    relation: relation.clone(),
                });
            }
            (
                [ESSIVE, SOURCE, DESTINATION, INSTRUMENTAL, COMITATIVE],
                [
                    Field::Text(_, language),
                    Field::Text(_, dataset),
                    Field::Text(_, release),
                    Field::Text(_, identifier),
                    Field::Text(_, text),
                ],
            ) => {
                entry.source_glosses.push(super::model::SourceGloss {
                    language: language.clone(),
                    text: text.clone(),
                    dataset: dataset.clone(),
                    release: release.clone(),
                    identifier: identifier.clone(),
                });
            }
            ([SOURCE], [Field::Vector(_, component)]) => {
                entry.component_keys.push(component.clone());
            }
            ([COMITATIVE], [Field::Vector(_, task)]) => {
                entry.task_keys.push(task.clone());
            }
            ([DESTINATION], [Field::Vector(_, reference)]) => {
                entry.references.push(reference.clone());
            }
            ([INSTRUMENTAL], [Field::Vector(_, dispatch)]) => {
                entry.operation_signatures.push(decode_signature(dispatch)?);
                pending_signature = true;
            }
            (
                [ESSIVE, SOURCE, DESTINATION],
                [
                    Field::Vector(_, slot),
                    Field::Text(_, label),
                    Field::Text(_, description),
                ],
            ) => {
                if !pending_signature {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation argument precedes its signature",
                    ));
                }
                let case_type = decode_slot(slot)?;
                // The dispatch vector already declared every argument slot, so
                // this row fills one of those placeholders rather than adding a
                // new argument. Pushing here doubled every signature's argument
                // list and left the originals unlabelled.
                let arguments = &mut entry
                    .operation_signatures
                    .last_mut()
                    .expect("signature present")
                    .arguments;
                let target = arguments
                    .iter_mut()
                    .find(|argument| {
                        argument.case_type == case_type && argument.tag_label.is_empty()
                    })
                    .ok_or_else(|| {
                        DictionaryVolumeError::InvalidEntry(
                            "operation argument descriptor has no matching slot in its dispatch",
                        )
                    })?;
                target.tag_label = label.clone();
                target.descriptive_specification = description.clone();
            }
            (
                [ESSIVE, DESTINATION, COMITATIVE],
                [
                    Field::Vector(_, noun_class),
                    Field::Text(_, label),
                    Field::Text(_, description),
                ],
            ) => {
                if !pending_signature {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation result precedes its signature",
                    ));
                }
                entry
                    .operation_signatures
                    .last_mut()
                    .expect("signature present")
                    .results
                    .push(OperationResult {
                        noun_class: noun_class.clone(),
                        tag_label: label.clone(),
                        descriptive_specification: description.clone(),
                    });
            }
            _ => {
                // Unknown sentences are already-lowered definition material.
                // Preserve their codelets so reading and writing remains lossless.
                definition.extend_from_slice(&codelets[span]);
            }
        }
    }
    if !definition.is_empty() {
        entry.definition = Some(definition);
    }
    Ok(entry)
}

fn is_entry_marker(sentence: &Sentence, key: &[u16]) -> Result<bool, DictionaryVolumeError> {
    let mut cursor = 0;
    let Ok(super::reader_codec::RecordSubject::Name(name)) =
        take_record_subject(sentence, &mut cursor)
    else {
        return Ok(false);
    };
    if name != key {
        return Ok(false);
    }
    let Ok(label) = take_text(&sentence.words, &mut cursor) else {
        return Ok(false);
    };
    Ok(label == "entry"
        && sentence.words.get(cursor) == Some(&ESSIVE)
        && sentence.words.get(cursor + 1) == Some(&REALIS)
        && cursor + 2 == sentence.words.len())
}
