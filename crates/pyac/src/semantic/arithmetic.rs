//! Scalar arithmetic: decode a codelet, then run it.

//! Named after `kfik hgut` ("arithmetic", unique translation).
//! Pyac key: `kfik hgut`. Dictionary lookup: *the branch of pure mathematics dealing with the theory of numerical calculations*.

use super::kind::*;
use super::misapprehension::*;
use super::variable_quantity::{
    decode_numericalQuantity_vector_arithmetic, implement_numericalQuantity_vector_arithmetic,
    looks_like_numericalQuantity_vector_arithmetic,
};
use super::word_form::*;
use crate::WORDS_PER_CODELET;

/// **validity-confirmation**, Pyac identifier `syan hpot` (Open English WordNet 2025
/// `v:00449245-v`): *"make valid or confirm the validity of"*. Confirms that the word
/// at `index` equals `expected`, or reports an invalid shape.
pub(super) fn validityConfirmation(
    words: &[u16; WORDS_PER_CODELET],
    index: usize,
    expected: u16,
) -> Result<(), SemanticError> {
    let actual = words[index];
    if actual == expected {
        Ok(())
    } else {
        Err(SemanticError::InvalidShape {
            index,
            expected,
            actual,
        })
    }
}
pub fn decode_numericalQuantity_plus(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<NumericPlusInstruction, SemanticError> {
    let instruction = decode_numericalQuantity_arithmetic(words)?;
    if instruction.operator != NumericOperator::Plus {
        return Err(SemanticError::UnsupportedOperator {
            actual: instruction.operator.word(),
        });
    }
    if instruction.operand_case != NumericOperandCase::To {
        return Err(SemanticError::UnsupportedCase { actual: words[6] });
    }
    Ok(NumericPlusInstruction {
        ob: instruction.ob,
        to: instruction.operand,
    })
}
pub fn decode_numericalQuantity_arithmetic(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<NumericArithmeticInstruction, SemanticError> {
    validityConfirmation(words, 0, HEAD)?;
    validityConfirmation(words, 1, NUMBER_QUOTE)?;
    validityConfirmation(words, 3, ACCUSATIVE_CASE)?;
    validityConfirmation(words, 4, NUMBER_QUOTE)?;
    let operand_case = NumericOperandCase::from_word(words[6])
        .ok_or(SemanticError::UnsupportedCase { actual: words[6] })?;
    validityConfirmation(words, 8, DEONTIC_MOOD)?;
    let operator = NumericOperator::from_word(words[7])
        .ok_or(SemanticError::UnsupportedOperator { actual: words[7] })?;
    for (index, actual) in words.iter().enumerate().skip(9) {
        if *actual != 0 {
            return Err(SemanticError::NonzeroTail {
                index,
                actual: *actual,
            });
        }
    }
    Ok(NumericArithmeticInstruction {
        operator,
        ob: words[2],
        operand: words[5],
        operand_case,
    })
}
/// Saturating exponentiation, matching the JavaScript reference backend:
/// the result is truncated and clamped into the unsigned 16-bit range.
fn saturating_power(base: u16, exponent: u16) -> u64 {
    let mut result: u64 = 1;
    let mut factor: u64 = u64::from(base);
    let mut remaining = exponent;
    while remaining > 0 {
        if remaining & 1 == 1 {
            result = result.saturating_mul(factor);
        }
        remaining >>= 1;
        if remaining > 0 {
            factor = factor.saturating_mul(factor);
        }
    }
    result.min(u64::from(u16::MAX))
}
pub fn implement_numericalQuantity_plus(instruction: &NumericPlusInstruction) -> u16 {
    instruction.ob.saturating_add(instruction.to)
}
pub fn implement_numericalQuantity_arithmetic(
    instruction: &NumericArithmeticInstruction,
) -> Result<u64, SemanticError> {
    implement_numericalQuantity_pair(instruction.operator, instruction.ob, instruction.operand)
}
pub(super) fn implement_numericalQuantity_pair(
    operator: NumericOperator,
    left: u16,
    right: u16,
) -> Result<u64, SemanticError> {
    match operator {
        NumericOperator::Plus => Ok(u64::from(left.saturating_add(right))),
        NumericOperator::Subtract => Ok(u64::from(left.saturating_sub(right))),
        NumericOperator::Multiply => Ok(u64::from(left) * u64::from(right)),
        NumericOperator::Divide => {
            if right == 0 {
                return Err(SemanticError::DivisionByZero);
            }
            Ok(u64::from(left / right))
        }
        NumericOperator::Xor => Ok(u64::from(left ^ right)),
        NumericOperator::Exponential => Ok(saturating_power(left, right)),
        NumericOperator::Remains => {
            if right == 0 {
                return Err(SemanticError::DivisionByZero);
            }
            Ok(u64::from(left % right))
        }
    }
}
/// **additive-inverse**, Pyac key `qrat hcen` (Open English WordNet 2025
/// `n:13865200-n`): *"(mathematics) one of a pair of numbers whose sum is
/// zero"*. Decodes the additive-inverse codelet, confirming the fixed zero
/// bound and the deontic mood, and returns the quantity it inverts.
pub fn decode_numericalQuantity_additiveInverse(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<NumericInvertInstruction, SemanticError> {
    validityConfirmation(words, 0, HEAD)?;
    validityConfirmation(words, 1, NUMBER_QUOTE)?;
    validityConfirmation(words, 3, ACCUSATIVE_CASE)?;
    validityConfirmation(words, 4, NUMBER_QUOTE)?;
    validityConfirmation(words, 6, DATIVE_CASE)?;
    validityConfirmation(words, 7, INVERT)?;
    validityConfirmation(words, 8, DEONTIC_MOOD)?;
    for (index, actual) in words.iter().enumerate().skip(9) {
        if *actual != 0 {
            return Err(SemanticError::NonzeroTail {
                index,
                actual: *actual,
            });
        }
    }
    let bound = words[5];
    if bound != 0 {
        return Err(SemanticError::UnsupportedBound { actual: bound });
    }
    Ok(NumericInvertInstruction { ob: words[2] })
}
/// **additive-inverse**, Pyac key `qrat hcen` (Open English WordNet 2025
/// `n:13865200-n`): *"(mathematics) one of a pair of numbers whose sum is
/// zero"*. Negates the decoded quantity, returning the number that sums with
/// it to zero.
pub fn implement_numericalQuantity_additiveInverse(instruction: &NumericInvertInstruction) -> i64 {
    -i64::from(instruction.ob)
}
pub fn implement_numericalQuantity_plus_constituentUnit(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<u16, SemanticError> {
    let instruction = decode_numericalQuantity_plus(words)?;
    Ok(implement_numericalQuantity_plus(&instruction))
}
pub fn implement_numericalQuantity_arithmetic_constituentUnit(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<u64, SemanticError> {
    let instruction = decode_numericalQuantity_arithmetic(words)?;
    implement_numericalQuantity_arithmetic(&instruction)
}
/// **additive-inverse**, Pyac key `qrat hcen` (Open English WordNet 2025
/// `n:13865200-n`): *"(mathematics) one of a pair of numbers whose sum is
/// zero"*. Decodes and runs the additive-inverse codelet as one constituent
/// unit, returning the signed result.
pub fn implement_numericalQuantity_additiveInverse_constituentUnit(
    words: &[u16; WORDS_PER_CODELET],
) -> Result<i64, SemanticError> {
    let instruction = decode_numericalQuantity_additiveInverse(words)?;
    Ok(implement_numericalQuantity_additiveInverse(&instruction))
}
pub fn implement_numericalQuantity_constituentUnit(
    words: &[u16; WORDS_PER_CODELET],
) -> Option<Result<NumericCodeletValue, SemanticError>> {
    if looks_like_numericalQuantity_vector_arithmetic(words) {
        return Some(
            decode_numericalQuantity_vector_arithmetic(words)
                .and_then(|instruction| implement_numericalQuantity_vector_arithmetic(&instruction))
                .map(NumericCodeletValue::Vector),
        );
    }
    if words[7] == INVERT || words[6] == DATIVE_CASE {
        return Some(
            implement_numericalQuantity_additiveInverse_constituentUnit(words)
                .map(NumericCodeletValue::Signed),
        );
    }
    if words[1] == NUMBER_QUOTE
        && words[3] == ACCUSATIVE_CASE
        && words[4] == NUMBER_QUOTE
        && words[8] == DEONTIC_MOOD
    {
        return Some(
            implement_numericalQuantity_arithmetic_constituentUnit(words)
                .map(NumericCodeletValue::Unsigned),
        );
    }
    None
}
