//! Operation signatures: the dispatch key, its slots, and its results.

//! Named after `srim` ("signature mark", unique translation).
//! Pyac key: `srim`. Dictionary lookup: *a mark made by signing*.

use super::error_slip::SourceError;
use super::consciousness_entry::{ArgumentRecord, SignatureRecord};
use super::economic_value::take_linearSequence;

pub(super) fn signatureMark_parser(words: &[u16], line: usize) -> Result<SignatureRecord, SourceError> {
    let mut cursor = 0usize;
    let unsupported = || SourceError::Unsupported {
        line,
        text: "operation signature has an invalid dispatch key".to_owned(),
    };
    let verb = take_linearSequence(words, &mut cursor).ok_or_else(unsupported)?;
    let mood = take_linearSequence(words, &mut cursor).ok_or_else(unsupported)?;
    let count = *words.get(cursor).ok_or_else(unsupported)? as usize;
    cursor += 1;
    let mut arguments = Vec::with_capacity(count);
    for _ in 0..count {
        let grammatical_case = take_linearSequence(words, &mut cursor).ok_or_else(unsupported)?;
        let noun_class = take_linearSequence(words, &mut cursor).ok_or_else(unsupported)?;
        arguments.push(ArgumentRecord {
            grammatical_case,
            noun_class,
        });
    }
    if cursor != words.len() {
        return Err(unsupported());
    }
    Ok(SignatureRecord {
        verb,
        mood,
        arguments,
        results: Vec::new(),
        rust_handler: None,
    })
}
