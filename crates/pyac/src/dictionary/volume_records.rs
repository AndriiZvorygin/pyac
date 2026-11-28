use super::operation::{ArgumentSlot, OperationSignature};
use super::volume::{DictionaryMetadata, DictionaryVolumeError};
use super::wire::{
    Field, Subject, Value, encode_index_sentence_v5, encode_sentence, encode_text_sentence,
};
use super::words::{ACCUSATIVE, COMITATIVE, DESTINATION, ESSIVE, INSTRUMENTAL, LOCATIVE, SOURCE};
use super::{DictionaryEntry, DictionaryVolumeEntry};
use crate::WORDS_PER_CODELET;

pub(crate) const PROFILE_SUBJECT: [u16; 2] = [0x680b, 0x6c22]; // lyin kwon: machine-readable dictionary.
pub(super) const CONTENTS_SUBJECT: [u16; 2] = [0x8893, 0x2c30]; // dvis hnok.
pub(super) const INDEX_SUBJECT: [u16; 2] = [0xa92b, 0x28ea]; // lwat txik.
pub(super) const PROFILE_VERSION_V2: &str = "pyac-vliw-dictionary/2";
pub(super) const PROFILE_VERSION_V3: &str = "pyac-vliw-dictionary/3";
pub(super) const PROFILE_VERSION: &str = "pyac-vliw-dictionary/4";
pub(super) const PROFILE_VERSION_V5: &str = "pyac-vliw-dictionary/5";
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

fn text_field(case: u16, value: &str) -> Field<'_> {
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

pub(super) fn signature_words(
    signature: &OperationSignature,
) -> Result<Vec<u16>, DictionaryVolumeError> {
    let mut words = Vec::new();
    append_sequence(&mut words, &signature.verb)?;
    append_sequence(&mut words, &signature.mood)?;
    let count = u16::try_from(signature.arguments.len())
        .map_err(|_| DictionaryVolumeError::InvalidEntry("too many operation arguments"))?;
    words.push(count);
    for argument in &signature.arguments {
        append_argument_type(&mut words, &argument.case_type)?;
    }
    Ok(words)
}

fn append_sequence(output: &mut Vec<u16>, words: &[u16]) -> Result<(), DictionaryVolumeError> {
    output.push(u16::try_from(words.len()).map_err(|_| {
        DictionaryVolumeError::InvalidEntry("operation signature component exceeds 65535 words")
    })?);
    output.extend(words);
    Ok(())
}

fn append_argument_type(
    output: &mut Vec<u16>,
    key: &ArgumentSlot,
) -> Result<(), DictionaryVolumeError> {
    append_sequence(output, &key.grammatical_case)?;
    append_sequence(output, &key.noun_class)
}

pub(super) fn profile_records_v5(
    metadata: &DictionaryMetadata,
    entry_count: usize,
) -> Result<(Vec<[u16; WORDS_PER_CODELET]>, Vec<[u16; WORDS_PER_CODELET]>), DictionaryVolumeError> {
    let marker = sentence(
        PROFILE_SUBJECT.as_slice(),
        &[text_field(ACCUSATIVE, &metadata.kind)],
    )?;
    let revision = [metadata.revision as u16, (metadata.revision >> 16) as u16];
    let languages = metadata.languages.join(",");
    let metadata_record = sentence(
        PROFILE_SUBJECT.as_slice(),
        &[
            text_field(ACCUSATIVE, &metadata.title),
            vector_field(ESSIVE, &revision),
            text_field(SOURCE, &languages),
            text_field(DESTINATION, &metadata.normalization_policy),
            Field {
                grammatical_case: INSTRUMENTAL,
                value: Value::Uint16(0),
            },
            text_field(COMITATIVE, PROFILE_VERSION_V5),
            Field {
                grammatical_case: LOCATIVE,
                value: Value::Uint32(
                    u32::try_from(entry_count)
                        .map_err(|_| DictionaryVolumeError::TooManyCodelets)?,
                ),
            },
        ],
    )?;
    Ok((marker, metadata_record))
}

