//! Reading a value: text frames, vectors, numbers.

//! Named after `tlas hkut` ("value determination", unique translation).
//! Pyac key: `tlas hkut`. Dictionary lookup: *the act of deciding value*.

use super::super::lector::DictionaryReadError;
use super::super::spelling::{
    NOMINATIVE, REALIS, TEXT_QUOTE, TEXT_VERB, UINT32_QUOTE, WORD_NOUN_CLASS,
};
use crate::unembellished_statement::decode_quote_header;

/// **logical-subject**, Pyac key `hpam syas` (Open English WordNet 2025
/// `n:06321115-n`): *"(logic) the first term of a proposition"*. Confirms the
/// sentence's subject is the fixed `expected` key and returns the position just
/// past its nominative case boundary. The returned position is the subject's
/// **end-extremity**, Pyac identifier `hzot dwec`: *"either extremity of
/// something that has length"*.
pub(crate) fn logicalSubject_endExtremity(
    words: &[u16],
    expected: &[u16],
) -> Result<usize, DictionaryReadError> {
    // The `wo` quote is optional: it is written only when the first key word would
    // otherwise read as grammar, and the fixed subjects this is called with
    // (`lyin kwon`, `dvis hnok`, `lwat txik`) are lexical. Both spellings are the
    // same record.
    let start = usize::from(words.first() == Some(&WORD_NOUN_CLASS));
    if words.len() < start + expected.len() + 2 || words[start..start + expected.len()] != *expected
    {
        return Err(DictionaryReadError::InvalidRecord(
            "sentence has an unexpected Pyash subject",
        ));
    }
    // `expected` is a fixed constant that never contains a structural marker, so
    // the value check is unambiguous here. Variable dict keys go through
    // `take_note_logicalSubject`, which uses the boundary flags instead.
    let case = start + expected.len();
    if words[case] != NOMINATIVE {
        return Err(DictionaryReadError::InvalidRecord(
            "subject is missing its nominative case boundary",
        ));
    }
    Ok(case + 1)
}
pub(crate) fn take_textualMatter(
    words: &[u16],
    cursor: &mut usize,
) -> Result<String, DictionaryReadError> {
    if words.get(*cursor) != Some(&TEXT_QUOTE) {
        return Err(DictionaryReadError::InvalidRecord(
            "expected a typed text quote",
        ));
    }
    let count = *words
        .get(*cursor + 1)
        .ok_or(DictionaryReadError::InvalidRecord("truncated text length"))?
        as usize;
    let end = cursor
        .checked_add(2 + count)
        .ok_or(DictionaryReadError::InvalidRecord("text length overflow"))?;
    let payload = words
        .get(*cursor + 2..end)
        .ok_or(DictionaryReadError::InvalidRecord("truncated text payload"))?;
    let value = String::from_utf16(payload)
        .map_err(|_| DictionaryReadError::InvalidRecord("text quote has invalid UTF-16"))?;
    *cursor = end;
    Ok(value)
}
pub(crate) fn take_vector(
    words: &[u16],
    cursor: &mut usize,
) -> Result<Vec<u16>, DictionaryReadError> {
    let header_word = *words
        .get(*cursor)
        .ok_or(DictionaryReadError::InvalidRecord("missing vector quote"))?;
    let header = decode_quote_header(header_word).ok_or(DictionaryReadError::InvalidRecord(
        "invalid vector quote header",
    ))?;
    if header.sort != 4 || header.scalar_bytes != 2 {
        return Err(DictionaryReadError::InvalidRecord(
            "expected a uint16 vector quote",
        ));
    }
    *cursor += 1;
    let count = if header.explicit_vector_length {
        let count = *words
            .get(*cursor)
            .ok_or(DictionaryReadError::InvalidRecord("missing vector length"))?
            as usize;
        *cursor += 1;
        count
    } else {
        header
            .vector_words
            .ok_or(DictionaryReadError::InvalidRecord(
                "unsupported vector thickness",
            ))?
    };
    let end = cursor
        .checked_add(count)
        .ok_or(DictionaryReadError::InvalidRecord("vector length overflow"))?;
    let values = words
        .get(*cursor..end)
        .ok_or(DictionaryReadError::InvalidRecord(
            "truncated vector payload",
        ))?
        .to_vec();
    *cursor = end;
    Ok(values)
}
pub(crate) fn take_uint32(words: &[u16], cursor: &mut usize) -> Result<u32, DictionaryReadError> {
    validityConfirmation_word(words, cursor, UINT32_QUOTE)?;
    let low = *words
        .get(*cursor)
        .ok_or(DictionaryReadError::InvalidRecord("truncated uint32 quote"))?;
    let high = *words
        .get(*cursor + 1)
        .ok_or(DictionaryReadError::InvalidRecord("truncated uint32 quote"))?;
    *cursor += 2;
    Ok(low as u32 | ((high as u32) << 16))
}
pub(crate) fn take_uint32_vector(
    words: &[u16],
    cursor: &mut usize,
) -> Result<Vec<u32>, DictionaryReadError> {
    let header_word = *words
        .get(*cursor)
        .ok_or(DictionaryReadError::InvalidRecord(
            "missing uint32 vector quote",
        ))?;
    let header = decode_quote_header(header_word).ok_or(DictionaryReadError::InvalidRecord(
        "invalid uint32 vector quote header",
    ))?;
    if header.sort != 4 || header.scalar_bytes != 4 {
        return Err(DictionaryReadError::InvalidRecord(
            "expected a uint32 vector quote",
        ));
    }
    *cursor += 1;
    let count = if header.explicit_vector_length {
        let count = *words
            .get(*cursor)
            .ok_or(DictionaryReadError::InvalidRecord(
                "missing uint32 vector length",
            ))? as usize;
        *cursor += 1;
        count
    } else {
        header
            .vector_words
            .ok_or(DictionaryReadError::InvalidRecord(
                "unsupported uint32 vector thickness",
            ))?
    };
    let word_count = count
        .checked_mul(2)
        .ok_or(DictionaryReadError::InvalidRecord(
            "uint32 vector length overflow",
        ))?;
    let end = cursor
        .checked_add(word_count)
        .ok_or(DictionaryReadError::InvalidRecord(
            "uint32 vector length overflow",
        ))?;
    let payload = words
        .get(*cursor..end)
        .ok_or(DictionaryReadError::InvalidRecord(
            "truncated uint32 vector payload",
        ))?;
    let values = payload
        .chunks_exact(2)
        .map(|pair| pair[0] as u32 | ((pair[1] as u32) << 16))
        .collect();
    *cursor = end;
    Ok(values)
}
/// **validity-confirmation**, Pyac identifier `syan hpot` (Open English WordNet 2025
/// `v:00449245-v`): *"make valid or confirm the validity of"*. Confirms that the word
/// at the cursor equals `expected`, then advances past it.
pub(crate) fn validityConfirmation_word(
    words: &[u16],
    cursor: &mut usize,
    expected: u16,
) -> Result<(), DictionaryReadError> {
    if words.get(*cursor) != Some(&expected) {
        return Err(DictionaryReadError::UnexpectedWord {
            expected,
            actual: words.get(*cursor).copied(),
            offset: *cursor,
        });
    }
    *cursor += 1;
    Ok(())
}
/// **validity-confirmation**, Pyac identifier `syan hpot` (Open English WordNet 2025
/// `v:00449245-v`): *"make valid or confirm the validity of"*. Confirms that a sentence
/// ends with the realis marker and has no trailing words: the record's
/// **final-state**, Pyac identifier `hzik mwan`: *"a final state"*.
pub(crate) fn validityConfirmation_finalState(
    words: &[u16],
    cursor: &mut usize,
) -> Result<(), DictionaryReadError> {
    if words.get(*cursor) == Some(&TEXT_VERB) {
        *cursor += 1;
    }
    validityConfirmation_word(words, cursor, REALIS)?;
    if *cursor != words.len() {
        return Err(DictionaryReadError::InvalidRecord(
            "record has trailing words",
        ));
    }
    Ok(())
}
