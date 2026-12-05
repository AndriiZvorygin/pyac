//! The HNUC words the runtime compares against, and the limits it enforces.
//!
//! Each constant names one word of the instruction set by its spelling, so a
//! reader can match the number against the spec.

pub const CODELET_WORDS: usize = 16;

pub const MAX_VECTOR_LANES: usize = 16;

pub const RESULT_WORDS: usize = 32;

/// Number of reusable interpreter frames available to parallel CUDA section
/// workers. A single kernel launch strides over any remaining packet sections.
pub const MAX_PROGRAMLET_SECTION_WORKERS: usize = 256;

/// Immutable storage declarations have their own descriptor table limit.
pub const MAX_STORAGE_SECTIONS: usize = 64;

pub const MAX_PROGRAMLET_SECTION_NAME_WORDS: usize = 8;

pub const MAX_PROGRAMLET_ROUTINES: usize = 64;

/// Scratch capacity for interned identifiers and dispatch signature words.
pub const MAX_PROGRAMLET_SYMBOL_WORDS: usize = 960;

pub const MAX_PROGRAMLET_LOCAL_SLOTS: usize = 64;

pub const MAX_PROGRAMLET_CALL_DEPTH: usize = 8;

pub const MAX_PROGRAMLET_VECTOR_VALUE_WORDS: usize =
    MAX_PROGRAMLET_CALL_DEPTH * MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS * RESULT_WORDS;

pub(crate) const MAX_BOOLEAN_EXPRESSION_DEPTH: usize = 8;

pub(crate) const PROGRAMLET_EXECUTION_COMPLETE: u32 = u32::MAX;

pub(crate) const MAX_U16: u32 = 65_535;

pub(crate) const SYMBOL_NAME_SEPARATOR: u32 = MAX_U16 + 1;

pub const MAX_PROGRAMLET_ARGUMENTS: usize = 8;

pub(crate) const MAX_SENTENCE_FIELDS: usize = MAX_PROGRAMLET_ARGUMENTS + 2;

pub const VALUE_UNSIGNED: u32 = 1;

pub const VALUE_SIGNED: u32 = 2;

pub const VALUE_DATE: u32 = 3;

pub const VALUE_VECTOR_U16: u32 = 4;

pub const VALUE_VECTOR_U32: u32 = 5;

pub const VALUE_VECTOR_BOOL: u32 = 6;

pub const VALUE_BOOLEAN: u32 = 7;

pub(crate) const VALUE_NUMBER: u32 = 8;

pub const VALUE_FLOAT32: u32 = 9;

pub const VALUE_FIXED16: u32 = 10;

pub const VALUE_VECTOR_FLOAT32: u32 = 11;

pub const VALUE_VECTOR_FLOAT64: u32 = 12;

pub const VALUE_FLOAT64: u32 = 13;

pub(crate) const VALUE_FLOAT: u32 = 14;

pub(crate) const VALUE_VECTOR_FLOAT: u32 = 15;

/// A named region in caller-owned working storage, returned by reference.
pub const VALUE_STORAGE_REFERENCE: u32 = 16;

pub(crate) const MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS: usize = 8;

/// Store two Pyac HNUCs in one result-word error field, first word high.
pub const fn pack_error_word_pair(first: u16, second: u16) -> u32 {
    ((first as u32) << 16) | second as u32
}

/// Keep a complete cause label when a parallel reduction encounters multiple
/// failures; packed word pairs are identities, not bit flags.
pub const fn preserve_first_runtime_error(current: u32, candidate: u32) -> u32 {
    if current == 0 { candidate } else { current }
}

/// Pyac `hput kruk` (*unsupported*): a form lacks support in this runtime.
///
/// The general case. A site that can say *what* is unimplemented should use one
/// of the specific identities below, which read `<thing> hput` and mirror the
/// `<thing> hwot` malformed family.
pub const ERROR_UNSUPPORTED: u32 = pack_error_word_pair(0xaa20, 0x2ac2);

/// Pyac `pxon hput` (*unavailable, unsupported*): a required input was not supplied.
pub const ERROR_UNSUPPORTED_UNAVAILABLE: u32 = pack_error_word_pair(0x6ce4, 0xaa20);

/// Pyac `dlek hput` (*vector, unsupported*): a lane width or vector form is unimplemented.
pub const ERROR_UNSUPPORTED_VECTOR: u32 = pack_error_word_pair(0x2b73, 0xaa20);

/// Pyac `myoc hput` (*program, unsupported*): a programlet form is unimplemented.
pub const ERROR_UNSUPPORTED_PROGRAM: u32 = pack_error_word_pair(0xec01, 0xaa20);

/// Pyac `hnap hput` (*answer, unsupported*): the result form is unimplemented.
pub const ERROR_UNSUPPORTED_RESULT: u32 = pack_error_word_pair(0x4930, 0xaa20);

