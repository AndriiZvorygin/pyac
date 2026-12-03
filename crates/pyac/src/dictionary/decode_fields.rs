//! Parsing helpers for dictionary entry fields and operation signatures.

use super::super::operation::{ArgumentSlot, OperationParameter, OperationSignature};
use super::super::reader_codec::{Sentence, take_number, take_text, take_uint32, take_vector};
use super::super::volume::DictionaryVolumeError;
use super::super::words::{
    CLAUSE_TAIL, DEPENDENT_CLAUSE, MOODS, NUMBER_QUOTE, TEXT_QUOTE, WORD_NOUN_CLASS,
};

fn fail(message: String) -> DictionaryVolumeError {
    DictionaryVolumeError::InvalidEntry(Box::leak(message.into_boxed_str()))
}

/// One field of a record: a value and the case word that names its role.
pub(super) enum Field {
    Text(u16, String),
    Vector(u16, Vec<u16>),
    Number(u16, u16),
    Uint32(u16, #[allow(dead_code)] u32),
    Word(u16, u16),
    Clause(u16, Vec<u16>, Vec<bool>),
}

impl Field {
    pub(super) fn case(&self) -> u16 {
        match self {
            Field::Text(case, _)
            | Field::Vector(case, _)
            | Field::Number(case, _)
            | Field::Uint32(case, _)
            | Field::Word(case, _) => *case,
            Field::Clause(case, _, _) => *case,
        }
    }
}

/// Whether a sentence is a dictionary record rather than part of an authored
/// definition.
///
/// A record ends in a mood and has at least one case boundary. It used to test for
/// the `wo` quote at position 0, which no longer works: `wo` is written only for a
/// key that spells grammar, so an ordinary record does not carry it and every record
/// would read as a definition body.
///
/// The authored-definition shape this distinguishes is already unused by the
/// reference volume — definitions are `la … ko` clauses inside a record — so the test
/// only has to be sound for the records that exist.
pub(super) fn is_record_sentence(sentence: &Sentence) -> bool {
    let Some(&last) = sentence.words.last() else {
        return false;
    };
    is_mood(last) && sentence.boundaries.iter().any(|boundary| *boundary)
}

/// Read every `value, case` pair in a sentence, after the subject.
///
/// The layout the encoder writes is: subject, `na`, then a value followed by the
/// case word that names it, repeated, then the verb and the mood. The verb and
/// mood are not fields.
///
/// # The verb is a span, not the word `hwus`
///
/// A record's verb may be several words — `hyif hwus` is "is front matter" — and it
/// may be zero words, which is a copula. So the field list ends at the **last case
/// boundary**, and everything after it up to the mood is the verb, whatever it
/// spells. Stopping at `TEXT_VERB` was wrong twice over: it assumed every verb is
/// `hwus`, and a record whose verb *ended* in `hwus` made it parse `hyif` as a
/// field value.
///
/// The boundary bitmap already states where fields end, so this reads it rather
/// than guessing from the words.
pub(super) struct ParsedRecord {
    pub(super) fields: Vec<Field>,
    pub(super) predicate: Vec<u16>,
}

pub(super) fn read_fields(sentence: &Sentence) -> Result<ParsedRecord, DictionaryVolumeError> {
    let words = &sentence.words;
    let mut cursor = 0;
    // A glyph entry declaration establishes the owner. Data sentences are
    // ownerless: fields begin at word zero and the final words name the row type.
    let field_end = sentence
        .boundaries
        .iter()
        .enumerate()
        .rev()
        .skip(1) // the final boundary is the mood
        .find(|(_, boundary)| **boundary)
        .map(|(index, _)| index + 1)
        .unwrap_or(cursor);
    let mut fields = Vec::new();
    while cursor < field_end {
        let value = read_value(sentence, &mut cursor)?;
        let case = *words
            .get(cursor)
            .ok_or_else(|| fail("record field has no case word".to_owned()))?;
        cursor += 1;
        fields.push(match value {
            Value::Text(text) => Field::Text(case, text),
            Value::Vector(vector) => Field::Vector(case, vector),
            Value::Number(number) => Field::Number(case, number),
            Value::Uint32(number) => Field::Uint32(case, number),
            Value::Word(word) => Field::Word(case, word),
            Value::Clause(words, boundaries) => Field::Clause(case, words, boundaries),
        });
    }
    let predicate_end = words.len().saturating_sub(1);
    let predicate = words
        .get(field_end..predicate_end)
        .ok_or_else(|| fail("record predicate is malformed".to_owned()))?
        .to_vec();
    expect_mood_end(words).map_err(|error| fail(format!("{error}; record was {words:04x?}")))?;
    if predicate.is_empty() {
        return Err(fail("record predicate is missing".to_owned()));
    }
    Ok(ParsedRecord { fields, predicate })
}

/// Whether `word` closes a sentence.
///
/// `hwus` is **not** here: it is the text verb, and a record's verb may be any word
/// or none.
fn is_mood(word: u16) -> bool {
    MOODS.contains(&word)
}

/// Require the sentence to end in a mood.
fn expect_mood_end(words: &[u16]) -> Result<(), DictionaryVolumeError> {
    match words.last() {
        Some(&last) if is_mood(last) => Ok(()),
        _ => Err(DictionaryVolumeError::InvalidEntry(
            "record does not end in a mood",
        )),
    }
}

enum Value {
    Text(String),
    Vector(Vec<u16>),
    Number(u16),
    Uint32(u32),
    Word(u16),
    Clause(Vec<u16>, Vec<bool>),
}

fn read_value(sentence: &Sentence, cursor: &mut usize) -> Result<Value, DictionaryVolumeError> {
    let words = &sentence.words;
    let header = *words
        .get(*cursor)
        .ok_or_else(|| fail("record field is truncated".to_owned()))?;
    if header == DEPENDENT_CLAUSE {
        *cursor += 1;
        let start = *cursor;
        let close = words[start..]
            .iter()
            .rposition(|word| *word == CLAUSE_TAIL)
            .map(|offset| start + offset)
            .ok_or_else(|| fail("dependent clause has no ko close".to_owned()))?;
        let clause_words = words[start..close].to_vec();
        let clause_boundaries = sentence.boundaries[start..close].to_vec();
        *cursor = close + 1;
        return Ok(Value::Clause(clause_words, clause_boundaries));
    }
    // A text literal is its own header word; a uint16 vector is a quote header
    // with sort 4 and two-byte scalars; anything else is a plain uint32 quote.
    // Deciding from the header keeps the readers as the only validators.
    if header == TEXT_QUOTE {
        return take_text(words, cursor)
            .map(Value::Text)
            .map_err(|error| fail(error.to_string()));
    }
    if header == NUMBER_QUOTE {
        return take_number(words, cursor)
            .map(Value::Number)
            .map_err(|error| fail(error.to_string()));
    }
    if header == WORD_NOUN_CLASS {
        *cursor += 1;
        let word = *words
            .get(*cursor)
            .ok_or_else(|| fail("typed word value is truncated".to_owned()))?;
        *cursor += 1;
        return Ok(Value::Word(word));
    }
    let quote = crate::literal::decode_quote_header(header);
    let is_uint16_vector = quote.is_some_and(|item| item.sort == 4 && item.scalar_bytes == 2);
    if is_uint16_vector {
        return take_vector(words, cursor)
            .map(Value::Vector)
            .map_err(|error| fail(error.to_string()));
    }
    take_uint32(words, cursor)
        .map(Value::Uint32)
        .map_err(|error| fail(error.to_string()))
}

pub(super) fn decode_signature(
    dispatch: &[u16],
) -> Result<OperationSignature, DictionaryVolumeError> {
    let mut cursor = 0;
    let verb = take_sequence(dispatch, &mut cursor)?;
    let mood = take_sequence(dispatch, &mut cursor)?;
    let count = *dispatch
        .get(cursor)
        .ok_or_else(|| fail("signature has no argument count".to_owned()))?
        as usize;
    cursor += 1;
    let mut arguments = Vec::with_capacity(count);
    for _ in 0..count {
        let case = take_sequence(dispatch, &mut cursor)?;
        let noun_class = take_sequence(dispatch, &mut cursor)?;
        arguments.push(OperationParameter {
            case_type: ArgumentSlot {
                grammatical_case: case,
                noun_class,
            },
            tag_label: String::new(),
            descriptive_specification: String::new(),
        });
    }
    if cursor != dispatch.len() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation signature dispatch has trailing words",
        ));
    }
    Ok(OperationSignature {
        verb,
        mood,
        arguments,
        results: Vec::new(),
        rust_handler: None,
    })
}

/// An argument's descriptor packs the case sequence then the noun-class sequence,
/// each length-prefixed.
pub(super) fn decode_slot(slot: &[u16]) -> Result<ArgumentSlot, DictionaryVolumeError> {
    let mut cursor = 0;
    let grammatical_case = take_sequence(slot, &mut cursor)?;
    let noun_class = take_sequence(slot, &mut cursor)?;
    if cursor != slot.len() {
        return Err(DictionaryVolumeError::InvalidEntry(
            "operation argument descriptor has trailing words",
        ));
    }
    Ok(ArgumentSlot {
        grammatical_case,
        noun_class,
    })
}

fn take_sequence(words: &[u16], cursor: &mut usize) -> Result<Vec<u16>, DictionaryVolumeError> {
    let count = *words
        .get(*cursor)
        .ok_or_else(|| fail("sequence has no length prefix".to_owned()))? as usize;
    *cursor += 1;
    let end = cursor
        .checked_add(count)
        .ok_or_else(|| fail("sequence length overflows".to_owned()))?;
    let values = words
        .get(*cursor..end)
        .ok_or_else(|| fail("sequence is truncated".to_owned()))?
        .to_vec();
    *cursor = end;
    Ok(values)
}
