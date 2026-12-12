use super::super::programlet_effects::{SentenceEffects, derive_sentence_effects};
use super::super::programlet_vector_composition::is_programlet_dot_product_store;
use super::*;

pub(crate) fn is_supported_local_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    if contains_marked_token(tokens, CONDITIONAL) {
        if sentence.field(DESTINATION).is_some_and(|destination| {
            let mut name = NameSpan::EMPTY;
            let mut kind = 0;
            typed_name_span(tokens, destination, &mut name, &mut kind) == 0
                && kind == VALUE_VECTOR_FLOAT
        }) {
            return false;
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
        if parse_programlet_conditional_action_arms(tokens, &mut arms) != 0 || !arms.has_alternative
        {
            return false;
        }
        let (Some(first_tokens), Some(alternative_tokens), Some(first), Some(alternative)) = (
            tokens.subview(arms.first_start, arms.first_end - arms.first_start),
            tokens.subview(
                arms.alternative_start,
                arms.alternative_end - arms.alternative_start,
            ),
            rebase_programlet_sentence(arms.first_action, arms.first_start),
            rebase_programlet_sentence(arms.alternative, arms.alternative_start),
        ) else {
            return false;
        };
        if !is_supported_local_action(&first, &first_tokens)
            || !is_supported_local_action(&alternative, &alternative_tokens)
        {
            return false;
        }
        let mut effects = SentenceEffects::EMPTY;
        return derive_sentence_effects(sentence, tokens, &mut effects) == 0 && !effects.opaque;
    }
    if contains_marked_token(tokens, DEPENDENT_CLAUSE) {
        return false;
    }
    if super::super::programlet_actions::is_supported_text_action(sentence, tokens) {
        return true;
    }
    let verb = sentence_at!(*tokens, sentence.verb_start);
    if is_supported_rank_two_dot_product_store(sentence, tokens) {
        return true;
    }
    if let Some(destination) = sentence.field(DESTINATION) {
        let mut output_name = NameSpan::EMPTY;
        let mut output_kind = 0;
        if typed_name_span(tokens, destination, &mut output_name, &mut output_kind) == 0
            && output_kind == VALUE_VECTOR_FLOAT
        {
            return is_supported_vector_local_action(sentence, tokens, verb);
        }
    }
    if sentence.verb_length != 1 {
        return false;
    }
    let supported = matches!(
        verb,
        PLUS | SUBTRACT | MULTIPLY | DIVIDE | EXPONENTIAL | XOR | REMAINS | INVERT | BOOLEAN_VERB
    );
    if !supported {
        return false;
    }
    let Some(destination) = sentence.field(DESTINATION) else {
        return false;
    };
    let mut output_name = NameSpan::EMPTY;
    let mut output_kind = 0;
    if typed_name_span(tokens, destination, &mut output_name, &mut output_kind) != 0
        || (verb == BOOLEAN_VERB && output_kind != VALUE_BOOLEAN)
        || (verb != BOOLEAN_VERB && output_kind != VALUE_NUMBER)
    {
        return false;
    }
    let mut index = 0usize;
    while index < sentence.field_count {
        if !matches!(
            array_at!(sentence.fields, index).role,
            ACCUSATIVE
                | SOURCE
                | INSTRUMENTAL
                | COMITATIVE
                | PERLATIVE
                | SEQUENCE_WAY
                | DESTINATION
        ) {
            return false;
        }
        index += 1;
    }
    true
}

fn is_supported_rank_two_dot_product_store(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    const REQUIRED_ROLES: [u32; 5] = [
        ACCUSATIVE,
        INSTRUMENTAL,
        DESTINATION,
        LOCATIVE,
        SEQUENCE_WAY,
    ];

    if !is_programlet_dot_product_store(sentence, tokens)
        || sentence.field_count != REQUIRED_ROLES.len()
    {
        return false;
    }
    let mut field_index = 0;
    while field_index < sentence.field_count {
        let role = array_at!(sentence.fields, field_index).role;
        if !REQUIRED_ROLES.contains(&role) {
            return false;
        }
        field_index += 1;
    }
    for role in REQUIRED_ROLES {
        if sentence.field(role).is_none() {
            return false;
        }
    }

    // This signature distinguishes a row from each matrix and a lane in the
    // output. Its operands are typed by the enclosing routine signature, so
    // their action fields are intentionally bare names.
    let mut effects = SentenceEffects::EMPTY;
    derive_sentence_effects(sentence, tokens, &mut effects) == 0
        && !effects.opaque
        && effects.loop_index_read
}

pub(crate) fn is_supported_vector_local_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    verb: u32,
) -> bool {
    use super::super::programlet_vector_actions::{
        DIVIDE_VERB, EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, MINIMUM_FIRST,
        MINIMUM_SECOND, SUBTRACT_VERB,
    };

    let expected_roles: &[u32] = match verb {
        PLUS if sentence.verb_length == 1 => &[SOURCE, COMITATIVE, DESTINATION],
        MAXIMUM_FIRST
            if sentence.verb_length == 2
                && sentence_at!(*tokens, sentence.verb_start + 1) == MAXIMUM_SECOND =>
        {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        MINIMUM_FIRST
            if sentence.verb_length == 2
                && sentence_at!(*tokens, sentence.verb_start + 1) == MINIMUM_SECOND =>
        {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB if sentence.verb_length == 1 => {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        EXPONENTIAL_VERB if sentence.verb_length == 1 => &[SOURCE, DESTINATION],
        _ => return false,
    };
    if sentence.field_count != expected_roles.len() {
        return false;
    }
    let mut seen = 0u32;
    let mut index = 0usize;
    while index < sentence.field_count {
        let role = array_at!(sentence.fields, index).role;
        let Some(role_index) = expected_roles.iter().position(|expected| *expected == role) else {
            return false;
        };
        let bit = 1u32 << role_index;
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
        index += 1;
    }
    seen == (1u32 << expected_roles.len()) - 1
}
