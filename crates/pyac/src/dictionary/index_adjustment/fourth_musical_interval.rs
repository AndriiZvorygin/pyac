//! Named after `ksas triuk` ("fourth musical interval", unique translation).
//! Pyac key: `ksas triuk`. Dictionary lookup: *the interval between the fourth and first notes*.

use super::super::OperationSignatureKey;
use super::super::lector::{DictionaryReadError, DictionarySection};
use super::super::spelling::{ESSIVE, LOCATIVE, SOURCE};
use super::super::understandable_hearing::{
    RecordSubject, Sentence, read_constituentUnit, read_sentence_v4, take_note_logicalSubject,
    take_textualMatter, take_uint32, take_uint32_vector, validityConfirmation_finalState,
    validityConfirmation_word,
};
use std::io::{Read, Seek};

use super::type_classification::{DirectIndexKey, DirectIndexLookup, DirectIndexRecord};

pub(crate) fn lookup_v4<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    lookup: DirectIndexLookup<'_>,
) -> Result<Vec<u32>, DictionaryReadError> {
    Ok(lookup_v4_note(source, section, lookup)?
        .map(|record| record.offsets)
        .unwrap_or_default())
}
/// The whole index row a lookup lands on, not just its offsets.
///
/// A caller that needs the entry's *end* wants `record.next`, which the row
/// already carries. Reading the offsets alone and then searching again for the
/// successor costs a second full binary search over the index — that is what
/// `location` used to do, 65,598 times in a full read-back.
pub(crate) fn lookup_v4_note<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    lookup: DirectIndexLookup<'_>,
) -> Result<Option<DirectIndexRecord>, DictionaryReadError> {
    let mut low = section.codelet_start;
    let mut high = section.codelet_start + section.codelet_count;
    while low < high {
        let probe = low + (high - low) / 2;
        let Some(record) = locateAttempt_next_note(source, section, probe, high)? else {
            high = probe;
            continue;
        };
        match compare_lookup(&record.key, lookup) {
            std::cmp::Ordering::Less => low = record.next,
            std::cmp::Ordering::Equal => return Ok(Some(record)),
            std::cmp::Ordering::Greater => high = probe,
        }
    }

    let section_end = section.codelet_start + section.codelet_count;
    let mut ordinal = low;
    while ordinal < high && ordinal < section_end {
        let sentence = read_sentence_v4(source, ordinal, section_end)?;
        let record = v4_note_parser(&sentence, ordinal + sentence.consumed)?;
        match compare_lookup(&record.key, lookup) {
            std::cmp::Ordering::Less => ordinal = record.next,
            std::cmp::Ordering::Equal => return Ok(Some(record)),
            std::cmp::Ordering::Greater => break,
        }
    }
    Ok(None)
}
/// **orthodox-conforming**, Pyac key `hrif hwaf` (Open English WordNet 2025
/// `s:01694697-s`): *"conforming to orthodox or recognized rules"* — the entry
/// carries *canonical* as a lexical form. The canonical **code-strip** for
/// `key` (Pyac identifier `hkom traf`), with the offset its entry body ends at.
///
/// `next` is the offset of the *following* canonical row, which is the first
/// codelet after this entry's body. `DirectIndexRecord::next` is a position in the
/// index section rather than an entry offset, so the successor row is read from
/// there — one sequential sentence, not a second binary search over the index.
pub(crate) fn orthodoxConforming_codeStrip<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    key: &[u16],
    entries_end: u32,
) -> Result<Option<(u32, u32)>, DictionaryReadError> {
    let Some(record) = lookup_v4_note(source, section, DirectIndexLookup::Canonical(key))? else {
        return Ok(None);
    };
    let start = *record
        .offsets
        .first()
        .ok_or_else(|| invalid("canonical index row carries no offset"))?;
    let section_end = section.codelet_start + section.codelet_count;
    let end = if record.next < section_end {
        let sentence = read_sentence_v4(source, record.next, section_end)?;
        let successor = v4_note_parser(&sentence, record.next + sentence.consumed)?;
        match successor.key {
            DirectIndexKey::Canonical(_) => *successor
                .offsets
                .first()
                .ok_or_else(|| invalid("canonical index row carries no offset"))?,
            _ => return Err(invalid("canonical index contains a noncanonical row")),
        }
    } else {
        entries_end
    };
    Ok(Some((start, end)))
}
/// **computer-address**, Pyac key `kyut hdiis` (Open English WordNet 2025
/// `n:06367922-n`): *"(computer science) the code that identifies where a piece
/// of information is stored"*. The computer address of the first canonical index
/// row strictly after `wanted`, or `None` past the last row.
pub(crate) fn next_orthodoxConforming_computerAddress_after<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    wanted: u32,
) -> Result<Option<u32>, DictionaryReadError> {
    let mut low = section.codelet_start;
    let mut high = section.codelet_start + section.codelet_count;
    while low < high {
        let probe = low + (high - low) / 2;
        let Some((record_start, record)) =
            locateAttempt_orthodoxConforming_note_at_or_before(source, section, probe)?
        else {
            high = probe;
            continue;
        };
        let offset = match record.key {
            DirectIndexKey::Canonical(_) => record.offsets[0],
            _ => return Err(invalid("canonical index contains a noncanonical row")),
        };
        if offset <= wanted {
            low = record.next;
        } else {
            high = record_start;
        }
    }
    let section_end = section.codelet_start + section.codelet_count;
    if low < section_end {
        let sentence = read_sentence_v4(source, low, section_end)?;
        let record = v4_note_parser(&sentence, low + sentence.consumed)?;
        let offset = match record.key {
            DirectIndexKey::Canonical(_) => record.offsets[0],
            _ => return Err(invalid("canonical index contains a noncanonical row")),
        };
        if offset > wanted {
            return Ok(Some(offset));
        }
    }
    Ok(None)
}
/// **locate-attempt**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover, or try to establish the
/// existence of"*. Walks back from `probe` to the record start at or before
/// it, and returns the canonical index record stored there.
pub(crate) fn locateAttempt_orthodoxConforming_note_at_or_before<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    probe: u32,
) -> Result<Option<(u32, DirectIndexRecord)>, DictionaryReadError> {
    let mut start = probe;
    while start > section.codelet_start {
        if read_constituentUnit(source, start - 1)?[0] & 1 != 0 {
            break;
        }
        start -= 1;
    }
    let section_end = section.codelet_start + section.codelet_count;
    let sentence = read_sentence_v4(source, start, section_end)?;
    let record = v4_note_parser(&sentence, start + sentence.consumed)?;
    if !matches!(record.key, DirectIndexKey::Canonical(_)) {
        return Err(invalid("canonical index contains a noncanonical row"));
    }
    Ok(Some((start, record)))
}
/// **locate-attempt**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover, or try to establish the
/// existence of"*. Scans forward from `probe` toward `search_end` and returns
/// the first index note record that parses, or `None` when none is found.
pub(crate) fn locateAttempt_next_note<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    probe: u32,
    search_end: u32,
) -> Result<Option<DirectIndexRecord>, DictionaryReadError> {
    let section_end = section.codelet_start + section.codelet_count;
    let mut ordinal = probe;
    while ordinal < search_end {
        let starts_here = ordinal == section.codelet_start
            || (ordinal > section.codelet_start
                && read_constituentUnit(source, ordinal - 1)?[0] & 1 != 0);
        if starts_here {
            match read_sentence_v4(source, ordinal, section_end) {
                Ok(sentence) => {
                    if let Ok(record) = v4_note_parser(&sentence, ordinal + sentence.consumed) {
                        return Ok(Some(record));
                    }
                }
                Err(DictionaryReadError::Io(error)) => {
                    return Err(DictionaryReadError::Io(error));
                }
                Err(_) => {}
            }
        }
        ordinal += 1;
    }
    Ok(None)
}
pub(crate) fn v4_note_parser(
    sentence: &Sentence,
    next: u32,
) -> Result<DirectIndexRecord, DictionaryReadError> {
    let words = &sentence.words;
    let mut cursor = 0;
    let subject = take_note_logicalSubject(sentence, &mut cursor)?;
    let key = match subject {
        RecordSubject::Name(name) => {
            let offset = take_uint32(words, &mut cursor)?;
            validityConfirmation_word(words, &mut cursor, LOCATIVE)?;
            DirectIndexKey::Canonical(name).with_computerAddress(vec![offset], next)
        }
        RecordSubject::Text(surface) => {
            let first = take_textualMatter(words, &mut cursor)?;
            validityConfirmation_word(words, &mut cursor, ESSIVE)?;
            let (key, offsets) = if words.get(cursor).copied() == Some(0x0e1d) {
                let release = take_textualMatter(words, &mut cursor)?;
                validityConfirmation_word(words, &mut cursor, SOURCE)?;
                let dataset = first;
                let offsets = take_computerAddress(words, &mut cursor)?;
                validityConfirmation_word(words, &mut cursor, LOCATIVE)?;
                (DirectIndexKey::Source(surface, dataset, release), offsets)
            } else {
                let offsets = take_computerAddress(words, &mut cursor)?;
                validityConfirmation_word(words, &mut cursor, LOCATIVE)?;
                (
                    DirectIndexKey::Surface(surface.encode_utf16().collect(), first),
                    offsets,
                )
            };
            key.with_computerAddress(offsets, next)
        }
        RecordSubject::Uint16Vector(signature) => {
            let offsets = take_computerAddress(words, &mut cursor)?;
            validityConfirmation_word(words, &mut cursor, LOCATIVE)?;
            DirectIndexKey::Operation(signature).with_computerAddress(offsets, next)
        }
    };
    validityConfirmation_finalState(words, &mut cursor)?;
    Ok(key)
}
/// The computer addresses a record states, requiring them non-empty and
/// strictly increasing.
pub(crate) fn take_computerAddress(
    words: &[u16],
    cursor: &mut usize,
) -> Result<Vec<u32>, DictionaryReadError> {
    let offsets = if words.get(*cursor).copied() == Some(0x901d) {
        vec![take_uint32(words, cursor)?]
    } else {
        take_uint32_vector(words, cursor)?
    };
    if offsets.is_empty() || offsets.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(invalid(
            "index offsets must be non-empty and strictly increasing",
        ));
    }
    Ok(offsets)
}
pub(crate) fn compare_lookup(
    key: &DirectIndexKey,
    lookup: DirectIndexLookup<'_>,
) -> std::cmp::Ordering {
    match (key, lookup) {
        (DirectIndexKey::Canonical(key), DirectIndexLookup::Canonical(needle)) => {
            key.as_slice().cmp(needle)
        }
        (DirectIndexKey::Surface(surface, language), DirectIndexLookup::Surface(lang, form)) => {
            surface
                .as_slice()
                .cmp(form.encode_utf16().collect::<Vec<_>>().as_slice())
                .then_with(|| language.as_str().cmp(lang))
        }
        (
            DirectIndexKey::Source(identifier, dataset, release),
            DirectIndexLookup::Source(needle_dataset, needle_release, needle_identifier),
        ) => (identifier.as_str(), dataset.as_str(), release.as_str()).cmp(&(
            needle_identifier,
            needle_dataset,
            needle_release,
        )),
        (DirectIndexKey::Operation(signature), DirectIndexLookup::Operation(needle)) => signature
            .as_slice()
            .cmp(ruleSpecifiedDataProcessing_key_words(needle).as_slice()),
        _ => std::cmp::Ordering::Greater,
    }
}
pub(crate) fn ruleSpecifiedDataProcessing_key_words(key: &OperationSignatureKey) -> Vec<u16> {
    let mut words = Vec::new();
    add_linearSequence(&mut words, key.verb());
    add_linearSequence(&mut words, key.mood());
    words.push(key.arguments().len() as u16);
    for argument in key.arguments() {
        add_linearSequence(&mut words, &argument.grammatical_case);
        add_linearSequence(&mut words, &argument.noun_class);
    }
    words
}
pub(crate) fn add_linearSequence(output: &mut Vec<u16>, sequence: &[u16]) {
    output.push(sequence.len() as u16);
    output.extend(sequence);
}
pub(crate) fn invalid(reason: &'static str) -> DictionaryReadError {
    DictionaryReadError::InvalidRecord(reason)
}
