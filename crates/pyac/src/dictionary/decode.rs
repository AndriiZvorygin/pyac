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
use super::reader_codec::Sentence;
use super::volume::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
};
use super::words::{
    ACCUSATIVE, AT_INDEX, CLAUSE_TAIL, COMITATIVE, DEFINITION, DEPENDENT_CLAUSE, DESTINATION,
    ESSIVE, GRAMMAR_WORD, INSTRUMENTAL, OPERATION_ARGUMENT, OPERATION_RESULT, OPERATION_SIGNATURE,
    REALIS, SOURCE, SOURCE_LINK, TASK, TRANSLATION, WORD_FORM,
};
use crate::WORDS_PER_CODELET;
use unicode_normalization::UnicodeNormalization;

#[path = "decode_fields.rs"]
mod fields;
use fields::{Field, decode_signature, decode_slot, is_record_sentence, read_fields};

/// Read every entry of a v7 volume into the editable model.
///
/// **read**, Pyac key `tyac hkuc` (Open English WordNet 2025 `v:00628065-v`):
/// *"look at, interpret, and say out loud something that is written or printed"*.
/// This is the deserialize step, not `decode` —
/// `decode` is reserved for turning the coded volume into ordinary source text
/// (`hkom tyac`, *"convert code into ordinary language"*).
pub fn read_volume<R: Read + Seek>(source: R) -> Result<DictionaryVolume, DictionaryVolumeError> {
    Ok(read_volume_with_offsets(source)?.0)
}

pub(super) fn read_volume_with_offsets<R: Read + Seek>(
    source: R,
) -> Result<(DictionaryVolume, Vec<(Vec<u16>, u32)>), DictionaryVolumeError> {
    let mut reader = DictionaryFileReader::open(source).map_err(|error| fail(error.to_string()))?;
    if reader.profile_version() != super::volume_records::PROFILE_VERSION_V7 {
        return Err(DictionaryVolumeError::InvalidEntry(
            "decode requires a pyac-vliw-dictionary/7 volume",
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
        let declaration = sentences
            .first()
            .ok_or(DictionaryVolumeError::InvalidEntry(
                "v7 entry block has no declaration",
            ))?;
        if super::reader_entries::v7_declaration_key(declaration)
            .map_err(|error| fail(error.to_string()))?
            .as_deref()
            != Some(key.as_slice())
        {
            return Err(DictionaryVolumeError::InvalidEntry(
                "v7 declaration key disagrees with its canonical offset",
            ));
        }
        let declaration_codelets = declaration.consumed as usize;
        entries.push(decode_entry(
            key,
            &codelets[declaration_codelets..],
            &sentences[1..],
        )?);
    }
    Ok((DictionaryVolume { metadata, entries }, rows))
}

/// `DictionaryVolumeError` carries `&'static str` but reader errors are dynamic.
/// Decode failures are terminal — the caller reports and exits — so leaking the
/// message once is acceptable and keeps the public error type unchanged.
fn fail(message: String) -> DictionaryVolumeError {
    DictionaryVolumeError::InvalidEntry(Box::leak(message.into_boxed_str()))
}

/// Decode the v7 block rows. A declaration supplies the owner; every row is an
/// ownerless sentence whose final predicate names its record type.
pub(super) fn decode_entry(
    key: &[u16],
    _codelets: &[[u16; WORDS_PER_CODELET]],
    sentences: &[Sentence],
) -> Result<DictionaryVolumeEntry, DictionaryVolumeError> {
    let mut entry = DictionaryVolumeEntry {
        key: key.to_vec(),
        lexical_forms: Vec::new(),
        source_links: Vec::new(),
        source_glosses: Vec::new(),
        grammar_words: Vec::new(),
        task_keys: Vec::new(),
        references: Vec::new(),
        operation_signatures: Vec::new(),
        definition: None,
    };
    let mut pending_signature = false;
    for sentence in sentences {
        if !is_record_sentence(sentence) {
            return Err(DictionaryVolumeError::InvalidEntry(
                "v7 entry block contains a sentence that is not a typed data row",
            ));
        }
        if is_native_definition_row(sentence) {
            if entry.definition.is_some() {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "entry has more than one native definition row",
                ));
            }
            let body_words = native_definition_words(sentence)?;
            let body_text = super::glyph_words::spell_words(body_words);
            let (body, _) = super::source::encode_line(&body_text, 0)
                .map_err(|error| fail(error.to_string()))?;
            entry.definition = Some(body);
            continue;
        }

        let record = read_fields(sentence)?;
        let cases = record.fields.iter().map(Field::case).collect::<Vec<_>>();
        let fields = record.fields.as_slice();
        let predicate = record.predicate.as_slice();
        match (cases.as_slice(), fields) {
            ([SOURCE], [Field::Vector(_, alternate)]) if predicate == WORD_FORM => {
                let surface = spell_key_words(alternate)?;
                let normalized = surface.nfc().collect();
                entry.lexical_forms.push(super::model::LexicalForm {
                    language: "pyac".to_owned(),
                    surface,
                    normalized,
                });
            }
            ([ACCUSATIVE], [Field::Word(_, grammar_word)]) if predicate == GRAMMAR_WORD => {
                entry.grammar_words.push(*grammar_word);
            }
            ([ESSIVE, SOURCE], [Field::Text(_, language), Field::Text(_, surface)])
                if predicate == TRANSLATION && language != "pyac" =>
            {
                let normalized = surface.nfc().collect();
                entry.lexical_forms.push(super::model::LexicalForm {
                    language: language.clone(),
                    surface: surface.clone(),
                    normalized,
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
            ) if predicate == SOURCE_LINK => entry.source_links.push(super::model::SourceLink {
                dataset: dataset.clone(),
                release: release.clone(),
                identifier: identifier.clone(),
                relation: relation.clone(),
            }),
            (
                [ESSIVE, ACCUSATIVE, AT_INDEX],
                [
                    Field::Text(_, language),
                    Field::Text(_, text),
                    Field::Number(_, index),
                ],
            ) if predicate == DEFINITION => {
                let source_link = entry.source_links.get(usize::from(*index)).ok_or(
                    DictionaryVolumeError::InvalidEntry(
                        "source gloss atindex does not resolve to a source-link row",
                    ),
                )?;
                entry.source_glosses.push(super::model::SourceGloss {
                    language: language.clone(),
                    text: text.clone(),
                    dataset: source_link.dataset.clone(),
                    release: source_link.release.clone(),
                    identifier: source_link.identifier.clone(),
                });
            }
            ([COMITATIVE], [Field::Vector(_, task)]) if predicate == TASK => {
                entry.task_keys.push(task.clone());
            }
            ([DESTINATION], [Field::Vector(_, reference)]) if predicate == SOURCE_LINK => {
                entry.references.push(reference.clone());
            }
            ([INSTRUMENTAL], [Field::Vector(_, dispatch)]) if predicate == OPERATION_SIGNATURE => {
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
            ) if predicate == OPERATION_ARGUMENT => {
                if !pending_signature {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation argument precedes its signature",
                    ));
                }
                let case_type = decode_slot(slot)?;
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
                [ESSIVE, INSTRUMENTAL, COMITATIVE],
                [
                    Field::Vector(_, noun_class),
                    Field::Text(_, label),
                    Field::Text(_, description),
                ],
            ) if predicate == OPERATION_RESULT => {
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
                    "v7 row predicate and field cases do not describe a supported record",
                ));
            }
        }
    }
    Ok(entry)
}

