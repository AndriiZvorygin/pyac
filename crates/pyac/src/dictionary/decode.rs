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
    ACCUSATIVE, CLAUSE_TAIL, COMITATIVE, DEFINITION, DEPENDENT_CLAUSE, DESTINATION, ESSIVE,
    GRAMMATICAL_FORM, INSTRUMENTAL, MOODS, NAME_TYPE, OPERATION_ARGUMENT, OPERATION_RESULT,
    OPERATION_SIGNATURE, REALIS, SEQUENCE_WAY_CASE, SOURCE, SOURCE_LINK, TASK, TRANSLATION,
    WORD_FORM,
};
use crate::WORDS_PER_CODELET;
use unicode_normalization::UnicodeNormalization;

#[path = "decode_fields.rs"]
mod fields;
use fields::{Field, decode_slot, is_record_sentence, read_fields};

/// Read every entry of a v8 volume into the editable model.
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
    if reader.profile_version() != super::volume_records::PROFILE_VERSION_V8
        && reader.profile_version() != super::volume_records::PROFILE_VERSION_V9
    {
        return Err(DictionaryVolumeError::InvalidEntry(
            "decode requires a pyac-vliw-dictionary/8 or /9 volume",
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
                "v8 entry block has no declaration",
            ))?;
        if super::reader_entries::v8_declaration_key(declaration)
            .map_err(|error| fail(error.to_string()))?
            .as_deref()
            != Some(key.as_slice())
        {
            return Err(DictionaryVolumeError::InvalidEntry(
                "v8 declaration key disagrees with its canonical offset",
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

/// Decode the v8 block rows. A declaration supplies the owner; every row is an
/// ownerless sentence whose final predicate names its record type.
pub(super) fn decode_entry(
    key: &[u16],
    _codelets: &[[u16; WORDS_PER_CODELET]],
    sentences: &[Sentence],
) -> Result<DictionaryVolumeEntry, DictionaryVolumeError> {
    let mut entry = DictionaryVolumeEntry {
        key: key.to_vec(),
        lexical_forms: Vec::new(),
        word_forms: Vec::new(),
        source_links: Vec::new(),
        source_glosses: Vec::new(),
        grammatical_forms: Vec::new(),
        task_keys: Vec::new(),
        references: Vec::new(),
        operation_signatures: Vec::new(),
        definition: None,
    };
    let mut pending_signature = false;
    let mut next_argument = 0usize;
    for sentence in sentences {
        if !is_record_sentence(sentence) {
            return Err(fail(format!(
                "entry row is not a typed data sentence: words={:04x?} boundaries={:?}",
                sentence.words, sentence.boundaries
            )));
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
            ([ACCUSATIVE], [Field::Vector(_, alternate)]) if predicate == WORD_FORM => {
                entry.word_forms.push(alternate.clone());
            }
            ([ACCUSATIVE], [Field::Word(_, grammatical_form)]) if predicate == GRAMMATICAL_FORM => {
                entry.grammatical_forms.push(*grammatical_form);
            }
            ([ESSIVE, ACCUSATIVE], [Field::Text(_, language), Field::Text(_, surface)])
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
                [ESSIVE, ACCUSATIVE, SEQUENCE_WAY_CASE],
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
            ([SOURCE], [Field::Clause(_, words, boundaries)])
                if predicate == OPERATION_SIGNATURE =>
            {
                entry
                    .operation_signatures
                    .push(decode_signature_sentence(&words, &boundaries)?);
                pending_signature = true;
                next_argument = 0;
            }
            (
                [SOURCE, INSTRUMENTAL],
                [Field::Clause(_, words, boundaries), Field::Text(_, handler)],
            ) if predicate == OPERATION_SIGNATURE => {
                let mut signature = decode_signature_sentence(&words, &boundaries)?;
                signature.rust_handler = Some(handler.clone());
                entry.operation_signatures.push(signature);
                pending_signature = true;
                next_argument = 0;
            }
            (
                [ESSIVE, SOURCE, DESTINATION],
                [
                    Field::Vector(_, slot),
                    Field::Text(_, _),
                    Field::Text(_, _),
                ],
            ) if predicate == OPERATION_ARGUMENT => {
                if !pending_signature {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation argument precedes its signature",
                    ));
                }
                let case_type = decode_slot(slot)?;
                let matching_argument = entry
                    .operation_signatures
                    .last_mut()
                    .expect("signature present")
                    .arguments
                    .iter()
                    .any(|argument| argument.case_type == case_type);
                if !matching_argument {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation argument descriptor has no matching slot in its dispatch",
                    ));
                }
                next_argument += 1;
            }
            ([ESSIVE, SOURCE], [Field::Text(_, label), Field::Text(_, description)])
                if predicate == OPERATION_ARGUMENT =>
            {
                if !pending_signature {
                    return Err(DictionaryVolumeError::InvalidEntry(
                        "operation argument precedes its signature",
                    ));
                }
                let _argument = entry
                    .operation_signatures
                    .last_mut()
                    .and_then(|signature| signature.arguments.get_mut(next_argument))
                    .ok_or(DictionaryVolumeError::InvalidEntry(
                        "operation argument descriptor has no matching signature slot",
                    ))?;
                let _ = (label, description);
                next_argument += 1;
            }
            ([ESSIVE], [Field::Text(_, noun_class)]) if predicate == OPERATION_RESULT => {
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
                        noun_class: parse_word_list(noun_class)?,
                    });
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
                    });
            }
            (
                [ESSIVE, INSTRUMENTAL, COMITATIVE],
                [
                    Field::Text(_, noun_class),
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
                        noun_class: parse_word_list(noun_class)?,
                    });
            }
            _ => {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "v8 row predicate and field cases do not describe a supported record",
                ));
            }
        }
    }
    Ok(entry)
}

