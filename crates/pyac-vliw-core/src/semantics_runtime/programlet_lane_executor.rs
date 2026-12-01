use super::programlet_vector_actions::{
    DIVIDE_VERB, EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, MINIMUM_FIRST, MINIMUM_SECOND,
    SUBTRACT_VERB,
};
use super::*;

/// Read-only float32 lanes supplied to a reduction worker.
///
/// This can describe a counted quote directly, so large vectors do not need to
/// be copied into the small fixed-size local vector frame first.
pub trait ProgramletF32Input {
    fn length(&self) -> usize;

    fn lane_bits(&self, lane: usize) -> Result<u32, u32>;
}

impl ProgramletF32Input for &[u32] {
    fn length(&self) -> usize {
        <[u32]>::len(self)
    }

    fn lane_bits(&self, lane: usize) -> Result<u32, u32> {
        self.get(lane).copied().ok_or(ERROR_VECTOR_WIDTH)
    }
}

/// Worker for independent float32 vector lanes.
pub trait ProgramletLaneExecutor {
    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32>;

    /// Find the finite maximum and its first source index.
    ///
    /// Ties retain the earliest lane, matching the sequential vector action.
    fn maximum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let first = input.lane_bits(0)?;
        let mut maximum = f32::from_bits(first);
        if !maximum.is_finite() {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut maximum_bits = first;
        let mut maximum_index = 0;
        for index in 1..input.length() {
            let bits = input.lane_bits(index)?;
            let value = f32::from_bits(bits);
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            if value > maximum {
                maximum = value;
                maximum_bits = bits;
                maximum_index = index as u32;
            }
        }
        Ok((maximum_bits, maximum_index))
    }

    /// Find the finite **minimum**, Pyac compound `psec bwit` (*"the smallest
    /// possible quantity"*), and its first source index. Ties retain the
    /// earliest lane, matching the sequential vector action.
    fn minimum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let first = input.lane_bits(0)?;
        let mut minimum = f32::from_bits(first);
        if !minimum.is_finite() {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut minimum_bits = first;
        let mut minimum_index = 0;
        for index in 1..input.length() {
            let bits = input.lane_bits(index)?;
            let value = f32::from_bits(bits);
            if !value.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            if value < minimum {
                minimum = value;
                minimum_bits = bits;
                minimum_index = index as u32;
            }
        }
        Ok((minimum_bits, minimum_index))
    }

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

    /// Apply pairwise **minimum**, Pyac compound `psec bwit` (*"the smallest possible quantity"*).
    fn minimum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        if left.len() != right.len() || left.len() != output.len() {
            return Err(ERROR_MALFORMED);
        }
        for ((left, right), output) in left.iter().zip(right).zip(output) {
            let left = f32::from_bits(*left);
            let right = f32::from_bits(*right);
            let value = if right < left { right } else { left };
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
            let maximum_action = sentence.verb_length == 2
                && verb == MAXIMUM_FIRST
                && view.token_unchecked(sentence.verb_start + 1) == MAXIMUM_SECOND;
            let minimum_action = sentence.verb_length == 2
                && verb == MINIMUM_FIRST
                && view.token_unchecked(sentence.verb_start + 1) == MINIMUM_SECOND;
            let vector_action = match sentence.verb_length {
                1 => matches!(
                    verb,
                    PLUS | MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB | EXPONENTIAL_VERB
                ),
                2 => maximum_action || minimum_action,
                _ => false,
            };
            let operand_shape = if verb == EXPONENTIAL_VERB {
                sentence.field(COMITATIVE).is_none()
            } else if maximum_action {
                true
            } else if minimum_action {
                true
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
