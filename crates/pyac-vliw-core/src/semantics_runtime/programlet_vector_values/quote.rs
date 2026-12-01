use super::*;

pub(crate) struct F32QuoteInput<'a, W: VliwWord> {
    tokens: SentenceView<'a, W>,
    start_word_index: usize,
    payload_offset: usize,
    length: usize,
}

impl<W: VliwWord> ProgramletF32Input for F32QuoteInput<'_, W> {
    fn length(&self) -> usize {
        self.length
    }

    fn lane_bits(&self, lane: usize) -> Result<u32, u32> {
        if lane >= self.length {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let cursor = self.payload_offset + lane * 2;
        let bits = self
            .tokens
            .word_at_word_index(self.start_word_index, cursor)
            | (self
                .tokens
                .word_at_word_index(self.start_word_index, cursor + 1)
                << 16);
        if bits & 0x7f80_0000 == 0x7f80_0000 {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        Ok(bits)
    }
}

pub(crate) fn f32_quote_input_at<'a, W: VliwWord>(
    tokens: &SentenceView<'a, W>,
    start_word_index: usize,
    token_count: usize,
) -> Result<F32QuoteInput<'a, W>, u32> {
    if token_count == 0 || !tokens.word_span_is_valid(start_word_index, token_count) {
        return Err(ERROR_MALFORMED);
    }
    let header_word = tokens.word_at_word_index(start_word_index, 0);
    let header = quote_header(header_word);
    if header.valid == 0 || (header.sort, header.scalar_bytes) != (6, 4) {
        return Err(ERROR_UNSUPPORTED);
    }
    if header_word & 0x0700 == 0 {
        return Err(ERROR_UNSUPPORTED);
    }
    let (length, payload_offset): (usize, usize) = if header.explicit != 0 {
        if token_count < 2 {
            return Err(ERROR_MALFORMED);
        }
        (tokens.word_at_word_index(start_word_index, 1) as usize, 2)
    } else {
        (
            header.fixed_length.checked_div(2).ok_or(ERROR_MALFORMED)? as usize,
            1,
        )
    };
    if length == 0
        || length > MAX_U16 as usize
        || payload_offset.checked_add(length * 2) != Some(token_count)
    {
        return Err(ERROR_VECTOR_WIDTH);
    }
    Ok(F32QuoteInput {
        tokens: *tokens,
        start_word_index,
        payload_offset,
        length,
    })
}

macro_rules! write_float32_lane {
    ($tokens:ident, $start:ident, $cursor:ident, $length:ident, $value:ident, $lane:literal) => {
        if $length > $lane {
            let lane_cursor = $cursor + $lane * 2;
            let low = $tokens.word_at_word_index($start, lane_cursor)
                | ($tokens.word_at_word_index($start, lane_cursor + 1) << 16);
            if low & 0x7f80_0000 == 0x7f80_0000 {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            array_put!(&mut $value.values, $lane, low);
        }
    };
}

macro_rules! write_float64_lane {
    ($tokens:ident, $start:ident, $cursor:ident, $length:ident, $value:ident, $lane:literal, $low_slot:literal, $high_slot:literal) => {
        if $length > $lane {
            let lane_cursor = $cursor + $lane * 4;
            let low = $tokens.word_at_word_index($start, lane_cursor)
                | ($tokens.word_at_word_index($start, lane_cursor + 1) << 16);
            let high = $tokens.word_at_word_index($start, lane_cursor + 2)
                | ($tokens.word_at_word_index($start, lane_cursor + 3) << 16);
            if high & 0x7ff0_0000 == 0x7ff0_0000 {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            array_put!(&mut $value.values, $low_slot, low);
            array_put!(&mut $value.values, $high_slot, high);
        }
    };
}

pub(super) fn vector_from_quote(
    tokens: &SentenceView<'_, impl VliwWord>,
    start_word_index: usize,
    token_count: usize,
) -> Result<ProgramletVectorValue, u32> {
    if !tokens.word_span_is_valid(start_word_index, token_count) {
        return Err(ERROR_MALFORMED);
    }
    let header_word = tokens.word_at_word_index(start_word_index, 0);
    let header = quote_header(header_word);
    if header.valid == 0 || !matches!((header.sort, header.scalar_bytes), (4, 2) | (6, 4) | (6, 8))
    {
        return Err(ERROR_UNSUPPORTED);
    }
    if header_word & 0x0700 == 0 {
        return Err(ERROR_UNSUPPORTED);
    }
    let mut cursor = 1;
    let end = token_count;
    let words_per_lane = header.scalar_bytes as usize / 2;
    if words_per_lane == 0 {
        return Err(ERROR_MALFORMED);
    }
    let length = if header.explicit != 0 {
        if cursor >= end {
            return Err(ERROR_MALFORMED);
        }
        let length = tokens.word_at_word_index(start_word_index, cursor) as usize;
        cursor += 1;
        length
    } else {
        header
            .fixed_length
            .checked_div(words_per_lane as u32)
            .ok_or(ERROR_MALFORMED)? as usize
    };
    let kind = match (header.sort, header.scalar_bytes) {
        (4, 2) => VALUE_VECTOR_U16,
        (6, 4) => VALUE_VECTOR_FLOAT32,
        (6, 8) => VALUE_VECTOR_FLOAT64,
        _ => return Err(ERROR_UNSUPPORTED),
    };
    let max_length = if kind == VALUE_VECTOR_U16 {
        RESULT_WORDS
    } else {
        MAX_VECTOR_LANES
    };
    if length == 0 || length > max_length || cursor + length * words_per_lane != end {
        return Err(ERROR_VECTOR_WIDTH);
    }

    let mut value = ProgramletVectorValue {
        kind,
        length,
        ..ProgramletVectorValue::EMPTY
    };
    if kind == VALUE_VECTOR_U16 {
        let mut lane = 0;
        while lane < length {
            array_put!(
                &mut value.values,
                lane,
                tokens.word_at_word_index(start_word_index, cursor + lane) & 0xffff
            );
            lane += 1;
        }
    } else if kind == VALUE_VECTOR_FLOAT32 {
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 0);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 1);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 2);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 3);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 4);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 5);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 6);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 7);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 8);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 9);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 10);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 11);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 12);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 13);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 14);
        write_float32_lane!(tokens, start_word_index, cursor, length, value, 15);
    } else {
        #[cfg(not(feature = "shader-f64"))]
        return Err(ERROR_UNSUPPORTED);
        #[cfg(feature = "shader-f64")]
        {
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 0, 0, 1);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 1, 2, 3);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 2, 4, 5);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 3, 6, 7);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 4, 8, 9);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 5, 10, 11);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 6, 12, 13);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 7, 14, 15);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 8, 16, 17);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 9, 18, 19);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 10, 20, 21);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 11, 22, 23);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 12, 24, 25);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 13, 26, 27);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 14, 28, 29);
            write_float64_lane!(tokens, start_word_index, cursor, length, value, 15, 30, 31);
        }
    }
    Ok(value)
}

