use super::programlet_vector_actions::{
    DIVIDE_VERB, EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, SUBTRACT_VERB,
};
use super::*;

/// Worker for independent float32 vector lanes.
pub trait ProgramletLaneExecutor {
    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32>;

    fn maximum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        if left.len() != right.len() || left.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        for ((left, right), output) in left.iter().zip(right).zip(output) {
            let left = f32::from_bits(*left);
            let right = f32::from_bits(*right);
            let value = if right > left { right } else { left };
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            *output = value.to_bits();
        }
        Ok(())
    }

    fn multiply_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        if input.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        let scalar = f32::from_bits(scalar);
        for (input, output) in input.iter().zip(output) {
            let value = f32::from_bits(*input) * scalar;
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            *output = value.to_bits();
        }
        Ok(())
    }

    fn subtract_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        if input.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        let scalar = f32::from_bits(scalar);
        for (input, output) in input.iter().zip(output) {
            let value = f32::from_bits(*input) - scalar;
            if !value.is_finite() && value.to_bits() != f32::NEG_INFINITY.to_bits() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            *output = value.to_bits();
        }
        Ok(())
    }

    fn divide_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        if input.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        let scalar = f32::from_bits(scalar);
        for (input, output) in input.iter().zip(output) {
            if scalar == 0.0 {
                return Err(ERROR_DIVISION_BY_ZERO);
            }
            let value = f32::from_bits(*input) / scalar;
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            *output = value.to_bits();
        }
        Ok(())
    }

    fn exponential_f32(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        if input.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        for (input, output) in input.iter().zip(output) {
            *output = super::programlet_exponential_f32(f32::from_bits(*input))?.to_bits();
        }
        Ok(())
    }
}

/// Sequential reference worker for float32 vector lanes.
pub struct SequentialProgramletLaneExecutor;

impl ProgramletLaneExecutor for SequentialProgramletLaneExecutor {
    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        if left.len() != right.len() || left.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        for ((left, right), output) in left.iter().zip(right).zip(output) {
            let value = f32::from_bits(*left) + f32::from_bits(*right);
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            *output = value.to_bits();
        }
        Ok(())
    }
}

/// Quick syntax check for a programlet that may contain an offloadable float32 vector action.
pub fn has_programlet_vector_lane_candidate(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
) -> bool {
    if base_codelet > words.len() / CODELET_WORDS
        || codelet_count > words.len() / CODELET_WORDS - base_codelet
    {
        return false;
    }
    let mut cursor = 0;
    while cursor < codelet_count {
        let Ok((token_count, next)) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        ) else {
            return false;
        };
        let view = SentenceView::new(words, base_codelet + cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        if parse_sentence(&view, &mut sentence) != 0 {
            return false;
        }
        if sentence.mood == DEONTIC && matches!(sentence.verb_length, 1 | 2) {
            let verb = sentence_at!(view, sentence.verb_start);
            let vector_action = match sentence.verb_length {
                1 => matches!(
                    verb,
                    PLUS | MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB | EXPONENTIAL_VERB
                ),
                2 => {
                    verb == MAXIMUM_FIRST
                        && view.token_unchecked(sentence.verb_start + 1) == MAXIMUM_SECOND
                }
                _ => false,
            };
            let operand_shape = if verb == EXPONENTIAL_VERB {
                sentence.field(COMITATIVE).is_none()
            } else {
                sentence.field(COMITATIVE).is_some()
            };
            if vector_action
                && operand_shape
                && sentence.field(SOURCE).is_some()
                && sentence.field(DESTINATION).is_some()
            {
                return true;
            }
        }
        cursor = next;
    }
    false
}
