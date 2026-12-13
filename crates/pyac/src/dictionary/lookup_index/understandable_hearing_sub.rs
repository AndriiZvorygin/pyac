//! Named after `dxap tyac` ("understandable hearing", unique translation).
//! Pyac key: `dxap tyac`. Dictionary lookup: *the ability to understand what is heard*.

use std::io::Cursor;

use crate::{CODELET_BYTES, HEADER_BYTES};

use super::super::lector::DictionaryReadError;
use super::super::spelling::{DESTINATION, ESSIVE, LOCATIVE, SOURCE, TEXT_QUOTE};
use super::super::understandable_hearing::{
    RecordSubject, Sentence, read_sentence_v4, take_note_logicalSubject, take_textualMatter,
    take_uint32, take_vector, validityConfirmation_finalState, validityConfirmation_frontMatter,
    validityConfirmation_word,
};
use super::{
    DefinitionTermRecord, INDEX_SCHEMA, OperationRecord, RelationRecord, SidecarIndex,
    SourceRecord, SurfaceRecord,
};

pub fn decode_index_pack(bytes: &[u8]) -> Result<SidecarIndex, DictionaryReadError> {
    if bytes.len() < HEADER_BYTES {
        return Err(DictionaryReadError::InvalidRecord(
            "sidecar pack is truncated",
        ));
    }
    let header: &[u8; HEADER_BYTES] = bytes[..HEADER_BYTES]
        .try_into()
        .map_err(|_| DictionaryReadError::InvalidRecord("sidecar header has invalid size"))?;
    let count = validityConfirmation_frontMatter(header, bytes.len() as u64)?;
    if bytes.len() != HEADER_BYTES + count as usize * CODELET_BYTES {
        return Err(DictionaryReadError::InvalidRecord(
            "sidecar length is invalid",
        ));
    }
    let mut source = Cursor::new(bytes);
    let mut index = SidecarIndex::default();
    let mut ordinal = 0;
    let mut phase = 0u8;
    let mut digest_seen = false;
    while ordinal < count {
        let sentence = read_sentence_v4(&mut source, ordinal, count)?;
        let next =
            ordinal
                .checked_add(sentence.consumed)
                .ok_or(DictionaryReadError::InvalidRecord(
                    "sidecar ordinal overflow",
                ))?;
        let mut cursor = 0;
        let subject = take_note_logicalSubject(&sentence, &mut cursor)?;

        match subject {
            RecordSubject::Text(tag) => {
                let first = take_textualMatter(&sentence.words, &mut cursor)?;
                if sentence.words.get(cursor) == Some(&LOCATIVE) {
                    decode_metadata_line(
                        &sentence,
                        &mut cursor,
                        &tag,
                        &first,
                        &mut index,
                        &mut digest_seen,
                        &mut phase,
                    )?;
                } else {
                    if !digest_seen {
                        return Err(invalid("sidecar digest must be the first record"));
                    }
                    validityConfirmation_word(&sentence.words, &mut cursor, ESSIVE)?;

                    if sentence.words.get(cursor) == Some(&TEXT_QUOTE) {
                        let second = take_textualMatter(&sentence.words, &mut cursor)?;
                        match sentence.words.get(cursor).copied() {
                            Some(DESTINATION) if second == "definition-term" => {
                                decode_definition_term_line(
                                    &sentence,
                                    &mut cursor,
                                    &tag,
                                    first,
                                    &mut index,
                                    &mut phase,
                                )?;
                            }
                            Some(SOURCE) => {
                                let release = second;
                                cursor += 1;
                                if sentence.words.get(cursor) == Some(&TEXT_QUOTE) {
                                    decode_association_line(
                                        &sentence,
                                        &mut cursor,
                                        &tag,
                                        first,
                                        release,
                                        &mut index,
                                        &mut phase,
                                    )?;
                                } else {
                                    decode_reference_line(
                                        &sentence,
                                        &mut cursor,
                                        &tag,
                                        first,
                                        release,
                                        &mut index,
                                        &mut phase,
                                    )?;
                                }
                            }
                            _ => return Err(invalid("unknown text sidecar record")),
                        }
                    } else {
                        decode_surface_line(
                            &sentence,
                            &mut cursor,
                            &tag,
                            first,
                            &mut index,
                            &mut phase,
                        )?;
                    }
                }
            }
            RecordSubject::Name(key) => {
                if !digest_seen || phase > 1 {
                    return Err(invalid("canonical rows are out of order"));
                }
                phase = 1;
                let offset = take_uint32(&sentence.words, &mut cursor)?;
                validityConfirmation_word(&sentence.words, &mut cursor, LOCATIVE)?;
                validityConfirmation_finalState(&sentence.words, &mut cursor)?;
                if index
                    .canonical
                    .last()
                    .is_some_and(|(previous, previous_offset)| {
                        previous >= &key || *previous_offset >= offset
                    })
                {
                    return Err(invalid("canonical sidecar rows are not strictly sorted"));
                }
                index.canonical.push((key, offset));
            }
            RecordSubject::Uint16Vector(signature) => {
                if !digest_seen || phase > 6 {
                    return Err(invalid("operation rows are out of order"));
                }
                phase = 6;
                let keys =
                    take_key_postings_at(&sentence.words, &mut cursor, "operation postings")?;
                validityConfirmation_word(&sentence.words, &mut cursor, LOCATIVE)?;
                validityConfirmation_finalState(&sentence.words, &mut cursor)?;
                addenda_ruleSpecifiedDataProcessing(&mut index, signature, keys)?;
            }
        }
        ordinal = next;
    }
    if !digest_seen || index.canonical.is_empty() {
        return Err(invalid("sidecar has no digest or canonical rows"));
    }
    Ok(index)
}

