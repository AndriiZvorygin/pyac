use super::*;

#[derive(Clone, Copy)]
pub(super) struct SentenceParseState {
    pub(super) value_start: usize,
    pub(super) clause_depth: usize,
    pub(super) seen_roles: u64,
    pub(super) field_count: usize,
    pub(super) verb_start: usize,
    pub(super) verb_length: usize,
    pub(super) mood: u32,
}

impl SentenceParseState {
    pub(super) const fn new(start: usize) -> Self {
        Self {
            value_start: start,
            clause_depth: 0,
            seen_roles: 0,
            field_count: 0,
            verb_start: 0,
            verb_length: 0,
            mood: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct SentenceParseTransition {
    pub(super) state: SentenceParseState,
    pub(super) field: SentenceField,
    pub(super) writes_field: bool,
    pub(super) complete: bool,
    pub(super) error: u32,
}

#[inline(never)]
pub(super) fn advance_sentence_parse(
    mut state: SentenceParseState,
    token: u32,
    boundary: bool,
    index: usize,
    end: usize,
) -> SentenceParseTransition {
    let mut transition = SentenceParseTransition {
        state,
        field: SentenceField::EMPTY,
        writes_field: false,
        complete: false,
        error: 0,
    };

    if token == DEPENDENT_CLAUSE {
        state.clause_depth += 1;
        transition.state = state;
        return transition;
    }
    if token == CLAUSE_TAIL {
        if state.clause_depth == 0 {
            transition.error = ERROR_MALFORMED_CASE;
        } else {
            state.clause_depth -= 1;
            transition.state = state;
        }
        return transition;
    }
    if state.clause_depth != 0 || !boundary {
        return transition;
    }

    let role_bit = case_role_bit(token);
    if role_bit != 0 {
        if state.value_start >= index
            || state.field_count >= MAX_SENTENCE_FIELDS
            || state.seen_roles & role_bit != 0
        {
            transition.error = ERROR_MALFORMED_CASE;
            return transition;
        }
        transition.field = SentenceField {
            role: token,
            start: state.value_start,
            length: index - state.value_start,
        };
        transition.writes_field = true;
        state.seen_roles |= role_bit;
        state.field_count += 1;
        state.value_start = index + 1;
        transition.state = state;
        return transition;
    }

    if matches!(
        token,
        MOOD_DEFINITION | REALIS | DEONTIC | CONDITIONAL | MOOD_RETURN | MOOD_PARAGRAPH
    ) {
        // Verbs are optional for copula sentences, so a zero-length verb is legal
        // under any mood. The oracle and `accept_boundary` implement the same
        // spec, so both must allow it.
        let verb_length = index - state.value_start;
        if state.mood != 0 || index + 1 != end {
            transition.error = ERROR_MALFORMED_CASE;
            return transition;
        }
        state.verb_start = state.value_start;
        state.verb_length = verb_length;
        state.mood = token;
        transition.state = state;
        transition.complete = true;
        return transition;
    }

    transition.error = ERROR_UNSUPPORTED_CASE;
    transition
}

/// The previous token-by-token parser, retained only as the oracle for the
/// bitmap-derived decoder. Production code must use `parse_sentence_range`.
pub(super) fn parse_sentence_range_legacy(
    tokens: &SentenceView<'_, impl VliwWord>,
    start: usize,
    end: usize,
    parsed: &mut ParsedSentence,
) -> u32 {
    if start >= end || end > tokens.len() {
        return ERROR_MALFORMED_CODELET;
    }
    let mut result = ParsedSentence::empty();
    let mut state = SentenceParseState::new(start);
    let mut index = start;
    let mut source_index = tokens.word_index(start);
    let mut codelet = source_index / CODELET_WORDS;
    let mut slot = source_index % CODELET_WORDS;
    let mut header = tokens.source_word(codelet * CODELET_WORDS);
    while index < end {
        let token = tokens.source_word(source_index);
        let complete = header & 1 != 0;
        let boundary = state.clause_depth == 0
            && token != DEPENDENT_CLAUSE
            && token != CLAUSE_TAIL
            && ((header & (1 << slot) != 0) == complete);
        let transition = advance_sentence_parse(state, token, boundary, index, end);
        if transition.error != 0 {
            return transition.error;
        }
        state = transition.state;
        if transition.writes_field {
            // Production enforces the tag rules in `accept_boundary`; the oracle
            // must agree, so the same check runs here.
            let end = transition.field.start + transition.field.length;
            // Propagate the tag check's identity: collapsing it would make the
            // oracle disagree with the production parser on the same input.
            let tag_error =
                crate::sentence::fields::validate_field_tags(tokens, transition.field.start, end);
            if tag_error != 0 {
                return tag_error;
            }
            array_put!(&mut result.fields, state.field_count - 1, transition.field);
        }
        if transition.complete {
            result.field_count = state.field_count;
            result.verb_start = state.verb_start;
            result.verb_length = state.verb_length;
            result.mood = state.mood;
            *parsed = result;
            return 0;
        }
        index += 1;
        if index < end {
            if slot == CODELET_WORDS - 1 {
                codelet += 1;
                slot = 1;
                source_index = codelet * CODELET_WORDS + slot;
                header = tokens.source_word(codelet * CODELET_WORDS);
            } else {
                slot += 1;
                source_index += 1;
            }
        }
    }
    // Ended without a mood. Production's `accept_boundary` reports the same
    // condition under the case identity, so the oracle must too.
    ERROR_MALFORMED_CASE
}
