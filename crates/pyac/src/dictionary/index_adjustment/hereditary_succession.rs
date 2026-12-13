//! Named after `cris twam` ("hereditary succession", unique translation).
//! Pyac key: `cris twam`. Dictionary lookup: *the process of inheriting a position or title*.

use super::super::lector::{DictionaryReadError, DictionarySection};
use super::super::legal_record::INDEX_SUBJECT;
use super::super::spelling::{ACCUSATIVE, COMITATIVE, DESTINATION, ESSIVE, INSTRUMENTAL, SOURCE};
use super::super::understandable_hearing::{
    logicalSubject_endExtremity, read_sentence, take_textualMatter, take_vector,
    validityConfirmation_finalState, validityConfirmation_word,
};
use super::super::{ArgumentSlot, OperationSignatureKey};
use std::io::{Read, Seek};
use unicode_normalization::UnicodeNormalization;

/// **bequest**, Pyac key `hlen dlip` (Open English WordNet 2025
/// `n:13284678-n`): *"something bequeathed or handed down"*. Returns the
/// dictionary keys whose bequest surface-index records match `language` and
/// `surface`.
pub(crate) fn lookup_bequest_surface<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    limit: u32,
    language: &str,
    surface: &str,
) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
    let normalized: String = surface.nfc().collect();
    let mut matches = Vec::new();
    for_each_sentence(source, section, limit, |_, words| {
        let mut cursor = index_logicalSubject(words)?;
        validityConfirmation_textualMatter(words, &mut cursor, ACCUSATIVE, "language-surface")?;
        let candidate_language = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, ESSIVE)?;
        let candidate_surface = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, SOURCE)?;
        let key = take_vector(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, DESTINATION)?;
        validityConfirmation_finalState(words, &mut cursor)?;
        if candidate_language == language && candidate_surface == normalized {
            matches.push(key);
        }
        Ok(())
    })?;
    matches.sort_unstable();
    matches.dedup();
    Ok(matches)
}
/// **bequest**, Pyac key `hlen dlip` (Open English WordNet 2025
/// `n:13284678-n`): *"something bequeathed or handed down"*. Returns the
/// dictionary keys whose bequest source-index records match the given dataset,
/// release, and identifier.
pub(crate) fn lookup_bequest_informationSource<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    limit: u32,
    dataset: &str,
    release: &str,
    identifier: &str,
) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
    let mut matches = Vec::new();
    for_each_sentence(source, section, limit, |_, words| {
        let mut cursor = index_logicalSubject(words)?;
        validityConfirmation_textualMatter(words, &mut cursor, ACCUSATIVE, "external-source")?;
        let candidate_dataset = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, ESSIVE)?;
        let candidate_release = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, SOURCE)?;
        let candidate_identifier = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, DESTINATION)?;
        let key = take_vector(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, INSTRUMENTAL)?;
        let _relation = take_textualMatter(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, COMITATIVE)?;
        validityConfirmation_finalState(words, &mut cursor)?;
        if candidate_dataset == dataset
            && candidate_release == release
            && candidate_identifier == identifier
        {
            matches.push(key);
        }
        Ok(())
    })?;
    matches.sort_unstable();
    matches.dedup();
    Ok(matches)
}
/// **bequest**, Pyac key `hlen dlip` (Open English WordNet 2025
/// `n:13284678-n`): *"something bequeathed or handed down"*. Returns the
/// dictionary keys whose bequest operation-signature-index records match
/// `lookup`.
pub(crate) fn lookup_bequest_ruleSpecifiedDataProcessing<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    limit: u32,
    lookup: &OperationSignatureKey,
) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
    let mut matches = Vec::new();
    for_each_sentence(source, section, limit, |_, words| {
        let mut cursor = index_logicalSubject(words)?;
        validityConfirmation_textualMatter(words, &mut cursor, ACCUSATIVE, "operation-signature")?;
        let dispatch = take_vector(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, SOURCE)?;
        let key = take_vector(words, &mut cursor)?;
        validityConfirmation_word(words, &mut cursor, DESTINATION)?;
        validityConfirmation_finalState(words, &mut cursor)?;
        if &decode_signatureMark(&dispatch)? == lookup {
            matches.push(key);
        }
        Ok(())
    })?;
    matches.sort_unstable();
    matches.dedup();
    Ok(matches)
}
pub(crate) fn for_each_sentence<R: Read + Seek>(
    source: &mut R,
    section: &DictionarySection,
    limit: u32,
    mut visit: impl FnMut(u32, &[u16]) -> Result<(), DictionaryReadError>,
) -> Result<(), DictionaryReadError> {
    let range = section.continuousInterval();
    let mut ordinal = range.start;
    while ordinal < range.end {
        let sentence = read_sentence(source, ordinal, limit)?;
        visit(ordinal, &sentence.words)?;
        ordinal = ordinal
            .checked_add(sentence.consumed)
            .ok_or_else(|| invalid("index sentence ordinal overflow"))?;
    }
    if ordinal != range.end {
        return Err(invalid("index section ends inside a sentence"));
    }
    Ok(())
}
/// **logical-subject**, Pyac key `hpam syas` (Open English WordNet 2025
/// `n:06321115-n`): *"(logic) the first term of a proposition"*. Returns the
/// position just past the index record's subject, the first term of an index
/// sentence.
pub(crate) fn index_logicalSubject(words: &[u16]) -> Result<usize, DictionaryReadError> {
    logicalSubject_endExtremity(words, &INDEX_SUBJECT)
}
/// **validity-confirmation**, Pyac identifier `syan hpot` (Open English WordNet 2025
/// `v:00449245-v`): *"make valid or confirm the validity of"*. Confirms that the textual
/// matter at the cursor matches `expected`, then consumes its case marker.
pub(crate) fn validityConfirmation_textualMatter(
    words: &[u16],
    cursor: &mut usize,
    case: u16,
    expected: &str,
) -> Result<(), DictionaryReadError> {
    let actual = take_textualMatter(words, cursor)?;
    validityConfirmation_word(words, cursor, case)?;
    if actual != expected {
        return Err(invalid("index record has an unexpected record kind"));
    }
    Ok(())
}
pub(crate) fn decode_signatureMark(
    words: &[u16],
) -> Result<OperationSignatureKey, DictionaryReadError> {
    let mut cursor = 0;
    let verb = take_linearSequence(words, &mut cursor)?;
    let mood = take_linearSequence(words, &mut cursor)?;
    let count = *words
        .get(cursor)
        .ok_or_else(|| invalid("operation signature has no argument count"))?
        as usize;
    cursor += 1;
    let mut arguments = Vec::with_capacity(count);
    for _ in 0..count {
        let grammatical_case = take_linearSequence(words, &mut cursor)?;
        let noun_class = take_linearSequence(words, &mut cursor)?;
        if grammatical_case.is_empty() || noun_class.is_empty() {
            return Err(invalid("operation argument type is empty"));
        }
        arguments.push(ArgumentSlot {
            grammatical_case,
            noun_class,
        });
    }
    if cursor != words.len() || verb.is_empty() || mood.is_empty() {
        return Err(invalid("operation signature has trailing or missing words"));
    }
    Ok(OperationSignatureKey::new(verb, mood, arguments))
}
pub(crate) fn take_linearSequence(
    words: &[u16],
    cursor: &mut usize,
) -> Result<Vec<u16>, DictionaryReadError> {
    let length = *words
        .get(*cursor)
        .ok_or_else(|| invalid("operation signature sequence is truncated"))?
        as usize;
    *cursor += 1;
    let end = (*cursor)
        .checked_add(length)
        .ok_or_else(|| invalid("operation signature sequence length overflow"))?;
    let sequence = words
        .get(*cursor..end)
        .ok_or_else(|| invalid("operation signature sequence is truncated"))?
        .to_vec();
    *cursor = end;
    Ok(sequence)
}
pub(crate) fn invalid(reason: &'static str) -> DictionaryReadError {
    DictionaryReadError::InvalidRecord(reason)
}