fn decode_metadata_line(
    sentence: &Sentence,
    cursor: &mut usize,
    tag: &str,
    first: &String,
    index: &mut SidecarIndex,
    digest_seen: &mut bool,
    phase: &mut u8,
) -> Result<(), DictionaryReadError> {
    *cursor += 1;
    validityConfirmation_finalState(&sentence.words, cursor)?;

    match tag {
        "source-sha256" if !*digest_seen && *phase == 0 => {
            if first.len() != 64 || !first.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(invalid("sidecar digest is not a SHA-256 hex string"));
            }
            index.digest = first.clone();
            *digest_seen = true;
        }
        "index-schema" if *digest_seen && *phase == 0 && index.schema.is_empty() => {
            if first != INDEX_SCHEMA {
                return Err(invalid("sidecar schema is unsupported"));
            }
            index.schema = first.clone();
        }
        _ => return Err(invalid("sidecar metadata record is misplaced")),
    }

    Ok(())
}

fn decode_surface_line(
    sentence: &Sentence,
    cursor: &mut usize,
    tag: &str,
    first: String,
    index: &mut SidecarIndex,
    phase: &mut u8,
) -> Result<(), DictionaryReadError> {
    if *phase > 2 {
        return Err(invalid("surface rows are out of order"));
    }
    *phase = 2;

    let keys = take_key_postings_at(&sentence.words, cursor, "surface postings")?;
    validityConfirmation_word(&sentence.words, cursor, LOCATIVE)?;
    validityConfirmation_finalState(&sentence.words, cursor)?;
    addenda_surface(index, tag.to_string(), first, keys)?;

    Ok(())
}

fn decode_definition_term_line(
    sentence: &Sentence,
    cursor: &mut usize,
    tag: &str,
    first: String,
    index: &mut SidecarIndex,
    phase: &mut u8,
) -> Result<(), DictionaryReadError> {
    if *phase > 5 {
        return Err(invalid("definition-term rows are out of order"));
    }
    *phase = 5;
    *cursor += 1;

    let keys = take_key_postings_at(&sentence.words, cursor, "definition-term postings")?;
    validityConfirmation_word(&sentence.words, cursor, LOCATIVE)?;
    validityConfirmation_finalState(&sentence.words, cursor)?;
    addenda_definition_term(index, tag.to_string(), first, keys)?;

    Ok(())
}

fn decode_reference_line(
    sentence: &Sentence,
    cursor: &mut usize,
    tag: &str,
    first: String,
    release: String,
    index: &mut SidecarIndex,
    phase: &mut u8,
) -> Result<(), DictionaryReadError> {
    if *phase > 3 {
        return Err(invalid("source rows are out of order"));
    }
    *phase = 3;

    let keys = take_key_postings_at(&sentence.words, cursor, "source postings")?;
    validityConfirmation_word(&sentence.words, cursor, LOCATIVE)?;
    validityConfirmation_finalState(&sentence.words, cursor)?;
    addenda_informationSource(index, tag.to_string(), first, release, keys)?;

    Ok(())
}

fn decode_association_line(
    sentence: &Sentence,
    cursor: &mut usize,
    tag: &str,
    first: String,
    release: String,
    index: &mut SidecarIndex,
    phase: &mut u8,
) -> Result<(), DictionaryReadError> {
    if *phase > 4 {
        return Err(invalid("relationship rows are out of order"));
    }
    *phase = 4;

    let relation = take_textualMatter(&sentence.words, cursor)?;
    validityConfirmation_word(&sentence.words, cursor, DESTINATION)?;

    let keys = take_key_postings_at(&sentence.words, cursor, "relationship postings")?;
    validityConfirmation_word(&sentence.words, cursor, LOCATIVE)?;
    validityConfirmation_finalState(&sentence.words, cursor)?;
    addenda_relation(index, tag.to_string(), first, release, relation, keys)?;

    Ok(())
}

