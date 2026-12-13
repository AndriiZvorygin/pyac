//! Named after `dzak kyait` ("convert to a new faith", unique translation).
//! Pyac key: `dzak kyait`. Dictionary lookup: *change from one religion to another*.

use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

use crate::{WORDS_PER_CODELET, encode_pack};

use super::super::rule_book::{DictionaryVolumeEntry, DictionaryVolumeError};
use super::super::legal_record::signatureMark_words;
use super::super::data_arrangement_format::{Field, Subject, Value, encode_index_sentence_v5};
use super::super::spelling::{DESTINATION, ESSIVE, LOCATIVE, SOURCE};
use super::{INDEX_SCHEMA, definition_terms, normalise_surface};

pub fn encode_index_pack(
    volume_bytes: &[u8],
    entries: &[DictionaryVolumeEntry],
    offsets: &[u32],
) -> Result<Vec<u8>, DictionaryVolumeError> {
    if entries.len() != offsets.len() {
        return Err(DictionaryVolumeError::InvalidMetadata(
            "sidecar offset count does not match entries",
        ));
    }
    let mut codelets = Vec::<[u16; WORDS_PER_CODELET]>::new();
    let digest = Sha256::digest(volume_bytes);
    let digest = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    codelets.extend(encode_index_sentence_v5(
        Subject::Text("source-sha256"),
        &[Field {
            grammatical_case: LOCATIVE,
            value: Value::Text(&digest),
        }],
    )?);
    codelets.extend(encode_index_sentence_v5(
        Subject::Text("index-schema"),
        &[Field {
            grammatical_case: LOCATIVE,
            value: Value::Text(INDEX_SCHEMA),
        }],
    )?);

    let mut canonical = entries.iter().zip(offsets).collect::<Vec<_>>();
    canonical.sort_unstable_by(|left, right| left.0.identifier.cmp(&right.0.identifier));
    for (entry, offset) in canonical {
        codelets.extend(encode_index_sentence_v5(
            Subject::Name(&entry.identifier),
            &[Field {
                grammatical_case: LOCATIVE,
                value: Value::Uint32(*offset),
            }],
        )?);
    }

    let mut surfaces = BTreeMap::<(Vec<u16>, String), BTreeSet<Vec<u16>>>::new();
    let mut sources = BTreeMap::<(String, String, String), BTreeSet<Vec<u16>>>::new();
    let mut relations = BTreeMap::<(String, String, String, String), BTreeSet<Vec<u16>>>::new();
    let mut definitions = BTreeMap::<(String, String), BTreeSet<Vec<u16>>>::new();
    let mut operations = BTreeMap::<Vec<u16>, BTreeSet<Vec<u16>>>::new();
    for entry in entries {
        // Index both regular translations and unique translations.
        for form in entry.translation.iter().chain(entry.unique_translation.iter()) {
            // Recompute from the editable surface. A user may change that text
            // without updating the cached normalized field in the same sentence.
            let normalized = normalise_surface(&form.language, &form.surface);
            surfaces
                .entry((normalized.encode_utf16().collect(), form.language.clone()))
                .or_default()
                .insert(entry.identifier.clone());
        }
        for word_form in &entry.word_form {
            if let Some(surface) = super::linguisticCommunicationProcess_word_form_surface(word_form) {
                let normalized = normalise_surface("pyac", &surface);
                surfaces
                    .entry((normalized.encode_utf16().collect(), "pyac".to_owned()))
                    .or_default()
                    .insert(entry.identifier.clone());
            }
        }
        for grammatical_form in &entry.grammatical_form {
            if let Some(surface) = super::linguisticCommunicationProcess_word_form_surface(&[*grammatical_form]) {
                surfaces
                    .entry((
                        normalise_surface("pyac", &surface).encode_utf16().collect(),
                        "pyac".to_owned(),
                    ))
                    .or_default()
                    .insert(entry.identifier.clone());
            }
        }
        for link in &entry.source_links {
            sources
                .entry((
                    link.identifier.clone(),
                    link.dataset.clone(),
                    link.release.clone(),
                ))
                .or_default()
                .insert(entry.identifier.clone());
            relations
                .entry((
                    link.identifier.clone(),
                    link.dataset.clone(),
                    link.release.clone(),
                    link.relation.clone(),
                ))
                .or_default()
                .insert(entry.identifier.clone());
        }
        for gloss in &entry.source_glosses {
            for term in definition_terms(&gloss.text) {
                definitions
                    .entry((term, gloss.language.clone()))
                    .or_default()
                    .insert(entry.identifier.clone());
            }
        }
        for signature in &entry.operation_signatures {
            operations
                .entry(signatureMark_words(signature)?)
                .or_default()
                .insert(entry.identifier.clone());
        }
    }

    for ((surface, language), keys) in surfaces {
        let surface = String::from_utf16(&surface)
            .map_err(|_| DictionaryVolumeError::InvalidEntry("surface has invalid UTF-16"))?;
        let fields = [Field {
            grammatical_case: ESSIVE,
            value: Value::Text(&language),
        }];
        codelets.extend(encode_posting_codeStrip(
            Subject::Text(&surface),
            &fields,
            &keys,
        )?);
    }
    for ((identifier, dataset, release), keys) in sources {
        let fields = [
            Field {
                grammatical_case: ESSIVE,
                value: Value::Text(&dataset),
            },
            Field {
                grammatical_case: SOURCE,
                value: Value::Text(&release),
            },
        ];
        codelets.extend(encode_posting_codeStrip(
            Subject::Text(&identifier),
            &fields,
            &keys,
        )?);
    }
    for ((identifier, dataset, release, relation), keys) in relations {
        let fields = [
            Field {
                grammatical_case: ESSIVE,
                value: Value::Text(&dataset),
            },
            Field {
                grammatical_case: SOURCE,
                value: Value::Text(&release),
            },
            Field {
                grammatical_case: DESTINATION,
                value: Value::Text(&relation),
            },
        ];
        codelets.extend(encode_posting_codeStrip(
            Subject::Text(&identifier),
            &fields,
            &keys,
        )?);
    }
    for ((term, language), keys) in definitions {
        let fields = [
            Field {
                grammatical_case: ESSIVE,
                value: Value::Text(&language),
            },
            Field {
                grammatical_case: DESTINATION,
                value: Value::Text("definition-term"),
            },
        ];
        codelets.extend(encode_posting_codeStrip(Subject::Text(&term), &fields, &keys)?);
    }
    for (signature, keys) in operations {
        codelets.extend(encode_posting_codeStrip(
            Subject::Uint16Vector(&signature),
            &[],
            &keys,
        )?);
    }
    Ok(encode_pack(&codelets).map_err(DictionaryVolumeError::Pack)?)
}