pub(super) fn encode_entry_v4(
    entry: &DictionaryVolumeEntry,
) -> Result<EncodedEntry, DictionaryVolumeError> {
    if entry.key.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry("key must be non-empty"));
    }
    if let Some(definition) = &entry.definition {
        if definition.is_empty() {
            return Err(DictionaryVolumeError::InvalidEntry(
                "an authored definition cannot be empty; omit it instead",
            ));
        }
        if definition.last().is_none_or(|codelet| codelet[0] & 1 == 0) {
            return Err(DictionaryVolumeError::InvalidEntry(
                "definition ends in an incomplete codelet group",
            ));
        }
    }
    let key = &entry.key;
    let mut output = Vec::new();
    for form in &entry.lexical_forms {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[
                text_field(ESSIVE, &form.language),
                text_field(SOURCE, &form.surface),
                text_field(DESTINATION, &form.normalized),
            ],
        )?);
    }
    for link in &entry.source_links {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[
                text_field(ESSIVE, &link.dataset),
                text_field(SOURCE, &link.release),
                text_field(DESTINATION, &link.identifier),
                text_field(INSTRUMENTAL, &link.relation),
            ],
        )?);
    }
    for gloss in &entry.source_glosses {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[
                text_field(ESSIVE, &gloss.language),
                text_field(SOURCE, &gloss.dataset),
                text_field(DESTINATION, &gloss.release),
                text_field(INSTRUMENTAL, &gloss.identifier),
                text_field(COMITATIVE, &gloss.text),
            ],
        )?);
    }
    for component in &entry.component_keys {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[vector_field(SOURCE, component)],
        )?);
    }
    for task in &entry.task_keys {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[vector_field(COMITATIVE, task)],
        )?);
    }
    for reference in &entry.references {
        output.extend(encode_sentence(
            Subject::Name(key),
            &[vector_field(DESTINATION, reference)],
        )?);
    }
    for signature in &entry.operation_signatures {
        let dispatch = signature_words(signature)?;
        output.extend(encode_sentence(
            Subject::Name(key),
            &[vector_field(INSTRUMENTAL, &dispatch)],
        )?);
        for argument in &signature.arguments {
            let mut key_words = Vec::new();
            append_argument_type(&mut key_words, &argument.case_type)?;
            output.extend(encode_sentence(
                Subject::Name(key),
                &[
                    vector_field(ESSIVE, &key_words),
                    text_field(SOURCE, &argument.tag_label),
                    text_field(DESTINATION, &argument.descriptive_specification),
                ],
            )?);
        }
        for result in &signature.results {
            output.extend(encode_sentence(
                Subject::Name(key),
                &[
                    vector_field(ESSIVE, &result.noun_class),
                    text_field(INSTRUMENTAL, &result.tag_label),
                    text_field(COMITATIVE, &result.descriptive_specification),
                ],
            )?);
        }
    }
    if let Some(definition) = &entry.definition {
        output.extend(definition.iter().copied());
    }
    if output.is_empty() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "entry must contain at least one sentence",
        ));
    }
    let descriptor = DictionaryEntry {
        key: key.clone(),
        codelet_start: 0,
        codelet_count: u32::try_from(output.len())
            .map_err(|_| DictionaryVolumeError::TooManyCodelets)?,
        lexical_forms: entry.lexical_forms.clone(),
        source_links: entry.source_links.clone(),
        task_keys: entry.task_keys.clone(),
        references: entry.references.clone(),
        operation_signatures: entry.operation_signatures.clone(),
    };
    Ok(EncodedEntry {
        entry: descriptor,
        codelets: output,
    })
}

pub(super) fn encode_entry_v5(
    entry: &DictionaryVolumeEntry,
) -> Result<EncodedEntry, DictionaryVolumeError> {
    let mut encoded = encode_entry_v4(entry)?;
    let marker =
        encode_index_sentence_v5(Subject::Name(&entry.key), &[text_field(ESSIVE, "entry")])?;
    let marker_count =
        u32::try_from(marker.len()).map_err(|_| DictionaryVolumeError::TooManyCodelets)?;
    encoded.codelets.splice(0..0, marker);
    encoded.entry.codelet_count = encoded
        .entry
        .codelet_count
        .checked_add(marker_count)
        .ok_or(DictionaryVolumeError::TooManyCodelets)?;
    Ok(encoded)
}
