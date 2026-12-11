//! Numeric and conditional semantics: what a codelet computes.
//!
//! A decoder reads a codelet's words into an instruction; an executor runs that
//! instruction. Keeping decode separate from implement is what would let another
//! destination share the decoding and differ only in how the arithmetic is
//! performed — that is why the two are distinct steps even though the CPU
//! interpreter is currently the only destination.
//!
//! - `words`        — the HNUC words the decoders compare against
//! - `types`        — the decoded instruction shapes
//! - `errors`       — `SemanticError`
//! - `arithmetic`   — scalar decode and implement
//! - `vectors`      — elementwise vector arithmetic
//! - `conditionals` — comparison and arm selection

#[path = "semantic/arithmetic.rs"]
mod arithmetic;
#[path = "semantic/conditional.rs"]
mod conditional;
#[path = "semantic/kind.rs"]
mod kind;
#[path = "semantic/misapprehension.rs"]
mod misapprehension;
#[path = "semantic/variable_quantity.rs"]
mod variable_quantity;
#[path = "semantic/word_form.rs"]
mod word_form;

pub use arithmetic::{
    decode_numericalQuantity_additiveInverse, decode_numericalQuantity_arithmetic,
    decode_numericalQuantity_plus, implement_numericalQuantity_additiveInverse,
    implement_numericalQuantity_additiveInverse_constituentUnit,
    implement_numericalQuantity_arithmetic, implement_numericalQuantity_arithmetic_constituentUnit,
    implement_numericalQuantity_constituentUnit, implement_numericalQuantity_plus,
    implement_numericalQuantity_plus_constituentUnit,
};
pub use conditional::{
    decode_conditional_numericalQuantity, implement_conditional_numericalQuantity,
    implement_conditional_numericalQuantity_constituentUnit,
};
pub use kind::{
    ConditionalNumberInstruction, NumericArithmeticInstruction, NumericCodeletValue,
    NumericInvertInstruction, NumericOperandCase, NumericOperator, NumericPlusInstruction,
    NumericVectorArithmeticInstruction, NumericVectorOperand,
};
pub use misapprehension::SemanticError;
pub use variable_quantity::{
    decode_numericalQuantity_vector_arithmetic, implement_numericalQuantity_vector_arithmetic,
};
pub use word_form::GOLDEN_NUMERIC_PLUS_CODELET;

#[cfg(test)]
#[path = "semantic/tests.rs"]
mod tests;
