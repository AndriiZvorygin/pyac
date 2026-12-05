//! The error identities the runtime returns in a result's error field.
//!
//! The field is 32 bits, so a cause is two Pyac words: the first says which part
//! of the machine rejected the work, the second says what it found wrong with
//! it. `dlek hwot` is a vector whose shape is wrong; `pxon hwot` is a required
//! field that never arrived.
//!
//! The spelling *is* the value. `pack_error_word_pair` shifts the first HNUC
//! into the high half, so the number in a trace is the compound, not an ordinal
//! that needs a table. That matters where a table cannot exist: the CUDA kernel
//! is `no_std` and reports these words directly.
//!
//! `ErrorIdentity` exists so the set is checked as a set. A duplicate
//! discriminant is a compile error, which a list of `const` items cannot give
//! you: before this, twenty of the identities were ungated, and a collision
//! between any of them would have gone unnoticed until two failures in a trace
//! looked identical.

use super::vocabulary::pack_error_word_pair;

/// One cause the runtime can report, named by the two Pyac words that spell it.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorIdentity {
/// Pyac `hput kruk` (*unsupported*): a form lacks support in this runtime.
///
/// The general case. A site that can say *what* is unimplemented should use one
/// of the specific identities below, which read `<thing> hput` and mirror the
/// `<thing> hwot` malformed family.
    Unsupported = pack_error_word_pair(0xaa20, 0x2ac2),
/// Pyac `pxon hput` (*unavailable, unsupported*): a required input was not supplied.
    UnsupportedUnavailable = pack_error_word_pair(0x6ce4, 0xaa20),
/// Pyac `dlek hput` (*vector, unsupported*): a lane width or vector form is unimplemented.
    UnsupportedVector = pack_error_word_pair(0x2b73, 0xaa20),
/// Pyac `myoc hput` (*program, unsupported*): a programlet form is unimplemented.
    UnsupportedProgram = pack_error_word_pair(0xec01, 0xaa20),
/// Pyac `hnap hput` (*answer, unsupported*): the result form is unimplemented.
    UnsupportedResult = pack_error_word_pair(0x4930, 0xaa20),
/// Pyac `gvak hput` (*case, unsupported*): a case or role is unimplemented.
    UnsupportedCase = pack_error_word_pair(0x2992, 0xaa20),
/// Pyac `kyut hput` (*address, unsupported*): a name or storage binding is unimplemented.
    UnsupportedAddress = pack_error_word_pair(0xaa02, 0xaa20),
/// Pyac `hnuc hput` (*number, unsupported*): a numeric width or form is unimplemented.
    UnsupportedNumber = pack_error_word_pair(0xea30, 0xaa20),
/// Pyac `hwus hput` (*text, unsupported*): a text form is unimplemented.
    UnsupportedText = pack_error_word_pair(0x8a28, 0xaa20),
/// Pyac `kcot hput` (*assembly, unsupported*): a codelet form is unimplemented.
    UnsupportedCodelet = pack_error_word_pair(0xaca2, 0xaa20),
/// Pyac `pfun hput` (*section, unsupported*): a storage section form is unimplemented.
    UnsupportedSection = pack_error_word_pair(0x6a84, 0xaa20),
/// Pyac `dvis zron` (*division, zero*): division has a zero divisor.
    DivisionByZero = pack_error_word_pair(0x8893, 0x6cd4),
/// Pyac `hwot hfam` (*distorted form*): the runtime value shape is malformed.
///
/// This is the general case. A failure that can name what was distorted should
/// use one of the specific identities below, so a caller learns which part of
/// the machine rejected its program instead of only that something did.
    Malformed = pack_error_word_pair(0xac28, 0x0960),
/// Pyac `hyis tsos` (*mismatch*): two operands or types do not correspond.
///
/// **mismatch**, Pyac key `hyis tsos`, HNUCs `0x8818 0x8c4a`; Open English
/// WordNet 2025 `n:05704164-n`, "a bad or unsuitable match". Distinct from both
/// families: nothing is distorted and nothing is unimplemented, the two things
/// simply do not go together. A lane width disagreement and an operand of the
/// wrong kind are mismatches, and they read differently to a caller than a form
/// this runtime cannot execute.
    Mismatch = pack_error_word_pair(0x8818, 0x8c4a),