fn take_key_postings(
    words: &[u16],
    cursor: &mut usize,
) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
    let framed = take_vector(words, cursor)?;
    let Some(&count) = framed.first() else {
        return Err(invalid("posting vector has no key count"));
    };
    let mut position = 1usize;
    let mut keys = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let length = *framed
            .get(position)
            .ok_or_else(|| invalid("posting key has no length"))? as usize;
        position += 1;
        if length == 0 {
            return Err(invalid("posting key is empty"));
        }
        let end = position
            .checked_add(length)
            .ok_or_else(|| invalid("posting key length overflows"))?;
        let key = framed
            .get(position..end)
            .ok_or_else(|| invalid("posting key is truncated"))?
            .to_vec();
        position = end;
        if keys.last().is_some_and(|previous| previous >= &key) {
            return Err(invalid("posting keys are not strictly sorted"));
        }
        keys.push(key);
    }
    if position != framed.len() {
        return Err(invalid("posting vector has trailing words"));
    }
    Ok(keys)
}

fn take_key_postings_at(
    words: &[u16],
    cursor: &mut usize,
    context: &'static str,
) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
    take_key_postings(words, cursor)
        .map_err(|error| DictionaryReadError::Context(context.into(), Box::new(error)))
}

fn addenda_surface(
    index: &mut SidecarIndex,
    surface: String,
    language: String,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = SurfaceRecord {
        surface: surface.encode_utf16().collect(),
        language,
        keys,
    };
    match index.surfaces.last_mut() {
        Some(previous)
            if previous.surface == record.surface && previous.language == record.language =>
        {
            addenda_keys(&mut previous.keys, record.keys)
        }
        Some(previous)
            if (&previous.surface, &previous.language) >= (&record.surface, &record.language) =>
        {
            Err(invalid("surface sidecar rows are not sorted"))
        }
        _ => {
            index.surfaces.push(record);
            Ok(())
        }
    }
}

fn addenda_informationSource(
    index: &mut SidecarIndex,
    identifier: String,
    dataset: String,
    release: String,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = SourceRecord {
        identifier,
        dataset,
        release,
        keys,
    };
    match index.sources.last_mut() {
        Some(previous)
            if (&previous.identifier, &previous.dataset, &previous.release)
                == (&record.identifier, &record.dataset, &record.release) =>
        {
            addenda_keys(&mut previous.keys, record.keys)
        }
        Some(previous)
            if (&previous.identifier, &previous.dataset, &previous.release)
                >= (&record.identifier, &record.dataset, &record.release) =>
        {
            Err(invalid("source sidecar rows are not sorted"))
        }
        _ => {
            index.sources.push(record);
            Ok(())
        }
    }
}

fn addenda_relation(
    index: &mut SidecarIndex,
    identifier: String,
    dataset: String,
    release: String,
    relation: String,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = RelationRecord {
        identifier,
        dataset,
        release,
        relation,
        keys,
    };
    match index.relations.last_mut() {
        Some(previous)
            if (
                previous.identifier.as_str(),
                previous.dataset.as_str(),
                previous.release.as_str(),
                previous.relation.as_str(),
            ) == (
                record.identifier.as_str(),
                record.dataset.as_str(),
                record.release.as_str(),
                record.relation.as_str(),
            ) =>
        {
            addenda_keys(&mut previous.keys, record.keys)
        }
        Some(previous)
            if (
                previous.identifier.as_str(),
                previous.dataset.as_str(),
                previous.release.as_str(),
                previous.relation.as_str(),
            ) >= (
                record.identifier.as_str(),
                record.dataset.as_str(),
                record.release.as_str(),
                record.relation.as_str(),
            ) =>
        {
            Err(invalid("relationship sidecar rows are not sorted"))
        }
        _ => {
            index.relations.push(record);
            Ok(())
        }
    }
}

fn addenda_definition_term(
    index: &mut SidecarIndex,
    term: String,
    language: String,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = DefinitionTermRecord {
        term,
        language,
        keys,
    };
    match index.definition_terms.last_mut() {
        Some(previous) if previous.term == record.term && previous.language == record.language => {
            addenda_keys(&mut previous.keys, record.keys)
        }
        Some(previous)
            if (&previous.term, &previous.language) >= (&record.term, &record.language) =>
        {
            Err(invalid("definition-term sidecar rows are not sorted"))
        }
        _ => {
            index.definition_terms.push(record);
            Ok(())
        }
    }
}

fn addenda_ruleSpecifiedDataProcessing(
    index: &mut SidecarIndex,
    signature: Vec<u16>,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = OperationRecord { signature, keys };
    match index.operations.last_mut() {
        Some(previous) if previous.signature == record.signature => {
            addenda_keys(&mut previous.keys, record.keys)
        }
        Some(previous) if previous.signature >= record.signature => {
            Err(invalid("operation sidecar rows are not sorted"))
        }
        _ => {
            index.operations.push(record);
            Ok(())
        }
    }
}

fn addenda_keys(
    destination: &mut Vec<Vec<u16>>,
    values: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    if destination
        .last()
        .zip(values.first())
        .is_some_and(|(a, b)| a >= b)
    {
        return Err(invalid("posting chunks overlap or are out of order"));
    }
    destination.extend(values);
    Ok(())
}

fn invalid(reason: &'static str) -> DictionaryReadError {
    DictionaryReadError::InvalidRecord(reason)
}