/// Encode sidecar posting keys as **code-strip** rows (Pyac identifier
/// `hkom traf`, "code-strip"): each row frames a count plus a batch of
/// length-prefixed posting keys, chunked to stay under the per-row limit.
fn encode_posting_codeStrip(
    subject: Subject<'_>,
    prefix_fields: &[Field<'_>],
    keys: &BTreeSet<Vec<u16>>,
) -> Result<Vec<[u16; WORDS_PER_CODELET]>, DictionaryVolumeError> {
    let mut output = Vec::new();
    let mut chunk = Vec::<u16>::new();
    let mut count = 0u16;
    for key in keys {
        let length = u16::try_from(key.len())
            .map_err(|_| DictionaryVolumeError::InvalidEntry("key exceeds 65535 words"))?;
        if key.is_empty() {
            return Err(DictionaryVolumeError::InvalidEntry(
                "sidecar posting key must be non-empty",
            ));
        }
        if !chunk.is_empty() && chunk.len() + key.len() + 1 > 60_000 {
            output.extend(encode_posting_chunk(subject, prefix_fields, count, &chunk)?);
            chunk.clear();
            count = 0;
        }
        if key.len() + 2 > 60_000 {
            return Err(DictionaryVolumeError::InvalidEntry(
                "one sidecar posting key exceeds the row limit",
            ));
        }
        chunk.push(length);
        chunk.extend_from_slice(key);
        count = count
            .checked_add(1)
            .ok_or(DictionaryVolumeError::TooManyCodelets)?;
    }
    if count > 0 {
        output.extend(encode_posting_chunk(subject, prefix_fields, count, &chunk)?);
    }
    Ok(output)
}

fn encode_posting_chunk(
    subject: Subject<'_>,
    prefix_fields: &[Field<'_>],
    count: u16,
    framed_keys: &[u16],
) -> Result<Vec<[u16; WORDS_PER_CODELET]>, DictionaryVolumeError> {
    let mut postings = Vec::with_capacity(framed_keys.len() + 1);
    postings.push(count);
    postings.extend_from_slice(framed_keys);
    let mut fields = prefix_fields.to_vec();
    fields.push(Field {
        grammatical_case: LOCATIVE,
        value: Value::Uint16Vector(&postings),
    });
    Ok(encode_index_sentence_v5(subject, &fields)?)
}