/// Pyac `pxon hwot` (*unavailable, distorted*): a required field was absent.
///
/// **unavailable**, Pyac key `pxon`, HNUC `0x6ce4`; Open English WordNet 2025
/// `s:01806450-s`, "not available or accessible or at hand". Distinct from a
/// field that is present and wrong: `hwot` says the thing arrived damaged,
/// `pxon` says it never arrived. A site that looked up a required descriptor,
/// operand, or option and found nothing reports this, not a shape failure.
    MalformedUnavailable = pack_error_word_pair(0x6ce4, 0xac28),
/// Pyac `dlek hwot` (*vector, distorted*): a vector operand has a bad shape.
    MalformedVector = pack_error_word_pair(0x2b73, 0xac28),
/// Pyac `myoc hwot` (*program, distorted*): a programlet body is malformed.
    MalformedProgram = pack_error_word_pair(0xec01, 0xac28),
/// Pyac `hnap hwot` (*answer, distorted*): a result value is malformed.
    MalformedResult = pack_error_word_pair(0x4930, 0xac28),
/// Pyac `gvak hwot` (*case, distorted*): a sentence case field is malformed.
    MalformedCase = pack_error_word_pair(0x2992, 0xac28),
/// Pyac `kyut hwot` (*address, distorted*): a name or storage binding is malformed.
    MalformedAddress = pack_error_word_pair(0xaa02, 0xac28),
/// Pyac `hnuc hwot` (*number, distorted*): a numeric value is malformed.
    MalformedNumber = pack_error_word_pair(0xea30, 0xac28),
/// Pyac `hwus hwot` (*text, distorted*): a text quote is malformed.
    MalformedText = pack_error_word_pair(0x8a28, 0xac28),
/// Pyac `kcot hwot` (*assembly, distorted*): a codelet stream is malformed.
    MalformedCodelet = pack_error_word_pair(0xaca2, 0xac28),
/// Pyac `pfun hwot` (*section, distorted*): a storage section is malformed.
    MalformedSection = pack_error_word_pair(0x6a84, 0xac28),
/// Pyac `dlek gjat` (*vector magnitude*): vector lane extents are incompatible.
    VectorWidth = pack_error_word_pair(0x2b73, 0xa9b2),
/// Pyac `gyot crac` (*conditional branch*): a branch form cannot be executed.
    Branch = pack_error_word_pair(0xac12, 0xe9cd),
/// Pyac `tram hkot` (*frame capacity*): the invocation frame is full.
    FrameCapacity = pack_error_word_pair(0x09ca, 0xac10),
/// Pyac `htem hnuc` (*constant quantity*): a constant was written.
    ConstantWrite = pack_error_word_pair(0x0b50, 0xea30),
/// Pyac `tyis bjet` (*progress budget*): the execution step budget was spent.
    StepBudget = pack_error_word_pair(0x880a, 0xabb1),
/// Pyac `hrom hkot` (*program capacity*): a routine or section limit was reached.
    ProgramCapacity = pack_error_word_pair(0x0c70, 0xac10),
/// Pyac `hrom kcin` (*program depth*): nested calls exceeded the supported depth.
    CallDepth = pack_error_word_pair(0x0c70, 0x68a2),
/// Pyac `hlin bwit` (*floating-point boundary*): a float left its finite domain.
    FloatDomain = pack_error_word_pair(0x6858, 0xa831),
/// Pyac `hgot hnuc` (*fixed-point number*): a fixed-point result left its domain.
    Fixed16Domain = pack_error_word_pair(0xac90, 0xea30),
/// Pyac `nyis hkup` (*duplicate copy*): an operation signature was repeated.
    DuplicateSignature = pack_error_word_pair(0x8806, 0x4a10),
/// Pyac `klok hwit` (“excess return”), HNUCs `0x2c62 0xa828`.
    ExcessReturn = pack_error_word_pair(0x2c62, 0xa828),
/// Pyac `pret hwit` (“inadequate return”), HNUCs `0xabc4 0xa828`.
    InadequateReturn = pack_error_word_pair(0xabc4, 0xa828),
}

