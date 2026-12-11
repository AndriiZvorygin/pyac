//! What a record is about: a name, or a text.

//! Named after `hpam syas` ("logical subject", unique translation).
//! Pyac key: `hpam syas`. Dictionary lookup: *the entity that a sentence is about*.

use super::super::lector::DictionaryReadError;
use super::super::spelling::{NOMINATIVE, TEXT_QUOTE, WORD_NOUN_CLASS};
use crate::unembellished_statement::decode_quote_header;

use super::musical_phrase::Sentence;

use super::value_determination::{take_textualMatter, take_vector, validityConfirmation_word};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecordSubject {
    Name(Vec<u16>),
    Text(String),
    Uint16Vector(Vec<u16>),
}
/// **logical-subject**, Pyac key `hpam syas` (Open English WordNet 2025
/// `n:06321115-n`): *"(logic) the first term of a proposition"*. Takes the
/// record's subject — a name, a text, or a uint16 vector — at the cursor and
/// returns it, advancing past its case boundary.
pub(crate) fn take_note_logicalSubject(
    sentence: &Sentence,
    cursor: &mut usize,
) -> Result<RecordSubject, DictionaryReadError> {
    let words = &sentence.words;
    // The `wo` quote is optional. It is written only when the first key word would
    // otherwise be read as grammar, so an ordinary key arrives without it.
    //
    // Without the quote, a subject is a name unless it is a typed value — a text
    // quote or a uint16 vector — because those two open a subject of their own kind.
    // With the quote, every word up to the boundary is the name, whatever it spells.
    let quoted = words.get(*cursor) == Some(&WORD_NOUN_CLASS);
    if quoted {
        *cursor += 1;
    }
    let head = words.get(*cursor).copied();
    let is_typed_value = |word: u16| {
        word == TEXT_QUOTE
            || decode_quote_header(word)
                .is_some_and(|item| item.sort == 4 && item.scalar_bytes == 2)
    };
    match head {
        Some(word) if quoted || !is_typed_value(word) => {
            // The key runs from here to the first word whose boundary flag is set.
            // Scanning for the NOMINATIVE *value* is wrong: a key word may itself be
            // NOMINATIVE, which is exactly the `na` case (0x24DE).
            let start = *cursor;
            let end = sentence
                .boundaries
                .iter()
                .enumerate()
                .skip(start)
                .find(|(_, boundary)| **boundary)
                .map(|(index, _)| index)
                .ok_or(DictionaryReadError::InvalidRecord(
                    "name subject has no case boundary",
                ))?;
            if end == start {
                return Err(DictionaryReadError::InvalidRecord("empty name subject"));
            }
            if words.get(end) != Some(&NOMINATIVE) {
                return Err(DictionaryReadError::InvalidRecord(
                    "name subject does not end at a nominative boundary",
                ));
            }
            *cursor = end + 1;
            Ok(RecordSubject::Name(words[start..end].to_vec()))
        }
        Some(TEXT_QUOTE) => {
            let value = take_textualMatter(words, cursor)?;
            validityConfirmation_word(words, cursor, NOMINATIVE)?;
            Ok(RecordSubject::Text(value))
        }
        Some(header)
            if decode_quote_header(header)
                .is_some_and(|item| item.sort == 4 && item.scalar_bytes == 2) =>
        {
            let value = take_vector(words, cursor)?;
            validityConfirmation_word(words, cursor, NOMINATIVE)?;
            Ok(RecordSubject::Uint16Vector(value))
        }
        _ => Err(DictionaryReadError::InvalidRecord(
            "unsupported dictionary index subject type",
        )),
    }
}
