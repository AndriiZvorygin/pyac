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

#[cfg(feature = "shader-f64")]
pub trait ProgramletF64Input {
    fn length(&self) -> usize;

    fn lane_bits(&self, lane: usize) -> Result<u64, u32>;
}

/// Operation selected by a validated Pyac vector sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramletF32Operation {
    Add,
    Maximum,
    Minimum,
    Multiply,
    Subtract,
    Divide,
    Exponential,
}

/// Mutable lane view for an elementwise float32 vector action.
///
/// One object owns the read and write path so invocation working-storage
/// inputs and outputs can be mapped safely, including in-place operations.
pub trait ProgramletF32Map {
    fn length(&self) -> usize;

    fn input_lane_bits(&mut self, input: usize, lane: usize) -> Result<u32, u32>;

    fn write_lane_bits(&mut self, lane: usize, bits: u32) -> Result<(), u32>;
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

    /// Apply one elementwise operation to wide float32 inputs and stream its
    /// result to the declared destination. The default implementation is the
    /// sequential reference; device workers can batch the lanes into one
    /// kernel launch without widening the interpreter's local vector frame.
    fn map_wide_f32(
        &mut self,
        lanes: &mut dyn ProgramletF32Map,
        scalar: Option<u32>,
        operation: ProgramletF32Operation,
    ) -> Result<(), u32> {
        apply_wide_f32(lanes, scalar, operation)
    }

