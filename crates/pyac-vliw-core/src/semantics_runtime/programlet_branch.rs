use super::*;

#[derive(Clone, Copy)]
pub(super) struct ProgramletConditionalActionArms {
    pub(super) conditional_at: usize,
    pub(super) first_start: usize,
    pub(super) first_end: usize,
    pub(super) first_action: ParsedSentence,
    pub(super) alternative_start: usize,
    pub(super) alternative_end: usize,
    pub(super) alternative: ParsedSentence,
    pub(super) has_alternative: bool,
}

pub(super) fn parse_programlet_conditional_action_arms(
    tokens: &SentenceView<'_, impl VliwWord>,
    arms: &mut ProgramletConditionalActionArms,
) -> u32 {
    *arms = ProgramletConditionalActionArms {
        conditional_at: 0,
        first_start: 0,
        first_end: 0,
        first_action: ParsedSentence::empty(),
        alternative_start: 0,
        alternative_end: 0,
        alternative: ParsedSentence::empty(),
        has_alternative: false,
    };
    let mut conditional_at = None;
    let mut index = 0;
    while index < tokens.len() {
        if tokens.boundary(index) && sentence_at!(*tokens, index) == CONDITIONAL {
            conditional_at = Some(index);
            break;
        }
        index += 1;
    }
    let Some(conditional_at) = conditional_at else {
        return ERROR_UNSUPPORTED_PROGRAM;
    };
    if conditional_at == 0 {
        return ERROR_MALFORMED_PROGRAM;
    }
    let mut first_mood = conditional_at + 1;
    while first_mood < tokens.len()
        && (!tokens.boundary(first_mood)
            || !matches!(
                sentence_at!(*tokens, first_mood),
                REALIS | DEONTIC | MOOD_RETURN | MOOD_PARAGRAPH
            ))
    {
        first_mood += 1;
    }
    if first_mood == tokens.len()
        || !matches!(sentence_at!(*tokens, first_mood), DEONTIC | MOOD_RETURN)
    {
        return ERROR_UNSUPPORTED_PROGRAM;
    }
    let mut first_action = ParsedSentence::empty();
    let first_action_error = parse_sentence_range(
        tokens,
        conditional_at + 1,
        first_mood + 1,
        &mut first_action,
    );
    if first_action_error != 0 {
        return first_action_error;
    }
    if !matches!(first_action.mood, DEONTIC | MOOD_RETURN) {
        return ERROR_UNSUPPORTED_PROGRAM;
    }
    let has_alternative = first_mood + 1 < tokens.len();
    let mut alternative = ParsedSentence::empty();
    if has_alternative {
        let error = parse_sentence_range(tokens, first_mood + 1, tokens.len(), &mut alternative);
        if error != 0 {
            return error;
        }
        if !matches!(alternative.mood, DEONTIC | MOOD_RETURN) {
            return ERROR_UNSUPPORTED_PROGRAM;
        }
    }
    *arms = ProgramletConditionalActionArms {
        conditional_at,
        first_start: conditional_at + 1,
        first_end: first_mood + 1,
        first_action,
        alternative_start: first_mood + 1,
        alternative_end: tokens.len(),
        alternative,
        has_alternative,
    };
    0
}

pub(super) fn rebase_programlet_sentence(
    sentence: ParsedSentence,
    start: usize,
) -> Option<ParsedSentence> {
    let mut rebased = sentence;
    rebased.verb_start = rebased.verb_start.checked_sub(start)?;
    let mut field_index = 0;
    while field_index < rebased.field_count {
        let field = &mut rebased.fields[field_index];
        field.start = field.start.checked_sub(start)?;
        field_index += 1;
    }
    Some(rebased)
}

pub(super) fn parse_programlet_dependency_sentence(
    tokens: &SentenceView<'_, impl VliwWord>,
    sentence: &mut ParsedSentence,
) -> u32 {
    if !contains_marked_token(tokens, CONDITIONAL) {
        return parse_sentence(tokens, sentence);
    }
    let mut arms = ProgramletConditionalActionArms {
        conditional_at: 0,
        first_start: 0,
        first_end: 0,
        first_action: ParsedSentence::empty(),
        alternative_start: 0,
        alternative_end: 0,
        alternative: ParsedSentence::empty(),
        has_alternative: false,
    };
    let error = parse_programlet_conditional_action_arms(tokens, &mut arms);
    if error != 0 {
        return error;
    }
    *sentence = arms.first_action;
    0
}

