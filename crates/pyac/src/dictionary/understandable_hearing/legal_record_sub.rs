//! The volume records: marker, metadata, table of contents, locations.

//! Named after `crun dwut` ("legal record", unique translation).
//! Pyac key: `crun dwut`. Dictionary lookup: *an official document recording legal proceedings*.

use super::super::lector::{DictionaryReadError, DictionarySection};
use super::super::legal_record::{
    CONTENTS_SUBJECT, INDEX_SUBJECT, PROFILE_SUBJECT, PROFILE_VERSION, PROFILE_VERSION_V5,
    PROFILE_VERSION_V8, PROFILE_VERSION_V9,
};
use super::super::rule_book::DictionaryMetadata;
use super::super::spelling::{
    ACCUSATIVE, COMITATIVE, DESTINATION, ESSIVE, INSTRUMENTAL, LOCATIVE, NUMBER_QUOTE, SOURCE,
    TEXT_QUOTE,
};
use std::ops::Range;

use super::value_determination::{
    logicalSubject_endExtremity, take_textualMatter, take_uint32, take_vector,
    validityConfirmation_finalState, validityConfirmation_word,
};

pub(crate) fn distinguishingMark_parser(words: &[u16]) -> Result<String, DictionaryReadError> {
    let mut cursor = logicalSubject_endExtremity(words, &PROFILE_SUBJECT)?;
    let kind = take_textualMatter(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)?;
    validityConfirmation_finalState(words, &mut cursor)?;
    Ok(kind)
}
pub(crate) fn take_numericalQuantity(
    words: &[u16],
    cursor: &mut usize,
) -> Result<u16, DictionaryReadError> {
    validityConfirmation_word(words, cursor, NUMBER_QUOTE)?;
    let value = *words
        .get(*cursor)
        .ok_or(DictionaryReadError::InvalidRecord("truncated uint16 quote"))?;
    *cursor += 1;
    Ok(value)
}
pub(crate) fn metadata_parser(
    words: &[u16],
) -> Result<(DictionaryMetadata, usize, String, Option<u32>), DictionaryReadError> {
    let mut cursor = logicalSubject_endExtremity(words, &PROFILE_SUBJECT)?;
    let title = take_textualMatter(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)?;
    let revision_words = take_vector(words, &mut cursor)?;
    if revision_words.len() != 2 {
        return Err(DictionaryReadError::InvalidRecord(
            "revision must be a uint32 pair",
        ));
    }
    validityConfirmation_word(words, &mut cursor, ESSIVE)?;
    let language_text = take_textualMatter(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, SOURCE)?;
    let languages = language_text
        .split(',')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let normalization_policy = take_textualMatter(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, DESTINATION)?;
    let (toc_count, metadata_version, dictionaryEntry_amount) =
        if words.get(cursor) == Some(&TEXT_QUOTE) {
            let version = take_textualMatter(words, &mut cursor)?;
            validityConfirmation_word(words, &mut cursor, COMITATIVE)?;
            (0, version, None)
        } else {
            let toc_count = take_numericalQuantity(words, &mut cursor)? as usize;
            validityConfirmation_word(words, &mut cursor, INSTRUMENTAL)?;
            let metadata_version = take_textualMatter(words, &mut cursor)?;
            validityConfirmation_word(words, &mut cursor, COMITATIVE)?;
            let dictionaryEntry_amount =
                if metadata_version == PROFILE_VERSION || metadata_version == PROFILE_VERSION_V5 {
                    let value = take_uint32(words, &mut cursor)?;
                    validityConfirmation_word(words, &mut cursor, LOCATIVE)?;
                    Some(value)
                } else {
                    None
                };
            (toc_count, metadata_version, dictionaryEntry_amount)
        };
    validityConfirmation_finalState(words, &mut cursor)?;
    if (metadata_version != PROFILE_VERSION_V8 && metadata_version != PROFILE_VERSION_V9)
        || languages.iter().any(String::is_empty)
    {
        return Err(DictionaryReadError::InvalidRecord(
            "unsupported profile revision or invalid language list",
        ));
    }
    Ok((
        DictionaryMetadata {
            kind: String::new(),
            title,
            revision: revision_words[0] as u32 | ((revision_words[1] as u32) << 16),
            languages,
            normalization_policy,
        },
        toc_count,
        metadata_version,
        dictionaryEntry_amount,
    ))
}
pub(crate) fn tableOfContents_v4_parser(
    words: &[u16],
    expected_ordinal: u16,
    role: &str,
) -> Result<DictionarySection, DictionaryReadError> {
    let mut cursor = logicalSubject_endExtremity(words, &CONTENTS_SUBJECT)?;
    let ordinal = take_numericalQuantity(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)?;
    let range = take_vector(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, SOURCE)?;
    validityConfirmation_finalState(words, &mut cursor)?;
    if ordinal != expected_ordinal || range.len() != 4 {
        return Err(DictionaryReadError::InvalidRecord(
            "v4 TOC ordinal or range shape is invalid",
        ));
    }
    Ok(DictionarySection {
        role: role.to_owned(),
        codelet_start: range[0] as u32 | ((range[1] as u32) << 16),
        codelet_count: range[2] as u32 | ((range[3] as u32) << 16),
    })
}
pub(crate) fn tableOfContents_parser(
    words: &[u16],
) -> Result<DictionarySection, DictionaryReadError> {
    let mut cursor = logicalSubject_endExtremity(words, &CONTENTS_SUBJECT)?;
    let role = take_textualMatter(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)?;
    let range = take_vector(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, SOURCE)?;
    validityConfirmation_finalState(words, &mut cursor)?;
    if range.len() != 4 {
        return Err(DictionaryReadError::InvalidRecord(
            "TOC range must contain four uint16 words",
        ));
    }
    Ok(DictionarySection {
        role,
        codelet_start: range[0] as u32 | ((range[1] as u32) << 16),
        codelet_count: range[2] as u32 | ((range[3] as u32) << 16),
    })
}
pub(crate) fn localisation_parser(
    words: &[u16],
) -> Result<(Vec<u16>, Range<u32>, Range<u32>), DictionaryReadError> {
    let mut cursor = logicalSubject_endExtremity(words, &INDEX_SUBJECT)?;
    if take_textualMatter(words, &mut cursor)? != "entry-location" {
        return Err(DictionaryReadError::InvalidRecord(
            "expected an entry-location posting",
        ));
    }
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)?;
    let key = take_vector(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, SOURCE)?;
    let range = take_vector(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, DESTINATION)?;
    let definition_words = take_vector(words, &mut cursor)?;
    validityConfirmation_word(words, &mut cursor, COMITATIVE)?;
    validityConfirmation_finalState(words, &mut cursor)?;
    if key.is_empty() || range.len() != 4 || definition_words.len() != 4 {
        return Err(DictionaryReadError::InvalidRecord(
            "invalid entry-location key or ranges",
        ));
    }
    let decode_range = |range: &[u16]| -> Result<Range<u32>, DictionaryReadError> {
        let start = range[0] as u32 | ((range[1] as u32) << 16);
        let count = range[2] as u32 | ((range[3] as u32) << 16);
        Ok(start
            ..start
                .checked_add(count)
                .ok_or(DictionaryReadError::InvalidRecord("entry range overflow"))?)
    };
    let entry_range = decode_range(&range)?;
    let definition_range = decode_range(&definition_words)?;
    if entry_range.is_empty()
        || definition_range.start < entry_range.start
        || definition_range.end > entry_range.end
    {
        return Err(DictionaryReadError::InvalidRecord(
            "definition range is outside its dictionary entry",
        ));
    }
    Ok((key, entry_range, definition_range))
}