impl ErrorIdentity {
    /// The identity a reported value names, or `None` when the value is not one
    /// this build knows. A caller must not invent a name for an unknown value.
    pub const fn from_identity(value: u32) -> Option<Self> {
        match value {
            x if x == Self::Unsupported as u32 => Some(Self::Unsupported),
            x if x == Self::UnsupportedUnavailable as u32 => Some(Self::UnsupportedUnavailable),
            x if x == Self::UnsupportedVector as u32 => Some(Self::UnsupportedVector),
            x if x == Self::UnsupportedProgram as u32 => Some(Self::UnsupportedProgram),
            x if x == Self::UnsupportedResult as u32 => Some(Self::UnsupportedResult),
            x if x == Self::UnsupportedCase as u32 => Some(Self::UnsupportedCase),
            x if x == Self::UnsupportedAddress as u32 => Some(Self::UnsupportedAddress),
            x if x == Self::UnsupportedNumber as u32 => Some(Self::UnsupportedNumber),
            x if x == Self::UnsupportedText as u32 => Some(Self::UnsupportedText),
            x if x == Self::UnsupportedCodelet as u32 => Some(Self::UnsupportedCodelet),
            x if x == Self::UnsupportedSection as u32 => Some(Self::UnsupportedSection),
            x if x == Self::DivisionByZero as u32 => Some(Self::DivisionByZero),
            x if x == Self::Malformed as u32 => Some(Self::Malformed),
            x if x == Self::Mismatch as u32 => Some(Self::Mismatch),
            x if x == Self::MalformedUnavailable as u32 => Some(Self::MalformedUnavailable),
            x if x == Self::MalformedVector as u32 => Some(Self::MalformedVector),
            x if x == Self::MalformedProgram as u32 => Some(Self::MalformedProgram),
            x if x == Self::MalformedResult as u32 => Some(Self::MalformedResult),
            x if x == Self::MalformedCase as u32 => Some(Self::MalformedCase),
            x if x == Self::MalformedAddress as u32 => Some(Self::MalformedAddress),
            x if x == Self::MalformedNumber as u32 => Some(Self::MalformedNumber),
            x if x == Self::MalformedText as u32 => Some(Self::MalformedText),
            x if x == Self::MalformedCodelet as u32 => Some(Self::MalformedCodelet),
            x if x == Self::MalformedSection as u32 => Some(Self::MalformedSection),
            x if x == Self::VectorWidth as u32 => Some(Self::VectorWidth),
            x if x == Self::Branch as u32 => Some(Self::Branch),
            x if x == Self::FrameCapacity as u32 => Some(Self::FrameCapacity),
            x if x == Self::ConstantWrite as u32 => Some(Self::ConstantWrite),
            x if x == Self::StepBudget as u32 => Some(Self::StepBudget),
            x if x == Self::ProgramCapacity as u32 => Some(Self::ProgramCapacity),
            x if x == Self::CallDepth as u32 => Some(Self::CallDepth),
            x if x == Self::FloatDomain as u32 => Some(Self::FloatDomain),
            x if x == Self::Fixed16Domain as u32 => Some(Self::Fixed16Domain),
            x if x == Self::DuplicateSignature as u32 => Some(Self::DuplicateSignature),
            x if x == Self::ExcessReturn as u32 => Some(Self::ExcessReturn),
            x if x == Self::InadequateReturn as u32 => Some(Self::InadequateReturn),
            _ => None,
        }
    }

    /// The Pyac compound this identity is spelled with, for a trace or message.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unsupported => "hput kruk",
            Self::UnsupportedUnavailable => "pxon hput",
            Self::UnsupportedVector => "dlek hput",
            Self::UnsupportedProgram => "myoc hput",
            Self::UnsupportedResult => "hnap hput",
            Self::UnsupportedCase => "gvak hput",
            Self::UnsupportedAddress => "kyut hput",
            Self::UnsupportedNumber => "hnuc hput",
            Self::UnsupportedText => "hwus hput",
            Self::UnsupportedCodelet => "kcot hput",
            Self::UnsupportedSection => "pfun hput",
            Self::DivisionByZero => "dvis zron",
            Self::Malformed => "hwot hfam",
            Self::Mismatch => "hyis tsos",
            Self::MalformedUnavailable => "pxon hwot",
            Self::MalformedVector => "dlek hwot",
            Self::MalformedProgram => "myoc hwot",
            Self::MalformedResult => "hnap hwot",
            Self::MalformedCase => "gvak hwot",
            Self::MalformedAddress => "kyut hwot",
            Self::MalformedNumber => "hnuc hwot",
            Self::MalformedText => "hwus hwot",
            Self::MalformedCodelet => "kcot hwot",
            Self::MalformedSection => "pfun hwot",
            Self::VectorWidth => "dlek gjat",
            Self::Branch => "gyot crac",
            Self::FrameCapacity => "tram hkot",
            Self::ConstantWrite => "htem hnuc",
            Self::StepBudget => "tyis bjet",
            Self::ProgramCapacity => "hrom hkot",
            Self::CallDepth => "hrom kcin",
            Self::FloatDomain => "hlin bwit",
            Self::Fixed16Domain => "hgot hnuc",
            Self::DuplicateSignature => "nyis hkup",
            Self::ExcessReturn => "klok hwit",
            Self::InadequateReturn => "pret hwit",
        }
    }
}

