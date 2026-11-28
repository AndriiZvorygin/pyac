use std::io::Cursor;

use crate::{CODELET_BYTES, HEADER_BYTES};

use super::super::reader::DictionaryReadError;
use super::super::reader_codec::{
    RecordSubject, expect_end, expect_word, read_sentence_v4, take_record_subject, take_text,
    take_uint32, take_vector, validate_header,
};
use super::super::words::{ESSIVE, LOCATIVE, SOURCE, TEXT_QUOTE};
use super::{OperationRecord, SidecarIndex, SourceRecord, SurfaceRecord};

pub fn decode_index_pack(bytes: &[u8]) -> Result<SidecarIndex, DictionaryReadError> {
    if bytes.len() < HEADER_BYTES {
        return Err(DictionaryReadError::InvalidRecord(
            "sidecar pack is truncated",
        ));
    }
    let header: &[u8; HEADER_BYTES] = bytes[..HEADER_BYTES]
        .try_into()
        .map_err(|_| DictionaryReadError::InvalidRecord("sidecar header has invalid size"))?;
    let count = validate_header(header, bytes.len() as u64)?;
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
        let subject = take_record_subject(&sentence, &mut cursor)?;
        match subject {
            RecordSubject::Text(tag) => {
                let first = take_text(&sentence.words, &mut cursor)?;
                if sentence.words.get(cursor) == Some(&LOCATIVE) {
                    if digest_seen || phase != 0 || tag != "source-sha256" {
                        return Err(invalid("sidecar digest record is misplaced"));
                    }
                    cursor += 1;
                    expect_end(&sentence.words, &mut cursor)?;
                    if first.len() != 64 || !first.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                        return Err(invalid("sidecar digest is not a SHA-256 hex string"));
                    }
                    index.digest = first;
                    digest_seen = true;
                } else {
                    if !digest_seen {
                        return Err(invalid("sidecar digest must be the first record"));
                    }
                    expect_word(&sentence.words, &mut cursor, ESSIVE)?;
                    if sentence.words.get(cursor) == Some(&TEXT_QUOTE) {
                        if phase > 3 {
                            return Err(invalid("source rows are out of order"));
                        }
                        phase = 3;
                        let release = take_text(&sentence.words, &mut cursor)?;
                        expect_word(&sentence.words, &mut cursor, SOURCE)?;
                        let keys = take_key_postings(&sentence.words, &mut cursor)?;
                        expect_word(&sentence.words, &mut cursor, LOCATIVE)?;
                        expect_end(&sentence.words, &mut cursor)?;
                        append_source(&mut index, tag, first, release, keys)?;
                    } else {
                        if phase > 2 {
                            return Err(invalid("surface rows are out of order"));
                        }
                        phase = 2;
                        let keys = take_key_postings(&sentence.words, &mut cursor)?;
                        expect_word(&sentence.words, &mut cursor, LOCATIVE)?;
                        expect_end(&sentence.words, &mut cursor)?;
                        append_surface(&mut index, tag, first, keys)?;
                    }
                }
            }
            RecordSubject::Name(key) => {
                if !digest_seen || phase > 1 {
                    return Err(invalid("canonical rows are out of order"));
                }
                phase = 1;
                let offset = take_uint32(&sentence.words, &mut cursor)?;
                expect_word(&sentence.words, &mut cursor, LOCATIVE)?;
                expect_end(&sentence.words, &mut cursor)?;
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
                if !digest_seen || phase > 4 {
                    return Err(invalid("operation rows are out of order"));
                }
                phase = 4;
                let keys = take_key_postings(&sentence.words, &mut cursor)?;
                expect_word(&sentence.words, &mut cursor, LOCATIVE)?;
                expect_end(&sentence.words, &mut cursor)?;
                append_operation(&mut index, signature, keys)?;
            }
        }
        ordinal = next;
    }
    if !digest_seen || index.canonical.is_empty() {
        return Err(invalid("sidecar has no digest or canonical rows"));
    }
    Ok(index)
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

fn append_surface(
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
            append_keys(&mut previous.keys, record.keys)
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

fn append_source(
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
            append_keys(&mut previous.keys, record.keys)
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

fn append_operation(
    index: &mut SidecarIndex,
    signature: Vec<u16>,
    keys: Vec<Vec<u16>>,
) -> Result<(), DictionaryReadError> {
    let record = OperationRecord { signature, keys };
    match index.operations.last_mut() {
        Some(previous) if previous.signature == record.signature => {
            append_keys(&mut previous.keys, record.keys)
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

fn append_keys(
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