/// Pyac `gvak hput` (*case, unsupported*): a case or role is unimplemented.
pub const ERROR_UNSUPPORTED_CASE: u32 = pack_error_word_pair(0x2992, 0xaa20);

/// Pyac `kyut hput` (*address, unsupported*): a name or storage binding is unimplemented.
pub const ERROR_UNSUPPORTED_ADDRESS: u32 = pack_error_word_pair(0xaa02, 0xaa20);

/// Pyac `hnuc hput` (*number, unsupported*): a numeric width or form is unimplemented.
pub const ERROR_UNSUPPORTED_NUMBER: u32 = pack_error_word_pair(0xea30, 0xaa20);

/// Pyac `hwus hput` (*text, unsupported*): a text form is unimplemented.
pub const ERROR_UNSUPPORTED_TEXT: u32 = pack_error_word_pair(0x8a28, 0xaa20);

/// Pyac `kcot hput` (*assembly, unsupported*): a codelet form is unimplemented.
pub const ERROR_UNSUPPORTED_CODELET: u32 = pack_error_word_pair(0xaca2, 0xaa20);

/// Pyac `pfun hput` (*section, unsupported*): a storage section form is unimplemented.
pub const ERROR_UNSUPPORTED_SECTION: u32 = pack_error_word_pair(0x6a84, 0xaa20);

/// Pyac `dvis zron` (*division, zero*): division has a zero divisor.
pub const ERROR_DIVISION_BY_ZERO: u32 = pack_error_word_pair(0x8893, 0x6cd4);

/// Pyac `hwot hfam` (*distorted form*): the runtime value shape is malformed.
///
/// This is the general case. A failure that can name what was distorted should
/// use one of the specific identities below, so a caller learns which part of
/// the machine rejected its program instead of only that something did.
pub const ERROR_MALFORMED: u32 = pack_error_word_pair(0xac28, 0x0960);

/// Pyac `hyis tsos` (*mismatch*): two operands or types do not correspond.
///
/// **mismatch**, Pyac key `hyis tsos`, HNUCs `0x8818 0x8c4a`; Open English
/// WordNet 2025 `n:05704164-n`, "a bad or unsuitable match". Distinct from both
/// families: nothing is distorted and nothing is unimplemented, the two things
/// simply do not go together. A lane width disagreement and an operand of the
/// wrong kind are mismatches, and they read differently to a caller than a form
/// this runtime cannot execute.
pub const ERROR_MISMATCH: u32 = pack_error_word_pair(0x8818, 0x8c4a);

/// Pyac `pxon hwot` (*unavailable, distorted*): a required field was absent.
///
/// **unavailable**, Pyac key `pxon`, HNUC `0x6ce4`; Open English WordNet 2025
/// `s:01806450-s`, "not available or accessible or at hand". Distinct from a
/// field that is present and wrong: `hwot` says the thing arrived damaged,
/// `pxon` says it never arrived. A site that looked up a required descriptor,
/// operand, or option and found nothing reports this, not a shape failure.
pub const ERROR_MALFORMED_UNAVAILABLE: u32 = pack_error_word_pair(0x6ce4, 0xac28);

/// Pyac `dlek hwot` (*vector, distorted*): a vector operand has a bad shape.
pub const ERROR_MALFORMED_VECTOR: u32 = pack_error_word_pair(0x2b73, 0xac28);

/// Pyac `myoc hwot` (*program, distorted*): a programlet body is malformed.
pub const ERROR_MALFORMED_PROGRAM: u32 = pack_error_word_pair(0xec01, 0xac28);

/// Pyac `hnap hwot` (*answer, distorted*): a result value is malformed.
pub const ERROR_MALFORMED_RESULT: u32 = pack_error_word_pair(0x4930, 0xac28);

/// Pyac `gvak hwot` (*case, distorted*): a sentence case field is malformed.
pub const ERROR_MALFORMED_CASE: u32 = pack_error_word_pair(0x2992, 0xac28);

/// Pyac `kyut hwot` (*address, distorted*): a name or storage binding is malformed.
pub const ERROR_MALFORMED_ADDRESS: u32 = pack_error_word_pair(0xaa02, 0xac28);

/// Pyac `hnuc hwot` (*number, distorted*): a numeric value is malformed.
pub const ERROR_MALFORMED_NUMBER: u32 = pack_error_word_pair(0xea30, 0xac28);

/// Pyac `hwus hwot` (*text, distorted*): a text quote is malformed.
pub const ERROR_MALFORMED_TEXT: u32 = pack_error_word_pair(0x8a28, 0xac28);

/// Pyac `kcot hwot` (*assembly, distorted*): a codelet stream is malformed.
pub const ERROR_MALFORMED_CODELET: u32 = pack_error_word_pair(0xaca2, 0xac28);