// The named constants the interpreter and the kernels compare against. Each is
// its variant's discriminant, so renaming a variant cannot change a wire value.
pub const ERROR_UNSUPPORTED: u32 = ErrorIdentity::Unsupported as u32;
pub const ERROR_UNSUPPORTED_UNAVAILABLE: u32 = ErrorIdentity::UnsupportedUnavailable as u32;
pub const ERROR_UNSUPPORTED_VECTOR: u32 = ErrorIdentity::UnsupportedVector as u32;
pub const ERROR_UNSUPPORTED_PROGRAM: u32 = ErrorIdentity::UnsupportedProgram as u32;
pub const ERROR_UNSUPPORTED_RESULT: u32 = ErrorIdentity::UnsupportedResult as u32;
pub const ERROR_UNSUPPORTED_CASE: u32 = ErrorIdentity::UnsupportedCase as u32;
pub const ERROR_UNSUPPORTED_ADDRESS: u32 = ErrorIdentity::UnsupportedAddress as u32;
pub const ERROR_UNSUPPORTED_NUMBER: u32 = ErrorIdentity::UnsupportedNumber as u32;
pub const ERROR_UNSUPPORTED_TEXT: u32 = ErrorIdentity::UnsupportedText as u32;
pub const ERROR_UNSUPPORTED_CODELET: u32 = ErrorIdentity::UnsupportedCodelet as u32;
pub const ERROR_UNSUPPORTED_SECTION: u32 = ErrorIdentity::UnsupportedSection as u32;
pub const ERROR_DIVISION_BY_ZERO: u32 = ErrorIdentity::DivisionByZero as u32;
pub const ERROR_MALFORMED: u32 = ErrorIdentity::Malformed as u32;
pub const ERROR_MISMATCH: u32 = ErrorIdentity::Mismatch as u32;
pub const ERROR_MALFORMED_UNAVAILABLE: u32 = ErrorIdentity::MalformedUnavailable as u32;
pub const ERROR_MALFORMED_VECTOR: u32 = ErrorIdentity::MalformedVector as u32;
pub const ERROR_MALFORMED_PROGRAM: u32 = ErrorIdentity::MalformedProgram as u32;
pub const ERROR_MALFORMED_RESULT: u32 = ErrorIdentity::MalformedResult as u32;
pub const ERROR_MALFORMED_CASE: u32 = ErrorIdentity::MalformedCase as u32;
pub const ERROR_MALFORMED_ADDRESS: u32 = ErrorIdentity::MalformedAddress as u32;
pub const ERROR_MALFORMED_NUMBER: u32 = ErrorIdentity::MalformedNumber as u32;
pub const ERROR_MALFORMED_TEXT: u32 = ErrorIdentity::MalformedText as u32;
pub const ERROR_MALFORMED_CODELET: u32 = ErrorIdentity::MalformedCodelet as u32;
pub const ERROR_MALFORMED_SECTION: u32 = ErrorIdentity::MalformedSection as u32;
pub const ERROR_VECTOR_WIDTH: u32 = ErrorIdentity::VectorWidth as u32;
pub const ERROR_BRANCH: u32 = ErrorIdentity::Branch as u32;
pub const ERROR_FRAME_CAPACITY: u32 = ErrorIdentity::FrameCapacity as u32;
pub const ERROR_CONSTANT_WRITE: u32 = ErrorIdentity::ConstantWrite as u32;
pub const ERROR_STEP_BUDGET: u32 = ErrorIdentity::StepBudget as u32;
pub const ERROR_PROGRAM_CAPACITY: u32 = ErrorIdentity::ProgramCapacity as u32;
pub const ERROR_CALL_DEPTH: u32 = ErrorIdentity::CallDepth as u32;
pub const ERROR_FLOAT_DOMAIN: u32 = ErrorIdentity::FloatDomain as u32;
pub const ERROR_FIXED16_DOMAIN: u32 = ErrorIdentity::Fixed16Domain as u32;
pub const ERROR_DUPLICATE_SIGNATURE: u32 = ErrorIdentity::DuplicateSignature as u32;
pub const ERROR_EXCESS_RETURN: u32 = ErrorIdentity::ExcessReturn as u32;
pub const ERROR_INADEQUATE_RETURN: u32 = ErrorIdentity::InadequateReturn as u32;
