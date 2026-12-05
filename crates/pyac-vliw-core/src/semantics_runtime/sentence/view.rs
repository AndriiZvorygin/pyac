//! Walking a sentence: where it starts, ends, and what it spans.
#![allow(unsafe_code)]

use super::super::*;
use super::fields::FieldBuilder;

#[derive(Clone, Copy, Default)]
struct QuotePayloadSpan {
    start: u32,
    length: u32,
}

const RAW_TEXT_SPAN: u32 = 1 << 31;

#[derive(Clone, Copy)]
pub(crate) struct SentenceView<'a, W: VliwWord> {
    words: &'a [W],
    start_word_index: usize,
    logical_start: usize,
    token_count: usize,
    quote_payloads: [QuotePayloadSpan; MAX_SENTENCE_FIELDS],
    quote_payload_count: usize,
    quote_payload_overflow: bool,
}
/// A borrowed Phrase-like span over codelet payloads and their header marks.
/// Reads stay on the source page; parsing does not flatten sentences into scratch arrays.
impl<'a, W: VliwWord> SentenceView<'a, W> {
    pub(crate) fn new(
        words: &'a [W],
        start_codelet: usize,
        token_count: usize,
    ) -> SentenceView<'a, W> {
        let mut view = SentenceView {
            words,
            start_word_index: start_codelet * CODELET_WORDS + 1,
            logical_start: 0,
            token_count,
            quote_payloads: [QuotePayloadSpan::default(); MAX_SENTENCE_FIELDS],
            quote_payload_count: 0,
            quote_payload_overflow: false,
        };
        view.discover_quote_payloads();
        view
    }

    pub(crate) fn word_index(&self, index: usize) -> usize {
        self.word_location(index).0
    }

    pub(crate) fn word_index_from(start_word_index: usize, index: usize) -> usize {
        let start_codelet = start_word_index / CODELET_WORDS;
        let start_slot = start_word_index % CODELET_WORDS;
        let first_codelet_words = CODELET_WORDS - start_slot;
        if index < first_codelet_words {
            start_word_index + index
        } else {
            let remaining = index - first_codelet_words;
            (start_codelet + 1 + remaining / (CODELET_WORDS - 1)) * CODELET_WORDS
                + remaining % (CODELET_WORDS - 1)
                + 1
        }
    }

    fn word_location(&self, index: usize) -> (usize, bool) {
        let logical_index = self.logical_start + index;
        if self.quote_payload_overflow {
            return Self::slow_word_location_from(self.words, self.start_word_index, logical_index);
        }
        let mut logical_anchor = 0usize;
        let mut physical_anchor = self.start_word_index;
        for span in &self.quote_payloads[..self.quote_payload_count] {
            if span.length & RAW_TEXT_SPAN == 0 {
                continue;
            }
            let span_start = span.start as usize;
            let span_length = (span.length & !RAW_TEXT_SPAN) as usize;
            if logical_index < span_start {
                return (
                    Self::word_index_from(physical_anchor, logical_index - logical_anchor),
                    false,
                );
            }
            let count_index = span_start - 1;
            let count_word = Self::word_index_from(physical_anchor, count_index - logical_anchor);
            let raw_start = (count_word + 1).div_ceil(CODELET_WORDS) * CODELET_WORDS;
            let span_end = span_start + span_length;
            if logical_index < span_end {
                return (raw_start + logical_index - span_start, true);
            }
            logical_anchor = span_end;
            physical_anchor = raw_start + span_length.div_ceil(CODELET_WORDS) * CODELET_WORDS + 1;
        }
        (
            Self::word_index_from(physical_anchor, logical_index - logical_anchor),
            false,
        )
    }

    fn slow_word_location_from(
        words: &[W],
        start_word_index: usize,
        index: usize,
    ) -> (usize, bool) {
        let mut physical = start_word_index;
        let mut logical = 0usize;
        let mut text_count_pending = false;
        let mut text_units_remaining = 0usize;
        let mut other_quote_count_pending = 0u32;
        let mut other_quote_units_remaining = 0usize;
        let mut raw_remaining = 0usize;
        let mut raw_end = 0usize;
        let mut value_start = true;
        while logical < index {
            if raw_remaining != 0 {
                physical += 1;
                logical += 1;
                raw_remaining -= 1;
                if raw_remaining == 0 {
                    physical = raw_end + 1;
                }
                continue;
            }

            if physical % CODELET_WORDS == 0 {
                physical += 1;
            }
            if physical >= words.len() {
                return (physical, false);
            }
            let codelet = physical / CODELET_WORDS;
            let slot = physical % CODELET_WORDS;
            // SAFETY: the codelet containing the current payload word is in
            // the validated sentence span.
            let header = unsafe { input_word_unchecked(words, codelet * CODELET_WORDS) };
            let complete = header & 1 != 0;
            let boundary = (header & (1 << slot) != 0) == complete;
            let value = unsafe { input_word_unchecked(words, physical) };
            physical += 1;
            logical += 1;

            if text_units_remaining != 0 {
                text_units_remaining -= 1;
            } else if other_quote_units_remaining != 0 {
                other_quote_units_remaining -= 1;
            } else if text_count_pending {
                text_count_pending = false;
                if value > 14 {
                    let raw_start = physical.div_ceil(CODELET_WORDS) * CODELET_WORDS;
                    let raw_codelets = (value as usize).div_ceil(CODELET_WORDS);
                    raw_end = raw_start + raw_codelets * CODELET_WORDS;
                    physical = raw_start;
                    raw_remaining = value as usize;
                } else {
                    text_units_remaining = value as usize;
                }
            } else if other_quote_count_pending != 0 {
                let byte_count = (value as usize)
                    .checked_mul(other_quote_count_pending as usize)
                    .unwrap_or(usize::MAX);
                other_quote_units_remaining = byte_count.div_ceil(2);
                other_quote_count_pending = 0;
            } else if boundary && case_role_bit(value) != 0 {
                value_start = true;
            } else if value_start && value == TEXT_QUOTE {
                text_count_pending = true;
                value_start = false;
            } else {
                if value_start {
                    let quote = super::super::numeric::quote_header(value);
                    if quote.valid != 0 {
                        if quote.explicit != 0 {
                            other_quote_count_pending = quote.scalar_bytes;
                        } else {
                            other_quote_units_remaining = quote.fixed_length as usize;
                        }
                    }
                }
                value_start = false;
            }

            if raw_remaining == 0 && physical % CODELET_WORDS == 0 {
                physical += 1;
            }
        }
        (physical, raw_remaining != 0)
    }

    fn discover_quote_payloads(&mut self) {
        let mut text_count_pending = false;
        let mut text_units_remaining = 0usize;
        let mut other_quote_count_pending = 0u32;
        let mut other_quote_units_remaining = 0usize;
        let mut value_start = true;
        let mut index = 0usize;
        while index < self.token_count {
            let physical = self.word_location(index).0;
            if physical >= self.words.len() {
                self.quote_payload_overflow = true;
                return;
            }
            // SAFETY: sentence collection validated this physical word.
            let value = unsafe { input_word_unchecked(self.words, physical) };
            if text_units_remaining != 0 {
                text_units_remaining -= 1;
            } else if other_quote_units_remaining != 0 {
                other_quote_units_remaining -= 1;
            } else if text_count_pending {
                text_count_pending = false;
                let raw = value > 14;
                if value != 0 && !self.push_quote_payload(index + 1, value as usize, raw) {
                    self.quote_payload_overflow = true;
                    return;
                }
                text_units_remaining = value as usize;
            } else if other_quote_count_pending != 0 {
                let byte_count = (value as usize)
                    .checked_mul(other_quote_count_pending as usize)
                    .unwrap_or(usize::MAX);
                other_quote_units_remaining = byte_count.div_ceil(2);
                other_quote_count_pending = 0;
            } else if self.boundary(index) && case_role_bit(value) != 0 {
                value_start = true;
            } else if value_start && value == TEXT_QUOTE {
                text_count_pending = true;
                value_start = false;
            } else {
                if value_start {
                    let quote = super::super::numeric::quote_header(value);
                    if quote.valid != 0 {
                        if quote.explicit != 0 {
                            other_quote_count_pending = quote.scalar_bytes;
                        } else if quote.fixed_length != 0 {
                            other_quote_units_remaining = quote.fixed_length as usize;
                        }
                    }
                }
                value_start = false;
            }
            index += 1;
        }
    }

    fn push_quote_payload(&mut self, start: usize, length: usize, raw_text: bool) -> bool {
        if self.quote_payload_count == MAX_SENTENCE_FIELDS {
            return false;
        }
        let mut encoded_length = length as u32;
        if raw_text {
            encoded_length |= RAW_TEXT_SPAN;
        }
        self.quote_payloads[self.quote_payload_count] = QuotePayloadSpan {
            start: start as u32,
            length: encoded_length,
        };
        self.quote_payload_count += 1;
        true
    }

    pub(crate) fn is_quote_payload(&self, index: usize) -> bool {
        let logical_index = self.logical_start + index;
        self.quote_payloads[..self.quote_payload_count]
            .iter()
            .any(|span| {
                let start = span.start as usize;
                let length = (span.length & !RAW_TEXT_SPAN) as usize;
                logical_index >= start && logical_index < start + length
            })
    }

    pub(crate) fn word_at_word_index(&self, start_word_index: usize, index: usize) -> u32 {
        let source_index = Self::word_index_from(start_word_index, index);
        // SAFETY: callers validate this index against the collected span.
        unsafe { input_word_unchecked(self.words, source_index) }
    }

    pub(crate) fn word_span_is_valid(&self, start_word_index: usize, token_count: usize) -> bool {
        if token_count == 0 {
            return false;
        }
        start_word_index % CODELET_WORDS != 0
            && Self::word_index_from(start_word_index, token_count - 1) < self.words.len()
    }

    pub(crate) fn len(&self) -> usize {
        self.token_count
    }

    pub(crate) fn subview(&self, start: usize, token_count: usize) -> Option<Self> {
        if token_count == 0 || start > self.token_count || token_count > self.token_count - start {
            return None;
        }
        let mut view = *self;
        view.logical_start += start;
        view.token_count = token_count;
        (view.word_location(token_count - 1).0 < view.words.len()).then_some(view)
    }

    pub(crate) fn token(&self, index: usize) -> Option<u32> {
        if index >= self.token_count {
            return None;
        }
        let value = self.word_at_word_index(self.word_index(index), 0);
        (value <= MAX_U16).then_some(value)
    }

    pub(crate) fn token_unchecked(&self, index: usize) -> u32 {
        let source_index = self.word_index(index);
        // SAFETY: callers validate the logical index against the collected
        // span, whose codelets and payload words were validated on collection.
        unsafe { input_word_unchecked(self.words, source_index) }
    }

    pub(crate) fn token_or_first(&self, index: usize) -> u32 {
        if index < self.token_count {
            self.token_unchecked(index)
        } else if self.token_count > 0 {
            self.token_unchecked(0)
        } else {
            0
        }
    }

    /// Read a payload word by its absolute source index.
    #[cfg(test)]
    pub(crate) fn source_word(&self, source_index: usize) -> u32 {
        // SAFETY: callers pass an index validated by the collected sentence span.
        unsafe { input_word_unchecked(self.words, source_index) }
    }

    pub(crate) fn boundary(&self, index: usize) -> bool {
        if index >= self.token_count {
            return false;
        }
        let (source_index, is_raw) = self.word_location(index);
        if is_raw {
            return false;
        }
        let codelet = source_index / CODELET_WORDS;
        let slot = source_index % CODELET_WORDS;
        let header = word(self.words, codelet, 0);
        let complete = header & 1 != 0;
        (header & (1 << slot) != 0) == complete
    }

    #[cfg(test)]
    pub(crate) fn boundary_unchecked(&self, index: usize) -> bool {
        let (source_index, is_raw) = self.word_location(index);
        if is_raw || self.is_quote_payload(index) {
            return false;
        }
        let codelet = source_index / CODELET_WORDS;
        let slot = source_index % CODELET_WORDS;
        let source_index = codelet * CODELET_WORDS;
        // SAFETY: callers validate the logical index against the collected span.
        let header = unsafe { input_word_unchecked(self.words, source_index) };
        let complete = header & 1 != 0;
        (header & (1 << slot) != 0) == complete
    }
}
/// Validate one sentence and return its payload length and next codelet offset.
/// Scalar span metadata avoids materializing a token buffer on the GPU path.
pub(crate) fn collect_sentence(
    words: &[impl VliwWord],
    codelet_count: usize,
    start: usize,
) -> Result<(usize, usize), u32> {
    collect_sentence_at(words, codelet_count, 0, codelet_count, start)
}
pub(crate) fn collect_sentence_at(
    words: &[impl VliwWord],
    total_codelet_count: usize,
    base_codelet: usize,
    window_codelet_count: usize,
    start: usize,
) -> Result<(usize, usize), u32> {
    if start >= window_codelet_count
        || base_codelet > total_codelet_count
        || window_codelet_count > total_codelet_count - base_codelet
        || total_codelet_count > words.len() / CODELET_WORDS
    {
        return Err(ERROR_MALFORMED_CODELET);
    }
    let mut token_count = 0;
    let mut codelet = start;
    let mut text_count_pending = false;
    let mut text_units_remaining = 0usize;
    let mut other_quote_count_pending = 0u32;
    let mut other_quote_units_remaining = 0usize;
    let mut raw_remaining = 0usize;
    let mut value_start = true;
    loop {
        if codelet >= window_codelet_count {
            return Err(ERROR_MALFORMED_CODELET);
        }
        let absolute_codelet = base_codelet + codelet;
        if raw_remaining != 0 {
            let units = raw_remaining.min(CODELET_WORDS);
            let mut raw_slot = 0;
            while raw_slot < units {
                if word(words, absolute_codelet, raw_slot) > MAX_U16 {
                    return Err(ERROR_MALFORMED_CODELET);
                }
                token_count += 1;
                raw_slot += 1;
            }
            raw_remaining -= units;
            codelet += 1;
            continue;
        }
        let header = word(words, absolute_codelet, 0);
        let complete = header & 1 != 0;
        let mut last_boundary = 0;
        let mut slot = 1;
        while slot < CODELET_WORDS {
            if (header & (1 << slot) != 0) == complete {
                last_boundary = slot;
            }
            slot += 1;
        }
        if complete && last_boundary == 0 {
            return Err(ERROR_MALFORMED_CODELET);
        }
        let last_slot = if complete {
            last_boundary
        } else {
            CODELET_WORDS - 1
        };
        slot = 1;
        while slot <= last_slot {
            let value = word(words, absolute_codelet, slot);
            let boundary = (header & (1 << slot) != 0) == complete;
            if value > MAX_U16 {
                return Err(ERROR_MALFORMED_CODELET);
            }
            token_count += 1;
            let mut wide_text_started = false;
            if text_units_remaining != 0 {
                text_units_remaining -= 1;
            } else if other_quote_units_remaining != 0 {
                other_quote_units_remaining -= 1;
            } else if text_count_pending {
                text_count_pending = false;
                if value > 14 {
                    // Wide text quotes seal the current indexed codelet and
                    // continue in raw codelets, even if earlier fields only
                    // used part of that indexed codelet.
                    if complete {
                        return Err(ERROR_MALFORMED_CODELET);
                    }
                    let mut trailing = slot + 1;
                    while trailing < CODELET_WORDS {
                        if word(words, absolute_codelet, trailing) != 0 {
                            return Err(ERROR_MALFORMED_CODELET);
                        }
                        trailing += 1;
                    }
                    raw_remaining = value as usize;
                    wide_text_started = true;
                } else {
                    text_units_remaining = value as usize;
                }
            } else if other_quote_count_pending != 0 {
                let byte_count = (value as usize)
                    .checked_mul(other_quote_count_pending as usize)
                    .unwrap_or(usize::MAX);
                other_quote_units_remaining = byte_count.div_ceil(2);
                other_quote_count_pending = 0;
                value_start = false;
            } else if boundary && case_role_bit(value) != 0 {
                value_start = true;
            } else if value_start && value == TEXT_QUOTE {
                text_count_pending = true;
                value_start = false;
            } else {
                if value_start {
                    let quote = super::super::numeric::quote_header(value);
                    if quote.valid != 0 {
                        if quote.explicit != 0 {
                            other_quote_count_pending = quote.scalar_bytes;
                        } else {
                            other_quote_units_remaining = quote.fixed_length as usize;
                        }
                    }
                }
                value_start = false;
            }
            if wide_text_started {
                break;
            }
            slot += 1;
        }
        codelet += 1;
        if complete {
            if raw_remaining != 0
                || text_count_pending
                || text_units_remaining != 0
                || other_quote_count_pending != 0
                || other_quote_units_remaining != 0
            {
                return Err(ERROR_MALFORMED_CODELET);
            }
            return Ok((token_count, codelet));
        }
    }
}
pub(crate) fn parse_sentence(
    tokens: &SentenceView<'_, impl VliwWord>,
    parsed: &mut ParsedSentence,
) -> u32 {
    parse_sentence_range(tokens, 0, tokens.len(), parsed)
}
pub(crate) fn parse_sentence_range(
    tokens: &SentenceView<'_, impl VliwWord>,
    start: usize,
    end: usize,
    parsed: &mut ParsedSentence,
) -> u32 {
    if start >= end || end > tokens.len() {
        return ERROR_MALFORMED_CODELET;
    }
    // Clause markers are not phrase boundaries, so a sentence without them can
    // be decoded from the head bitmap alone. This pass cannot fail; it only
    // chooses the decode form, so error order is unchanged.
    let mut has_clause = false;
    let mut index = start;
    while index < end {
        let token = tokens.token_unchecked(index);
        if token == DEPENDENT_CLAUSE || token == CLAUSE_TAIL {
            has_clause = true;
            break;
        }
        index += 1;
    }
    let mut builder = FieldBuilder::new(start);
    let error = if has_clause {
        builder.parse_with_clauses(tokens, start, end)
    } else {
        builder.parse_from_boundaries(tokens, start, end)
    };
    if error != 0 {
        return error;
    }
    builder.finish(parsed)
}
pub(crate) fn clause_tail(
    tokens: &SentenceView<'_, impl VliwWord>,
    start: usize,
    end: usize,
) -> Option<usize> {
    if start >= end || end > tokens.len() {
        return None;
    }
    let mut depth = 0usize;
    let mut index = start;
    while index < end {
        let token = tokens.token_unchecked(index);
        if token == DEPENDENT_CLAUSE {
            depth += 1;
        } else if token == CLAUSE_TAIL {
            if depth == 0 {
                return None;
            }
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}
pub(crate) fn embedded_clause_range(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
) -> Result<(usize, usize), u32> {
    let Some(end) = field.start.checked_add(field.length) else {
        return Err(ERROR_MALFORMED_CODELET);
    };
    if field.length < 3 || end > tokens.len() {
        return Err(ERROR_MALFORMED_CODELET);
    }
    if tokens.token_unchecked(field.start) != DEPENDENT_CLAUSE {
        return Err(ERROR_UNSUPPORTED_CASE);
    }
    let Some(tail) = clause_tail(tokens, field.start, end) else {
        return Err(ERROR_MALFORMED_CODELET);
    };
    if tail + 1 != end {
        return Err(ERROR_MALFORMED_CODELET);
    }
    Ok((field.start + 1, tail))
}
pub(crate) fn next_sentence_is_paragraph_end(
    words: &[impl VliwWord],
    codelet_count: usize,
    base_codelet: usize,
    start: usize,
    routine_end: usize,
) -> Result<bool, u32> {
    if start >= routine_end {
        return Ok(false);
    }
    let (token_count, _) = collect_sentence_at(
        words,
        base_codelet + codelet_count,
        base_codelet,
        codelet_count,
        start,
    )?;
    let tokens = SentenceView::new(words, base_codelet + start, token_count);
    let mut next = ParsedSentence::empty();
    let error = parse_sentence(&tokens, &mut next);
    if error != 0 {
        return Err(error);
    }
    Ok(next.mood == MOOD_PARAGRAPH)
}
pub(crate) fn contains_marked_token(tokens: &SentenceView<'_, impl VliwWord>, target: u32) -> bool {
    let mut index = 0;
    while index < tokens.len() {
        if tokens.boundary(index) && sentence_at!(*tokens, index) == target {
            return true;
        }
        index += 1;
    }
    false
}