/// Read the dispatch sentence itself: typed values with their case suffixes,
/// followed by the operation verb and mood.
fn decode_signature_sentence(
    words: &[u16],
    boundaries: &[bool],
) -> Result<super::operation::OperationSignature, DictionaryVolumeError> {
    if words.is_empty() || words.len() != boundaries.len() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation signature clause has invalid boundaries",
        ));
    }
    let mood = *words.last().expect("non-empty checked");
    if !MOODS.contains(&mood) {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation signature must end in a sentence mood",
        ));
    }

    let mut arguments = Vec::new();
    let mut start = 0usize;
    while start < words.len() - 1 {
        // Signature fields already give each word its role: type words continue
        // until the case suffix begins. No quote marker is part of the type.
        let mut case_start = start;
        while case_start < words.len() - 1
            && !pyac_vliw_core::text_encode::is_case(words[case_start])
        {
            case_start += 1;
        }
        if case_start >= words.len() - 1 {
            break;
        }
        let mut end = case_start;
        while end + 1 < words.len() - 1 && pyac_vliw_core::text_encode::is_case(words[end + 1]) {
            end += 1;
        }

        if case_start <= start {
            return Err(DictionaryVolumeError::InvalidEntry(
                "operation argument needs a typed value followed by its case",
            ));
        }
        let noun_class = &words[start..case_start];
        if noun_class
            .iter()
            .position(|word| *word == NAME_TYPE)
            .is_some_and(|name_tag| name_tag + 1 != noun_class.len())
        {
            return Err(DictionaryVolumeError::InvalidEntry(
                "operation signature name tag must follow its type words",
            ));
        }
        arguments.push(super::operation::OperationParameter {
            case_type: super::operation::ArgumentSlot {
                grammatical_case: words[case_start..=end].to_vec(),
                noun_class: noun_class.to_vec(),
            },
        });
        start = end + 1;
    }
    let verb = words[start..words.len() - 1].to_vec();
    if verb.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation signature has no verb",
        ));
    }
    Ok(super::operation::OperationSignature {
        verb,
        mood: vec![mood],
        arguments,
        results: Vec::new(),
        rust_handler: None,
    })
}

fn parse_word_list(text: &str) -> Result<Vec<u16>, DictionaryVolumeError> {
    let words = text
        .split_whitespace()
        .map(pyac_vliw_core::word_code::encode)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| {
            DictionaryVolumeError::InvalidEntry("operation result has an invalid Pyac word")
        })?;
    if words.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation result noun class is empty",
        ));
    }
    Ok(words)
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

#[cfg(test)]
mod operation_signature_tests {
    use super::*;

    #[test]
    fn signature_type_precedes_its_name_tag() {
        let word = |spelling| pyac_vliw_core::word_code::encode(spelling).unwrap();
        let words = [
            word("tyeh"),
            word("gi"),
            word("ma"),
            word("tyac"),
            word("tu"),
        ];
        let boundaries = [false; 5];

        let signature = decode_signature_sentence(&words, &boundaries).unwrap();
        assert_eq!(signature.arguments.len(), 1);
        assert_eq!(
            signature.arguments[0].case_type.noun_class,
            [word("tyeh"), word("gi")]
        );
        assert_eq!(signature.verb, [word("tyac")]);
    }

    #[test]
    fn signature_name_tag_must_follow_its_type_words() {
        let word = |spelling| pyac_vliw_core::word_code::encode(spelling).unwrap();
        let words = [
            word("gi"),
            word("tyeh"),
            word("ma"),
            word("tyac"),
            word("tu"),
        ];
        let boundaries = [false; 5];

        assert!(matches!(
            decode_signature_sentence(&words, &boundaries),
            Err(DictionaryVolumeError::InvalidEntry(reason))
                if reason == "operation signature name tag must follow its type words"
        ));
    }

    #[test]
    fn packed_vector_operation_signature_rows_are_rejected() {
        let word = |spelling| pyac_vliw_core::word_code::encode(spelling).unwrap();
        let dispatch = [
            1,
            word("tyac"),
            1,
            word("tu"),
            1,
            1,
            word("ma"),
            2,
            word("tyeh"),
            word("gi"),
        ];
        let mut words = vec![0x8e1d, dispatch.len() as u16];
        words.extend(dispatch);
        words.extend([
            INSTRUMENTAL,
            OPERATION_SIGNATURE[0],
            OPERATION_SIGNATURE[1],
            REALIS,
        ]);
        let mut boundaries = vec![false; words.len()];
        boundaries[words.len() - 4] = true;
        let final_boundary = boundaries.len() - 1;
        boundaries[final_boundary] = true;
        let row = Sentence {
            words,
            boundaries,
            consumed: 0,
        };

        assert!(
            decode_entry(&[word("tyac")], &[], &[row]).is_err(),
            "packed vector signature rows are no longer a dictionary representation"
        );
    }
}