/// Pyac `pfun hwot` (*section, distorted*): a storage section is malformed.
pub const ERROR_MALFORMED_SECTION: u32 = pack_error_word_pair(0x6a84, 0xac28);

/// Pyac `dlek gjat` (*vector magnitude*): vector lane extents are incompatible.
pub const ERROR_VECTOR_WIDTH: u32 = pack_error_word_pair(0x2b73, 0xa9b2);

/// Pyac `gyot crac` (*conditional branch*): a branch form cannot be executed.
pub const ERROR_BRANCH: u32 = pack_error_word_pair(0xac12, 0xe9cd);

/// Pyac `tram hkot` (*frame capacity*): the invocation frame is full.
pub const ERROR_FRAME_CAPACITY: u32 = pack_error_word_pair(0x09ca, 0xac10);

/// Pyac `htem hnuc` (*constant quantity*): a constant was written.
pub const ERROR_CONSTANT_WRITE: u32 = pack_error_word_pair(0x0b50, 0xea30);

/// Pyac `tyis bjet` (*progress budget*): the execution step budget was spent.
pub const ERROR_STEP_BUDGET: u32 = pack_error_word_pair(0x880a, 0xabb1);

/// Pyac `hrom hkot` (*program capacity*): a routine or section limit was reached.
pub const ERROR_PROGRAM_CAPACITY: u32 = pack_error_word_pair(0x0c70, 0xac10);

/// Pyac `hrom kcin` (*program depth*): nested calls exceeded the supported depth.
pub const ERROR_CALL_DEPTH: u32 = pack_error_word_pair(0x0c70, 0x68a2);

/// Pyac `hlin bwit` (*floating-point boundary*): a float left its finite domain.
pub const ERROR_FLOAT_DOMAIN: u32 = pack_error_word_pair(0x6858, 0xa831);

/// Pyac `hgot hnuc` (*fixed-point number*): a fixed-point result left its domain.
pub const ERROR_FIXED16_DOMAIN: u32 = pack_error_word_pair(0xac90, 0xea30);

/// Pyac `nyis hkup` (*duplicate copy*): an operation signature was repeated.
pub const ERROR_DUPLICATE_SIGNATURE: u32 = pack_error_word_pair(0x8806, 0x4a10);

/// Pyac `klok hwit` (“excess return”), HNUCs `0x2c62 0xa828`.
pub const ERROR_EXCESS_RETURN: u32 = pack_error_word_pair(0x2c62, 0xa828);

/// Pyac `pret hwit` (“inadequate return”), HNUCs `0xabc4 0xa828`.
pub const ERROR_INADEQUATE_RETURN: u32 = pack_error_word_pair(0xabc4, 0xa828);

pub(crate) const NUMBER_QUOTE: u32 = 0x881d;

pub(crate) const DATE_QUOTE: u32 = 0x981d;

pub(crate) const ACCUSATIVE: u32 = 0x245e;

pub(crate) const NOMINATIVE: u32 = 0x24de;

pub(crate) const SOURCE: u32 = 0x313e;

pub(crate) const DESTINATION: u32 = 0x243e;

/// Locative case: Pyac `lwoh`, “the place where an action occurs” (HNUC `0x615f`).
pub(crate) const LOCATIVE: u32 = 0x615f;

/// Perlative case: Pyac `lwah`, the path across or through which motion proceeds
/// (HNUC `0x495f`). In the interior context it expresses `in`.
pub(crate) const PERLATIVE: u32 = 0x495f;

/// Multiplicative case (`tloh`, `0x6357`), used by the Quantity source cell.
pub(crate) const MULTIPLICATIVE: u32 = 0x6357;

pub(crate) const COMITATIVE: u32 = 0x490f;

pub(crate) const INSTRUMENTAL: u32 = 0x287e;

pub(crate) const DATIVE: u32 = 0x207e;

pub(crate) const DEONTIC: u32 = 0x295e;

pub(crate) const REALIS: u32 = 0x217e;

pub(crate) const CONDITIONAL: u32 = 0x29be;

pub(crate) const NUMBER_VERB: u32 = 0xea30;

pub(crate) const BOOLEAN_VERB: u32 = 0x7271;

pub(crate) const EQUALLY: u32 = 0x4809;

pub(crate) const TINY: u32 = 0x6c0d;

pub(crate) const GIANT: u32 = 0x69b3;

pub(crate) const NEGATORY_QUANTIFIER: u32 = 0x30de;

pub(crate) const AND_GRAMMAR: u32 = 0x24be;

pub(crate) const OR_GRAMMAR: u32 = 0x263e;

pub(crate) const TRUTH: u32 = 0x6909;

pub(crate) const LIE: u32 = 0x680d;

pub(crate) const DEPENDENT_CLAUSE: u32 = 0x257e;

