//! The semantic error and its display.

//! Named after `hliim pcat` ("misapprehension", unique translation).
//! Pyac key: `hliim pcat`. Dictionary lookup: *an understanding of something that is not correct*.

/// The Pyac compound an error identity is spelled with, when the runtime knows
/// one. A trace that says `dlek hwot` saves a reader a hex lookup; the number is
/// still printed beside it, because the number is what a wire trace carries.
fn error_name(identity: u32) -> &'static str {
    match pyac_vliw_core::error_identity::ErrorIdentity::from_identity(identity) {
        Some(known) => known.name(),
        None => "unrecognized",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticError {
    InvalidShape {
        index: usize,
        expected: u16,
        actual: u16,
    },
    NonzeroTail {
        index: usize,
        actual: u16,
    },
    UnsupportedOperator {
        actual: u16,
    },
    UnsupportedCase {
        actual: u16,
    },
    UnsupportedBound {
        actual: u16,
    },
    UnsupportedVectorWidth {
        actual: usize,
        maximum: usize,
    },
    InvalidBranchShape {
        index: usize,
        expected: u16,
        actual: u16,
    },
    UnsupportedBranch,
    VectorWidthMismatch {
        left: usize,
        right: usize,
    },
    UnsupportedCodelet,
    DivisionByZero,
    NonFiniteFloat,
    Fixed16Domain,
    MalformedStorageSection,
    MalformedProgramlet,
    /// A malformed programlet that named the part which failed, as an error
    /// identity word pair. Retaining the pair is why the core assigns distinct
    /// identities per failure site: collapsing them to
    /// `MalformedProgramlet` discards the only fact that says where to look.
    MalformedProgramletAt {
        identity: u32,
    },
    /// A required field, operand, or option was absent. The core reports this
    /// under the `pxon` (*unavailable*) identity, distinct from a value that is
    /// present and distorted.
    MalformedProgramletUnavailable,
    /// Two operands or types do not correspond (`hyis tsos`, *mismatch*).
    ProgramletMismatch,
    UnsupportedProgramlet,
    ExcessReturn,
    InadequateReturn,
    ProgramletVectorWidth,
    ProgramletDuplicateSignature,
    ProgramletFrameCapacity,
    ProgramletConstantWrite,
    ProgramletStepBudget,
    ProgramletProgramCapacity,
    ProgramletCallDepth,
}
impl SemanticError {
    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the short designator naming this error.
    pub fn label(&self) -> &'static str {
        match self {
            Self::InvalidShape { .. } => "malformed-codelet",
            Self::NonzeroTail { .. } => "nonzero-tail",
            Self::UnsupportedOperator { .. } => "unsupported-operator",
            Self::UnsupportedCase { .. } => "unsupported-case",
            Self::UnsupportedBound { .. } => "unsupported-sentence",
            Self::UnsupportedVectorWidth { .. } => "unsupported-vector-width",
            Self::InvalidBranchShape { .. } => "malformed-branch",
            Self::UnsupportedBranch => "unsupported-branch",
            Self::VectorWidthMismatch { .. } => "vector-width-mismatch",
            Self::UnsupportedCodelet => "unsupported-codelet",
            Self::DivisionByZero => "division-by-zero",
            Self::NonFiniteFloat => "non-finite-float",
            Self::Fixed16Domain => "fixed16-domain",
            Self::MalformedStorageSection => "malformed-storage-section",
            Self::MalformedProgramlet => "malformed-programlet",
            Self::MalformedProgramletAt { .. } => "malformed-programlet",
            Self::MalformedProgramletUnavailable => "malformed-programlet-unavailable",
            Self::ProgramletMismatch => "programlet-mismatch",
            Self::UnsupportedProgramlet => "unsupported-programlet",
            Self::ExcessReturn => "excess-return",
            Self::InadequateReturn => "inadequate-return",
            Self::ProgramletVectorWidth => "programlet-vector-width",
            Self::ProgramletDuplicateSignature => "programlet-duplicate-signature",
            Self::ProgramletFrameCapacity => "programlet-frame-capacity",
            Self::ProgramletConstantWrite => "programlet-constant-write",
            Self::ProgramletStepBudget => "programlet-step-budget",
            Self::ProgramletProgramCapacity => "programlet-program-capacity",
            Self::ProgramletCallDepth => "programlet-call-depth",
        }
    }
}
impl std::fmt::Display for SemanticError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidShape {
                index,
                expected,
                actual,
            } => write!(
                formatter,
                "numeric-plus marker at word {index} expected 0x{expected:04x}, got 0x{actual:04x}"
            ),
            Self::NonzeroTail { index, actual } => {
                write!(
                    formatter,
                    "numeric-plus tail at word {index} is 0x{actual:04x}"
                )
            }
            Self::UnsupportedOperator { actual } => {
                write!(
                    formatter,
                    "numeric arithmetic operator 0x{actual:04x} is unsupported"
                )
            }
            Self::UnsupportedCase { actual } => write!(
                formatter,
                "numeric arithmetic has an unsupported operand case 0x{actual:04x}"
            ),
            Self::UnsupportedBound { actual } => {
                write!(
                    formatter,
                    "numeric invert only supports a zero bound, got {actual}"
                )
            }
            Self::UnsupportedVectorWidth { actual, maximum } => write!(
                formatter,
                "numeric vector arithmetic width {actual} is outside the supported range 2..={maximum}"
            ),
            Self::InvalidBranchShape {
                index,
                expected,
                actual,
            } => write!(
                formatter,
                "conditional branch word {index} expected 0x{expected:04x}, got 0x{actual:04x}"
            ),
            Self::UnsupportedBranch => {
                formatter.write_str("the conditional branch shape is not supported (`gyot crac`)")
            }
            Self::VectorWidthMismatch { left, right } => write!(
                formatter,
                "numeric vector arithmetic requires equal operand widths, got {left} and {right} (`dlek gjat`)"
            ),
            Self::UnsupportedCodelet => formatter.write_str("the codelet family is unsupported"),
            Self::DivisionByZero => {
                formatter.write_str("numeric division cannot divide by zero (`dvis zron`)")
            }
            Self::NonFiniteFloat => {
                formatter.write_str("floating-point values and results must remain finite (`hlin bwit`)")
            }
            Self::Fixed16Domain => {
                formatter.write_str("fixed-point result is outside the supported u16 range (`hgot hnuc`)")
            }
            Self::MalformedStorageSection => {
                formatter.write_str("the PyAC storage section packet is malformed")
            }
            Self::MalformedProgramlet => {
                formatter.write_str("the canonical Pyash programlet is malformed (`hwot hfam`)")
            }
            Self::MalformedProgramletAt { identity } => write!(
                formatter,
                "the canonical Pyash programlet is malformed (`{}`, {identity:08x})",
                error_name(*identity),
            ),
            Self::MalformedProgramletUnavailable => formatter.write_str(
                "the canonical Pyash programlet is missing a required field (`pxon hwot`)",
            ),
            Self::ProgramletMismatch => formatter.write_str(
                "programlet operands or types do not correspond (`hyis tsos`)",
            ),
            Self::UnsupportedProgramlet => {
                formatter.write_str("the canonical Pyash programlet form is not supported (`hput kruk`)")
            }
            Self::ExcessReturn => formatter.write_str(
                "excess return (`klok hwit`): a V1 routine must end with exactly one zero-verb `fe` carrying one nominative result immediately before the paragraph close",
            ),
            Self::InadequateReturn => formatter.write_str(
                "inadequate return (`pret hwit`): expected one zero-verb `fe` with one nominative result immediately before the paragraph close",
            ),
            Self::ProgramletVectorWidth => {
                formatter.write_str("programlet vector lane extent is unsupported (`dlek gjat`)")
            }
            Self::ProgramletDuplicateSignature => {
                formatter.write_str("duplicate operation signature (`nyis hkup`)")
            }
            Self::ProgramletFrameCapacity => {
                formatter.write_str("the programlet runtime frame capacity was exceeded (`tram hkot`)")
            }
            Self::ProgramletConstantWrite => {
                formatter.write_str("a programlet attempted to write a constant quantity (`htem hnuc`)")
            }
            Self::ProgramletStepBudget => {
                formatter.write_str("the programlet execution step budget was exhausted (`tyis bjet`)")
            }
            Self::ProgramletProgramCapacity => {
                formatter.write_str("the programlet exceeded a routine or section resource limit (`hrom hkot`)")
            }
            Self::ProgramletCallDepth => {
                formatter.write_str("the programlet call depth exceeded the supported limit (`hrom kcin`)")
            }
        }
    }
}

impl std::error::Error for SemanticError {}