fn spell_key_words(words: &[u16]) -> Result<String, DictionaryVolumeError> {
    if words.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "Pyac word form must contain at least one key word",
        ));
    }
    let mut spellings = Vec::with_capacity(words.len());
    for word in words {
        let mut bytes = [0u8; 8];
        let length = pyac_vliw_core::word_code::decode(*word, &mut bytes).map_err(|_| {
            DictionaryVolumeError::InvalidEntry("Pyac word form contains an unspellable key")
        })?;
        spellings.push(
            std::str::from_utf8(&bytes[..length])
                .map_err(|_| {
                    DictionaryVolumeError::InvalidEntry("Pyac word form contains invalid UTF-8")
                })?
                .to_owned(),
        );
    }
    Ok(spellings.join(" "))
}

fn is_native_definition_row(sentence: &Sentence) -> bool {
    let words = &sentence.words;
    let predicate_start = words.len().saturating_sub(1 + DEFINITION.len());
    words.first() == Some(&DEPENDENT_CLAUSE)
        && words.get(predicate_start..words.len().saturating_sub(1)) == Some(&DEFINITION[..])
        && words.last() == Some(&REALIS)
}

pub(super) fn native_definition_words(
    sentence: &Sentence,
) -> Result<&[u16], DictionaryVolumeError> {
    use super::words::MOODS;

    let words = &sentence.words;
    let predicate_start = words.len().saturating_sub(1 + DEFINITION.len());
    let close = (1..predicate_start)
        .rev()
        .find(|index| words[*index] == CLAUSE_TAIL && MOODS.contains(&words[index - 1]))
        .ok_or(DictionaryVolumeError::InvalidEntry(
            "native definition row has no closed Pyash clause",
        ))?;
    Ok(&words[1..close])
}