pub(super) fn programlet_branch(
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    slots: &[NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
    selected_action: &mut ParsedSentence,
    has_selected_action: &mut bool,
) -> u32 {
    let mut conditional_at = None;
    let mut index = 0;
    while index < tokens.len() {
        if tokens.boundary(index) && sentence_at!(*tokens, index) == CONDITIONAL {
            conditional_at = Some(index);
            break;
        }
        index += 1;
    }
    let Some(conditional_at) = conditional_at else {
        return ERROR_UNSUPPORTED_PROGRAM;
    };
    if conditional_at == 0 {
        return ERROR_MALFORMED_PROGRAM;
    }
    let predicate = if matches!(
        sentence_at!(*tokens, conditional_at - 1),
        NEGATORY_QUANTIFIER | AND_GRAMMAR | OR_GRAMMAR
    ) {
        match evaluate_boolean_expression_with_env(
            tokens,
            0,
            conditional_at + 1,
            symbols,
            arguments,
            slots,
        ) {
            Ok(value) => value,
            Err(error) => return error,
        }
    } else {
        let mut accusative_at = None;
        let mut source_at = None;
        index = 0;
        while index < conditional_at {
            if tokens.boundary(index) {
                if sentence_at!(*tokens, index) == ACCUSATIVE {
                    accusative_at = Some(index);
                } else if sentence_at!(*tokens, index) == SOURCE {
                    source_at = Some(index);
                }
            }
            index += 1;
        }
        let Some(accusative_at) = accusative_at else {
            return ERROR_MALFORMED_PROGRAM;
        };
        let Some(source_at) = source_at else {
            return ERROR_MALFORMED_PROGRAM;
        };
        if source_at <= accusative_at || source_at + 2 != conditional_at {
            return ERROR_UNSUPPORTED_PROGRAM;
        }
        let mut left = ProgramletNumber::EMPTY;
        let left_error = comparison_operand(
            tokens,
            0,
            accusative_at,
            symbols,
            arguments,
            slots,
            &mut left,
        );
        if left_error != 0 {
            return left_error;
        }
        let mut right = ProgramletNumber::EMPTY;
        let right_error = comparison_operand(
            tokens,
            accusative_at + 1,
            source_at,
            symbols,
            arguments,
            slots,
            &mut right,
        );
        if right_error != 0 {
            return right_error;
        }
        if !comparison_operands_compatible(left, right) {
            return ERROR_UNSUPPORTED_PROGRAM;
        }
        let ordering = compare_programlet_numbers(left, right);
        match sentence_at!(*tokens, source_at + 1) {
            EQUALLY => ordering == 1,
            TINY => ordering == 0,
            GIANT => ordering == 2,
            _ => return ERROR_UNSUPPORTED_PROGRAM,
        }
    };

    let mut arms = ProgramletConditionalActionArms {
        conditional_at: 0,
        first_start: 0,
        first_end: 0,
        first_action: ParsedSentence::empty(),
        alternative_start: 0,
        alternative_end: 0,
        alternative: ParsedSentence::empty(),
        has_alternative: false,
    };
    let arms_error = parse_programlet_conditional_action_arms(tokens, &mut arms);
    if arms_error != 0 {
        return arms_error;
    }
    *has_selected_action = predicate || arms.has_alternative;
    *selected_action = if predicate {
        arms.first_action
    } else {
        arms.alternative
    };
    0
}

pub(super) fn read_optional_programlet_number(
    present: bool,
    field: SentenceField,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    slots: &[NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
    value: &mut ProgramletNumber,
) -> u32 {
    if !present {
        return 0;
    }
    let error = resolve_programlet_value(tokens, field, symbols, arguments, slots, value);
    if error != 0 {
        return error;
    }
    if !matches!(value.kind, VALUE_UNSIGNED | VALUE_SIGNED) {
        return ERROR_UNSUPPORTED_PROGRAM;
    }
    0
}

pub(super) fn unsigned_programlet_operand(
    present: bool,
    value: ProgramletNumber,
) -> Result<u32, u32> {
    if !present {
        return Ok(0);
    }
    if value.kind == VALUE_SIGNED && (value.bits as i32) < 0 {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }
    if value.bits > MAX_U16 {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    Ok(value.bits)
}

pub(super) fn first_present_operand(
    first_present: bool,
    first: u32,
    second_present: bool,
    second: u32,
) -> Result<u32, u32> {
    if first_present {
        Ok(first)
    } else if second_present {
        Ok(second)
    } else {
        Err(ERROR_MALFORMED_PROGRAM)
    }
}
