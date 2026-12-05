use super::*;

fn token_count(words: &[impl VliwWord], start: usize, group_len: usize) -> Option<usize> {
    if group_len == 0 || word(words, start + group_len - 1, 0) & 1 == 0 {
        return None;
    }
    let last = start + group_len - 1;
    let mut final_boundary = 0;
    let mut slot = 1;
    while slot < CODELET_WORDS {
        if word(words, last, 0) & (1 << slot) != 0 {
            final_boundary = slot;
        }
        slot += 1;
    }
    (final_boundary != 0).then_some((group_len - 1) * (CODELET_WORDS - 1) + final_boundary)
}

fn token(words: &[impl VliwWord], start: usize, group_len: usize, offset: usize) -> Option<u32> {
    if offset >= group_len * (CODELET_WORDS - 1) {
        return None;
    }
    let codelet = start + offset / (CODELET_WORDS - 1);
    let slot = offset % (CODELET_WORDS - 1) + 1;
    Some(word(words, codelet, slot))
}

fn boundary(words: &[impl VliwWord], start: usize, offset: usize) -> bool {
    let codelet = start + offset / (CODELET_WORDS - 1);
    let slot = offset % (CODELET_WORDS - 1) + 1;
    let header = word(words, codelet, 0);
    (header & (1 << slot) != 0) == (header & 1 != 0)
}

fn expect(
    words: &[impl VliwWord],
    start: usize,
    group_len: usize,
    offset: &mut usize,
    expected: u32,
    is_boundary: bool,
) -> bool {
    let valid = token(words, start, group_len, *offset) == Some(expected)
        && boundary(words, start, *offset) == is_boundary;
    *offset += 1;
    valid
}

pub(super) fn mutable_vector_declaration(
    words: &[impl VliwWord],
    start: usize,
    group_len: usize,
) -> Result<(NameSpan, usize), u32> {
    let length = token_count(words, start, group_len).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    if length < 11
        || token(words, start, group_len, 0) != Some(FLOAT_CLASS)
        || token(words, start, group_len, 1) != Some(PLURAL_WIDTH)
        || token(words, start, group_len, 2) != Some(VECTOR_GRAMMAR)
        || token(words, start, group_len, length - 2) != Some(VARIABLE)
        || token(words, start, group_len, length - 1) != Some(REALIS)
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }

    let mut offset = 3;
    if !expect(words, start, group_len, &mut offset, NAME_TYPE, false) {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let name_start = offset;
    while offset < length
        && !(boundary(words, start, offset)
            && token(words, start, group_len, offset) == Some(NOMINATIVE))
    {
        offset += 1;
    }
    if offset == name_start || offset >= length {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let name = NameSpan {
        start: name_start,
        length: offset - name_start,
    };
    offset += 1;

    if !expect(words, start, group_len, &mut offset, NUMBER_QUOTE, false) {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let vector_length = token(words, start, group_len, offset).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
    if vector_length == 0 || vector_length > MAX_U16 as usize {
        return Err(ERROR_VECTOR_WIDTH);
    }
    offset += 1;
    if !expect(words, start, group_len, &mut offset, INSTRUMENTAL, true)
        || !expect(words, start, group_len, &mut offset, VARIABLE, false)
        || !expect(words, start, group_len, &mut offset, REALIS, true)
        || offset != length
    {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    Ok((name, vector_length))
}

pub(super) fn mutable_vector_group(
    words: &[impl VliwWord],
    start: usize,
    group_len: usize,
) -> Option<CoreResult> {
    if token(words, start, group_len, 0) != Some(FLOAT_CLASS)
        || token(words, start, group_len, 1) != Some(PLURAL_WIDTH)
        || token(words, start, group_len, 2) != Some(VECTOR_GRAMMAR)
    {
        return None;
    }
    match mutable_vector_declaration(words, start, group_len) {
        Ok((_, length)) if length <= MAX_VECTOR_LANES => {
            let mut result = CoreResult::empty();
            result.value_kind = VALUE_VECTOR_FLOAT32;
            result.length = length as u32;
            result.consumed_codelets = group_len as u32;
            Some(result)
        }
        Ok(_) => Some(CoreResult::failure(ERROR_VECTOR_WIDTH, group_len as u32)),
        Err(error) => Some(CoreResult::failure(error, group_len as u32)),
    }
}