pub(crate) const CLAUSE_TAIL: u32 = 0x305e;

pub(crate) const PLUS: u32 = 0x8a64;

pub(crate) const SUBTRACT: u32 = 0xabd2;

pub(crate) const MULTIPLY: u32 = 0xec90;

pub(crate) const DIVIDE: u32 = 0x8893;

pub(crate) const XOR: u32 = 0xa810;

pub(crate) const EXPONENTIAL: u32 = 0x8c29;

pub(crate) const REMAINS: u32 = 0xe82a;

pub(crate) const INVERT: u32 = 0xaad2;

pub(crate) const QUOTE_DENOTE: u32 = 0x001d;

/// Text quote header (`zi.kyit` / `tyeh`), followed by a UTF-16 unit count.
pub(crate) const TEXT_QUOTE: u32 = 0x0e1d;

/// Pyac `tyac` (*read*), used to read one indexed Unicode scalar from text.
pub(crate) const TEXT_READ: u32 = 0xe90a;

/// Pyac `dvis lyan` (*length*), the text-length operation.
pub(crate) const TEXT_LENGTH_FIRST: u32 = 0x8893;
pub(crate) const TEXT_LENGTH_SECOND: u32 = 0x690b;

pub(crate) const NAME_TYPE: u32 = 0x225e;

pub(crate) const NUMBER_TYPE: u32 = 0x327e;

/// Pyac `tyeh`, the text type word used in operation signatures.
pub(crate) const TEXT_TYPE: u32 = 0x5857;

pub(crate) const BOOLEAN_TYPE: u32 = 0x538f;

/// `ve`, the grammatical vector marker used in typed vector forms.
pub(crate) const VECTOR_GRAMMAR: u32 = 0x2ede;

pub(crate) const PAUCAL_WIDTH: u32 = 0x309e;

pub(crate) const MULTAL_WIDTH: u32 = 0x6b57;

pub(crate) const PLURAL_WIDTH: u32 = 0x289e;

/// `fyih`, the floating-point class word. Distinct from `flut` (a lexical root).
pub(crate) const FLOAT_CLASS: u32 = 0x4067;

/// `kcot` gather and `kyut` computer: the storage-section verb pair.
pub(crate) const STORAGE_GATHER: u32 = 0xaca2;

pub(crate) const STORAGE_COMPUTER: u32 = 0xaa02;

pub(crate) const VARIABLE: u32 = 0xc8c4;

pub(crate) const PERMANENTLY: u32 = 0x0b50;

pub(crate) const CEREMONY: u32 = 0xe8c9;

pub(crate) const SECTION_MODULE: u32 = 0xec01;

pub(crate) const SECTION_PART: u32 = 0x6a84;

pub(crate) const MOOD_DEFINITION: u32 = 0x5217;

pub(crate) const MOOD_PARAGRAPH: u32 = 0x4e27;

/// Return marker `fe`, HNUC `0x2d9e` (`finally_GRAMMAR`).
pub(crate) const MOOD_RETURN: u32 = 0x2d9e;

pub(crate) const ESSIVE: u32 = 0x414f;

/// Sequence-source case (`jlah`, `0x4baf`), also the programlet `fromindex` role.
pub(crate) const FROM_INDEX: u32 = 0x4baf;

/// Sequence-destination case (`fwuh`, `0x5167`), also the programlet `toindex` role.
pub(crate) const TO_INDEX: u32 = 0x5167;

/// Sequence-way case, Pyac `pwoh` (`atindex`, HNUC `0x6127`).
pub(crate) const SEQUENCE_WAY: u32 = 0x6127;

pub(crate) const GENITIVE_CASE: u32 = 0x215e;

pub(crate) const THIS_WORD: u32 = 0x4a57;

pub const DEFAULT_PROGRAMLET_STEP_BUDGET: u32 = 65_536;

/// Whether `width_word` names a width that can hold `value`.
///
/// The width words are the quantity class: `po` one byte, `do` two, `pu` four,
/// `tl6h` eight. A value that does not fit is malformed, not clamped — silent
/// truncation would make the width word decorative.
pub(crate) fn width_fits(width_word: u32, value: u32) -> bool {
    match width_word {
        PAUCAL_WIDTH => value <= u8::MAX as u32,
        NUMBER_TYPE => value <= u16::MAX as u32,
        PLURAL_WIDTH | MULTAL_WIDTH => true,
        _ => false,
    }
}

/// Whether `word` is a leading type tag on a value.
///
/// These are the quantity width words plus the boolean class word: each one says
/// "what follows is a value of this kind", never "this is a name".
pub(crate) fn is_width_word(word: u32) -> bool {
    matches!(
        word,
        PAUCAL_WIDTH | NUMBER_TYPE | PLURAL_WIDTH | MULTAL_WIDTH | BOOLEAN_TYPE
    )
}