/// Select one element from a counted array quote without copying the full array
/// into the 16-lane programlet vector frame.
pub(super) fn select_quote_element(
    tokens: &SentenceView<'_, impl VliwWord>,
    start_word_index: usize,
    token_count: usize,
    lane: usize,
) -> Result<ProgramletNumber, u32> {
    if !tokens.word_span_is_valid(start_word_index, token_count) {
        return Err(ERROR_MALFORMED);
    }
    let header_word = tokens.word_at_word_index(start_word_index, 0);
    let header = quote_header(header_word);
    if header.valid == 0 || !matches!((header.sort, header.scalar_bytes), (4, 2) | (6, 4) | (6, 8))
    {
        return Err(ERROR_UNSUPPORTED);
    }
    if header_word & 0x0700 == 0 {
        return Err(ERROR_UNSUPPORTED);
    }
    let words_per_lane = header.scalar_bytes as usize / 2;
    let (length, payload_offset) = if header.explicit != 0 {
        if token_count < 2 {
            return Err(ERROR_MALFORMED);
        }
        (
            tokens.word_at_word_index(start_word_index, 1) as usize,
            2usize,
        )
    } else {
        (
            header
                .fixed_length
                .checked_div(words_per_lane as u32)
                .ok_or(ERROR_MALFORMED)? as usize,
            1usize,
        )
    };
    let payload_words = length.checked_mul(words_per_lane).ok_or(ERROR_MALFORMED)?;
    if length == 0
        || length > MAX_U16 as usize
        || payload_offset.checked_add(payload_words) != Some(token_count)
    {
        return Err(ERROR_VECTOR_WIDTH);
    }
    if lane >= length {
        return Err(ERROR_VECTOR_WIDTH);
    }
    if header.sort == 4 && header.scalar_bytes == 2 {
        return Ok(ProgramletNumber {
            bits: tokens.word_at_word_index(start_word_index, payload_offset + lane) & 0xffff,
            high: 0,
            kind: VALUE_UNSIGNED,
        });
    }
    #[cfg(not(feature = "shader-f64"))]
    if header.scalar_bytes == 8 {
        return Err(ERROR_UNSUPPORTED);
    }

    let lane_offset = payload_offset + lane * words_per_lane;
    let low = tokens.word_at_word_index(start_word_index, lane_offset)
        | (tokens.word_at_word_index(start_word_index, lane_offset + 1) << 16);
    let value = if header.scalar_bytes == 4 {
        if low & 0x7f80_0000 == 0x7f80_0000 {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        ProgramletNumber {
            bits: low,
            high: 0,
            kind: VALUE_FLOAT32,
        }
    } else {
        #[cfg(feature = "shader-f64")]
        {
            let high = tokens.word_at_word_index(start_word_index, lane_offset + 2)
                | (tokens.word_at_word_index(start_word_index, lane_offset + 3) << 16);
            if high & 0x7ff0_0000 == 0x7ff0_0000 {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            ProgramletNumber {
                bits: low,
                high,
                kind: VALUE_FLOAT64,
            }
        }
        #[cfg(not(feature = "shader-f64"))]
        unreachable!()
    };
    Ok(value)
}