    #[cfg(feature = "shader-f64")]
    fn add_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        apply_f64_lanes(left, right, output, PLUS)
    }

    #[cfg(feature = "shader-f64")]
    fn maximum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        apply_f64_lanes(left, right, output, MAXIMUM_FIRST)
    }

    #[cfg(feature = "shader-f64")]
    fn minimum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        apply_f64_lanes(left, right, output, MINIMUM_FIRST)
    }

    #[cfg(feature = "shader-f64")]
    fn multiply_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        apply_f64_lanes(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            MULTIPLY,
        )
    }

    #[cfg(feature = "shader-f64")]
    fn subtract_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        apply_f64_lanes(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            SUBTRACT_VERB,
        )
    }

    #[cfg(feature = "shader-f64")]
    fn divide_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        apply_f64_lanes(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            DIVIDE_VERB,
        )
    }

    #[cfg(feature = "shader-f64")]
    fn exponential_f64(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        apply_f64_lanes(input, input, output, EXPONENTIAL_VERB)
    }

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

    #[cfg(feature = "shader-f64")]
    fn maximum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let first = input.lane_bits(0)?;
        let mut maximum = f64::from_bits(first);
        if !maximum.is_finite() {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut maximum_bits = first;
        let mut maximum_index = 0;
        for index in 1..input.length() {
            let bits = input.lane_bits(index)?;
            let value = f64::from_bits(bits);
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
    /// possible quantity"*), retaining the earliest source index on ties.
    #[cfg(feature = "shader-f64")]
    fn minimum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let first = input.lane_bits(0)?;
        let mut minimum = f64::from_bits(first);
        if !minimum.is_finite() {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut minimum_bits = first;
        let mut minimum_index = 0;
        for index in 1..input.length() {
            let bits = input.lane_bits(index)?;
            let value = f64::from_bits(bits);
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
            return Err(ERROR_MALFORMED_VECTOR);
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
            return Err(ERROR_MALFORMED_VECTOR);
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
            return Err(ERROR_MALFORMED_VECTOR);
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
            return Err(ERROR_MALFORMED_VECTOR);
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
            return Err(ERROR_MALFORMED_VECTOR);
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
            return Err(ERROR_MALFORMED_VECTOR);
        }
        for (input, output) in input.iter().zip(output) {
            *output = super::programlet_exponential_f32(f32::from_bits(*input))?.to_bits();
        }
        Ok(())
    }
}

fn apply_wide_f32(
    lanes: &mut dyn ProgramletF32Map,
    scalar: Option<u32>,
    operation: ProgramletF32Operation,
) -> Result<(), u32> {
    let length = lanes.length();
    if length == 0 {
        return Err(ERROR_VECTOR_WIDTH);
    }
    let vector_operand = matches!(
        operation,
        ProgramletF32Operation::Add
            | ProgramletF32Operation::Maximum
            | ProgramletF32Operation::Minimum
    );
    if vector_operand {
        if scalar.is_some() {
            return Err(ERROR_MALFORMED_VECTOR);
        }
    } else if matches!(
        operation,
        ProgramletF32Operation::Multiply
            | ProgramletF32Operation::Subtract
            | ProgramletF32Operation::Divide
    ) {
        if scalar.is_none() {
            return Err(ERROR_MALFORMED_VECTOR);
        }
    } else if operation == ProgramletF32Operation::Exponential {
        if scalar.is_some() {
            return Err(ERROR_MALFORMED_VECTOR);
        }
    } else {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }

    // Validate the full operation before changing the destination, matching
    // the small-vector path's all-or-nothing sentence behavior.
    for write in [false, true] {
        for lane in 0..length {
            let left_bits = lanes.input_lane_bits(0, lane)?;
            let left = f32::from_bits(left_bits);
            if !left.is_finite() {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            let right = if vector_operand {
                let bits = lanes.input_lane_bits(1, lane)?;
                let value = f32::from_bits(bits);
                if !value.is_finite() {
                    return Err(ERROR_FLOAT_DOMAIN);
                }
                Some(value)
            } else {
                scalar.map(f32::from_bits)
            };
            let value = match operation {
                ProgramletF32Operation::Add => left + right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                ProgramletF32Operation::Maximum => {
                    let right = right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                    if right > left { right } else { left }
                }
                ProgramletF32Operation::Minimum => {
                    let right = right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                    if right < left { right } else { left }
                }
                ProgramletF32Operation::Multiply => left * right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                ProgramletF32Operation::Subtract => left - right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                ProgramletF32Operation::Divide => {
                    let divisor = right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                    if divisor == 0.0 {
                        return Err(ERROR_DIVISION_BY_ZERO);
                    }
                    left / divisor
                }
                ProgramletF32Operation::Exponential => super::programlet_exponential_f32(left)?,
            };
            if !value.is_finite()
                && !(operation == ProgramletF32Operation::Subtract
                    && value.to_bits() == f32::NEG_INFINITY.to_bits())
            {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            if write {
                lanes.write_lane_bits(lane, value.to_bits())?;
            }
        }
    }
    Ok(())
}

#[cfg(feature = "shader-f64")]
fn apply_f64_lanes(
    left_words: &[u32],
    right_words: &[u32],
    output_words: &mut [u32],
    verb: u32,
) -> Result<(), u32> {
    if left_words.len() % 2 != 0 || output_words.len() != left_words.len() {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let vector_operand = matches!(verb, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST);
    if (vector_operand && right_words.len() != left_words.len())
        || (!vector_operand
            && matches!(verb, MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB)
            && right_words.len() != 2)
    {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let lane_count = left_words.len() / 2;
    for lane in 0..lane_count {
        let offset = lane * 2;
        let left_bits = u64::from(left_words[offset]) | (u64::from(left_words[offset + 1]) << 32);
        let left = f64::from_bits(left_bits);
        let right = if vector_operand {
            let right_bits =
                u64::from(right_words[offset]) | (u64::from(right_words[offset + 1]) << 32);
            Some(f64::from_bits(right_bits))
        } else if matches!(verb, MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB) {
            Some(f64::from_bits(
                u64::from(right_words[0]) | (u64::from(right_words[1]) << 32),
            ))
        } else {
            None
        };
        let value = match verb {
            PLUS => left + right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MAXIMUM_FIRST => right
                .map(|right| if right > left { right } else { left })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MINIMUM_FIRST => right
                .map(|right| if right < left { right } else { left })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MULTIPLY => left * right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            SUBTRACT_VERB => left - right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            DIVIDE_VERB => {
                let divisor = right.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                if divisor == 0.0 {
                    return Err(ERROR_DIVISION_BY_ZERO);
                }
                left / divisor
            }
            EXPONENTIAL_VERB => super::programlet_exponential_f64(left)?,
            _ => return Err(ERROR_UNSUPPORTED_VECTOR),
        };
        if !value.is_finite()
            && !(verb == SUBTRACT_VERB && value.to_bits() == f64::NEG_INFINITY.to_bits())
        {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let bits = value.to_bits();
        output_words[offset] = bits as u32;
        output_words[offset + 1] = (bits >> 32) as u32;
    }
    Ok(())
}

/// Sequential reference worker for float32 vector lanes.
pub struct SequentialProgramletLaneExecutor;

impl ProgramletLaneExecutor for SequentialProgramletLaneExecutor {
    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        if left.len() != right.len() || left.len() != output.len() {
            return Err(ERROR_MALFORMED_VECTOR);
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
