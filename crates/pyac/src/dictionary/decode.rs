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
//! input bytes. `tests/dictionary_roundtrip.rs` asserts that; do not build an
//! edit command on this without it passing, because a lossy decode corrupts
//! every entry it touches and reports success.

use std::io::{Read, Seek};

use super::operation::{ArgumentSlot, OperationParameter, OperationResult, OperationSignature};
use super::reader::DictionaryFileReader;
use super::reader_codec::{Sentence, take_record_subject, take_text, take_uint32, take_vector};
use super::volume::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
};
use super::words::{COMITATIVE, DESTINATION, ESSIVE, INSTRUMENTAL, MOODS, SOURCE};
use crate::WORDS_PER_CODELET;

/// Read every entry of a v4 volume into the editable model.
///
/// **read**, Pyac key `tyac` (`pyash dict from pyac tyac`): *"interpret something
/// that is written or printed"*. This is the deserialize step, not `decode` —
/// `decode` is reserved for turning the coded volume into ordinary source text
/// (`hkom tyac`, *"convert code into ordinary language"*).
pub fn read_volume<R: Read + Seek>(source: R) -> Result<DictionaryVolume, DictionaryVolumeError> {
    let mut reader = DictionaryFileReader::open(source).map_err(|error| fail(error.to_string()))?;
    if reader.profile_version() != super::volume_records::PROFILE_VERSION {
        return Err(DictionaryVolumeError::InvalidEntry(
            "decode requires a pyac-vliw-dictionary/4 volume",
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
    Ok(DictionaryVolume { metadata, entries })
}

/// `DictionaryVolumeError` carries `&'static str` but reader errors are dynamic.
/// Decode failures are terminal — the caller reports and exits — so leaking the
/// message once is acceptable and keeps the public error type unchanged.
fn fail(message: String) -> DictionaryVolumeError {
    DictionaryVolumeError::InvalidEntry(Box::leak(message.into_boxed_str()))
}

/// One field of a record: a value and the case word that names its role.
pub(super) enum Field {
    Text(u16, String),
    Vector(u16, Vec<u16>),
    Uint32(u16, #[allow(dead_code)] u32),
}

impl Field {
    fn case(&self) -> u16 {
        match self {
            Field::Text(case, _) | Field::Vector(case, _) | Field::Uint32(case, _) => *case,
        }
    }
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
        if !is_record_sentence(sentence) {
            definition.extend_from_slice(&codelets[span]);
            continue;
        }
        let fields = read_fields(sentence)?;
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
                return Err(DictionaryVolumeError::InvalidEntry(
                    "entry sentence does not match any record shape",
                ));
            }
        }
    }
    if !definition.is_empty() {
        entry.definition = Some(definition);
    }
    Ok(entry)
}

/// Whether a sentence is a dictionary record rather than part of an authored
/// definition.
///
/// A record ends in a mood and has at least one case boundary. It used to test for
/// the `wo` quote at position 0, which no longer works: `wo` is written only for a
/// key that spells grammar, so an ordinary record does not carry it and every record
/// would read as a definition body.
///
/// The authored-definition shape this distinguishes is already unused by the
/// reference volume — definitions are `la … ko` clauses inside a record — so the test
/// only has to be sound for the records that exist.
pub(super) fn is_record_sentence(sentence: &Sentence) -> bool {
    let Some(&last) = sentence.words.last() else {
        return false;
    };
    is_mood(last) && sentence.boundaries.iter().any(|boundary| *boundary)
}

/// Read every `value, case` pair in a sentence, after the subject.
///
/// The layout the encoder writes is: subject, `na`, then a value followed by the
/// case word that names it, repeated, then the verb and the mood. The verb and
/// mood are not fields.
///
/// # The verb is a span, not the word `hwus`
///
/// A record's verb may be several words — `hyif hwus` is "is front matter" — and it
/// may be zero words, which is a copula. So the field list ends at the **last case
/// boundary**, and everything after it up to the mood is the verb, whatever it
/// spells. Stopping at `TEXT_VERB` was wrong twice over: it assumed every verb is
/// `hwus`, and a record whose verb *ended* in `hwus` made it parse `hyif` as a
/// field value.
///
/// The boundary bitmap already states where fields end, so this reads it rather
/// than guessing from the words.
pub(super) fn read_fields(sentence: &Sentence) -> Result<Vec<Field>, DictionaryVolumeError> {
    let words = &sentence.words;
    let mut cursor = 0;
    take_record_subject(sentence, &mut cursor).map_err(|error| fail(error.to_string()))?;
    // The subject's closing `na` is the last boundary before the fields begin.
    //
    // The fields end at the last boundary that is not the final mood. Everything
    // between that and the mood is the verb, and may be empty.
    let field_end = sentence
        .boundaries
        .iter()
        .enumerate()
        .rev()
        .skip(1) // the final boundary is the mood
        .find(|(_, boundary)| **boundary)
        .map(|(index, _)| index + 1)
        .unwrap_or(cursor);
    let mut fields = Vec::new();
    while cursor < field_end {
        let value = read_value(words, &mut cursor)?;
        let case = *words
            .get(cursor)
            .ok_or_else(|| fail("record field has no case word".to_owned()))?;
        cursor += 1;
        fields.push(match value {
            Value::Text(text) => Field::Text(case, text),
            Value::Vector(vector) => Field::Vector(case, vector),
            Value::Uint32(number) => Field::Uint32(case, number),
        });
    }
    // Everything from here to the mood is the verb; it is not a field and the
    // caller does not need its words, only that the record ends in a mood.
    expect_mood_end(words).map_err(|error| fail(format!("{error}; record was {words:04x?}")))?;
    Ok(fields)
}

/// Whether `word` closes a sentence.
///
/// `hwus` is **not** here: it is the text verb, and a record's verb may be any word
/// or none.
fn is_mood(word: u16) -> bool {
    MOODS.contains(&word)
}

/// Require the sentence to end in a mood.
fn expect_mood_end(words: &[u16]) -> Result<(), DictionaryVolumeError> {
    match words.last() {
        Some(&last) if is_mood(last) => Ok(()),
        _ => Err(DictionaryVolumeError::InvalidEntry(
            "record does not end in a mood",
        )),
    }
}

enum Value {
    Text(String),
    Vector(Vec<u16>),
    Uint32(u32),
}

fn read_value(words: &[u16], cursor: &mut usize) -> Result<Value, DictionaryVolumeError> {
    let header = *words
        .get(*cursor)
        .ok_or_else(|| fail("record field is truncated".to_owned()))?;
    // A text literal is its own header word; a uint16 vector is a quote header
    // with sort 4 and two-byte scalars; anything else is a plain uint32 quote.
    // Deciding from the header keeps the readers as the only validators.
    if header == super::words::TEXT_QUOTE {
        return take_text(words, cursor)
            .map(Value::Text)
            .map_err(|error| fail(error.to_string()));
    }
    let quote = crate::literal::decode_quote_header(header);
    let is_uint16_vector = quote.is_some_and(|item| item.sort == 4 && item.scalar_bytes == 2);
    if is_uint16_vector {
        return take_vector(words, cursor)
            .map(Value::Vector)
            .map_err(|error| fail(error.to_string()));
    }
    take_uint32(words, cursor)
        .map(Value::Uint32)
        .map_err(|error| fail(error.to_string()))
}

fn decode_signature(dispatch: &[u16]) -> Result<OperationSignature, DictionaryVolumeError> {
    let mut cursor = 0;
    let verb = take_sequence(dispatch, &mut cursor)?;
    let mood = take_sequence(dispatch, &mut cursor)?;
    let count = *dispatch
        .get(cursor)
        .ok_or_else(|| fail("signature has no argument count".to_owned()))?
        as usize;
    cursor += 1;
    let mut arguments = Vec::with_capacity(count);
    for _ in 0..count {
        let case = take_sequence(dispatch, &mut cursor)?;
        let noun_class = take_sequence(dispatch, &mut cursor)?;
        arguments.push(OperationParameter {
            case_type: ArgumentSlot {
                grammatical_case: case,
                noun_class,
            },
            tag_label: String::new(),
            descriptive_specification: String::new(),
        });
    }
    if cursor != dispatch.len() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation signature dispatch has trailing words",
        ));
    }
    Ok(OperationSignature {
        verb,
        mood,
        arguments,
        results: Vec::new(),
    })
}

/// An argument's descriptor packs the case sequence then the noun-class sequence,
/// each length-prefixed.
fn decode_slot(slot: &[u16]) -> Result<ArgumentSlot, DictionaryVolumeError> {
    let mut cursor = 0;
    let grammatical_case = take_sequence(slot, &mut cursor)?;
    let noun_class = take_sequence(slot, &mut cursor)?;
    if cursor != slot.len() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation argument descriptor has trailing words",
        ));
    }
    Ok(ArgumentSlot {
        grammatical_case,
        noun_class,
    })
}

fn take_sequence(words: &[u16], cursor: &mut usize) -> Result<Vec<u16>, DictionaryVolumeError> {
    let count = *words
        .get(*cursor)
        .ok_or_else(|| fail("sequence has no length prefix".to_owned()))? as usize;
    *cursor += 1;
    let end = cursor
        .checked_add(count)
        .ok_or_else(|| fail("sequence length overflows".to_owned()))?;
    let values = words
        .get(*cursor..end)
        .ok_or_else(|| fail("sequence is truncated".to_owned()))?
        .to_vec();
    *cursor = end;
    Ok(values)
}
