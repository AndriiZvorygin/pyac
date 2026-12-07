//! Word identity: the HNUC constants, the width table, and classification.
//!
//! Ported from `program/encoding.c` `process_full_word`. This ladder decides which
//! appender runs, and therefore whether the slot's boundary bit is set.

use super::numbers::*;
/// Quote header words and the frame marker.
pub(super) const NUMBER_QUOTE: u32 = 0x881d;
/// Opens a text quote: the length, then the UTF-16 units.
pub(super) const TEXT_QUOTE: u32 = 0x0e1d;
pub(super) const NUMBER_WORD: u32 = 0x327e;
pub(super) const REFERENTIAL_WORD: u32 = 0xc8c4;
/// A vector grammar word (`ve`): `ve <count> <lanes…>` emits a uint16 vector
/// quote header, the count when the header form needs it, then the lanes — the
/// same layout `vector_quote_word` writes.
pub(super) const VECTOR_WORD: u32 = 0x2ede;
/// The name noun class (`gi`). It introduces a name: every word after it is name
/// payload, whatever its class, until `na` closes the name.
pub(super) const NAME_WORD: u32 = 0x225e;
/// The nominative case (`na`), which closes a name and marks a field boundary.
pub(super) const NOMINATIVE_WORD: u32 = CASE_WORDS[0];
/// The word quote (`wo`). It marks the word after it as data: `wo li` is the word
/// `li` as a value, not the realis mood. Both words are pushed as non-boundary.
pub(super) const WORD_QUOTE: u32 = 0x30be;
/// Number quantity markers, by HNUC: `po` paucal, `pu` plural, `tl6h` multal.
pub const NUMBER_QUANTITY_WORDS: &[u32] = &[
    0x309e, // po   — 8-bit
    0x289e, // pu   — 32-bit
    0x6b57, // tl6h — 64-bit
];
/// The integer sign opener (`tc6h`), by HNUC.
pub(super) const SIGN_WORD_HNUC: u32 = 0x6d57;
/// The floating-point class word (`fyih`), by HNUC.
pub(super) const FLOAT_CLASS_HNUC: u32 = 0x4067;
/// The classification a derived word falls into, which picks the appender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WordClass {
    /// A numeric literal terminator (`do`), which collects the digit run before it.
    Number,
    /// A variable thing (`prif`), appended like a lexical value.
    VariableThing,
    /// A grammatical case word, appended as grammar (sets a boundary).
    Case,
    /// A mood word, appended as grammar (sets a boundary).
    Mood,
    /// A dependent clause marker (`la`, `ko`): grammar words that open and close a
    /// subordinate clause. They are appended as grammar but set no boundary,
    /// because a clause is not a field.
    DependentClause,
    /// The word quote (`wo`): marks the next word as data.
    WordQuote,
    /// The name noun class (`gi`): opens a name scope until `na`.
    NameOpener,
    /// The vector opener (`ve`): emits a uint16 vector quote header + lanes.
    VectorOpener,
    /// A number quantity marker (`po`, `pu`, `tl6h`): paucal, plural, multal.
    NumberQuantity,
    /// A text quote header (0x0e1d): opens a text payload.
    TextQuoteHeader,
    /// A numeric quote header: opens a typed literal payload.
    NumericQuoteHeader,
    /// The integer word (`tc6h`): marks a signed integer literal.
    IntegerWord,
    /// The floating-point number word (`hlin`/`fyih`): marks a float literal.
    FloatingPointNumber,
    /// Any other word, appended as a lexical value.
    Lexical,
}
/// Sentence-field case words, by HNUC. The compositional grid reuses existing
/// case identities and has explicit assigned words for every cell.
pub const CASE_WORDS: &[u32] = &[
    0x24de, // nominative
    0x245e, // accusative
    0x255e, // topic
    0x28be, // vocative
    0x215e, // genitive
    0x243e, // destination
    0x207e, // dative
    0x287e, // instrumental
    0x490f, // comitative
    0x4927, // benefactive
    0x414f, // essive
    0x267e, // adpositional
    0x2d5e, // location
    0x265e, // way
    0x313e, // source
    0x4127, // ablative
    0x4957, // elative
    0x4157, // illative
    0x615f, // locative
    0x6357, // tloh: multiplicative case (Quantity source)
    // Additional assigned cells in the canonical compositional grid.
    0x415f, // delative
    0x495f, // perlative (interior `in`, surface `on`, under `under`)
    0x594f, // sublative
    0x5c8f, // subessive
    0x8257, // antessive
    0x480f, // temporal
    0x4e4f, // srah: time destination (`until`)
    0x5957, // terminative
    0x4757, // exessive
    0x5f17, // to_case
    0x453e, // associative
    0x4937, // evidential (`nwah`)
    0x6157, // quotative
    // Limit and Sequence rows of the compositional case grid.
    0x5117, // kwuh: limit source (`atleast`)
    0x5127, // pwuh: limit way (`exactly`)
    0x5067, // fyuh: limit destination (`atmost`)
    0x4baf, // jlah: sequence source (`fromindex`)
    0x6127, // pwoh: sequence way (`atindex`)
    0x5167, // fwuh: sequence destination (`toindex`)
    0x619f, // dwoh: quantity way (`by`, step/stride)
    0x598f, // bweh: quantity destination (`per`, per-unit target)
];
/// Mood words, by HNUC.
pub const MOOD_WORDS: &[u32] = &[
    0x217e, // realis
    0x295e, // deontic
    0x29be, // conditional
    0x213e, // epistemic
    0x21de, // interrogative
    0x227e, // directive
    0x5217, // declarative
    0x4e27, // paragraph
];
/// Clause marker words, by HNUC: `la` opens a dependent clause and `ko` closes
/// it. They are grammar, not payload, but they are not boundaries either — a
/// clause is a sub-sentence, not a field. The decoder recognises them by the same
/// values in `sentence::fields::parse_with_clauses`.
pub const DEPENDENT_CLAUSE_WORDS: &[u32] = &[
    0x257e, // dependent clause, la
    0x305e, // clause tail, ko
];
/// Number-word digits, `pyash_number_dictionary` in the C. A digit word's index in
/// this list is its value, so a run of them reads as digits in [`NumberFormat`].
pub(super) const NUMBER_DIGITS: &[(u32, u32)] = &[
    (0x6cd4, 0),  // zron
    (0x2818, 1),  // hyik
    (0xaa0a, 2),  // tyut
    (0x680a, 3),  // tyin
    (0x8942, 4),  // ksas
    (0x2960, 5),  // hfak
    (0x8858, 6),  // hlis
    (0x4848, 7),  // hsip
    (0x4928, 8),  // hwap
    (0x6a2a, 9),  // twun
    (0x4850, 10), // htip
    (0x6b69, 11), // slen
    (0xa98a, 12), // tfat
    (0x8b4a, 13), // tses
    (0x8b48, 14), // hses
    (0xab20, 15), // hpet
];
/// Classify a word identity into its encoding role.
///
/// Grammar words are inferred by their **structure**, not by lookup: the codec
/// packs shape bits into every HNUC, and [`word_code::classify_identity`]
/// recovers the shape from the identity alone. Only words the shape says are
/// *grammar* go on to the sub-table lookup that names their kind; root words
/// skip the tables entirely and are lexical unless a directive constant claims them.
pub(super) fn classify(honuc: u32) -> WordClass {
    match super::super::word_code::classify_identity(honuc as u16) {
        Some(super::super::word_code::WordClass::ShortGrammar)
        | Some(super::super::word_code::WordClass::LongGrammar) => classify_grammar(honuc),
        _ => classify_root(honuc),
    }
}

/// A grammar-shaped word: name its kind from the sub-tables.
fn classify_grammar(honuc: u32) -> WordClass {
    if honuc == NUMBER_WORD {
        return WordClass::Number;
    }
    if CASE_WORDS.contains(&honuc) {
        return WordClass::Case;
    }
    if MOOD_WORDS.contains(&honuc) {
        return WordClass::Mood;
    }
    if DEPENDENT_CLAUSE_WORDS.contains(&honuc) {
        return WordClass::DependentClause;
    }
    if honuc == WORD_QUOTE {
        return WordClass::WordQuote;
    }
    if honuc == NAME_WORD {
        return WordClass::NameOpener;
    }
    if honuc == VECTOR_WORD {
        return WordClass::VectorOpener;
    }
    if NUMBER_QUANTITY_WORDS.contains(&honuc) {
        return WordClass::NumberQuantity;
    }
    if honuc == SIGN_WORD_HNUC {
        return WordClass::IntegerWord;
    }
    if honuc == FLOAT_CLASS_HNUC {
        return WordClass::FloatingPointNumber;
    }
    if (honuc & 0x1f) == crate::QUOTE_DENOTE {
        return WordClass::NumericQuoteHeader;
    }
    WordClass::Lexical
}

/// A root-shaped word: lexical unless a directive constant claims it.
fn classify_root(honuc: u32) -> WordClass {
    if honuc == REFERENTIAL_WORD {
        return WordClass::VariableThing;
    }
    if honuc == TEXT_QUOTE {
        return WordClass::TextQuoteHeader;
    }
    if honuc == SIGN_WORD_HNUC {
        return WordClass::IntegerWord;
    }
    if honuc == FLOAT_CLASS_HNUC {
        return WordClass::FloatingPointNumber;
    }
    if (honuc & 0x1f) == crate::QUOTE_DENOTE {
        return WordClass::NumericQuoteHeader;
    }
    WordClass::Lexical
}

/// Whether a word at the head of a sentence would be read as grammar or as the start
/// of a typed literal, rather than as a key.
///
/// This delegates to `classify` for shape-based grammar detection, then adds the
/// directive constants and digit words that the encoder treats specially even though
/// they may be root-shaped. A key spelling one of these must be word-quoted to stay
/// data; omitting the quote silently truncates the record at the wrong word.
pub fn is_grammar(word: u16) -> bool {
    let honuc = u32::from(word);
    // Shape-based grammar: cases, moods, clause markers, number opener, quote, etc.
    if !matches!(classify(honuc), WordClass::Lexical | WordClass::VariableThing) {
        return true;
    }
    // Digit words are root-shaped but need quoting: the encoder's in_number state
    // machine consumes them after `do`, and a bare digit at the head could be misread.
    if number_digit(honuc).is_some() {
        return true;
    }
    // Number quantity markers (po, pu, tl6h) type a literal even though classify
    // may call them lexical when they are root-shaped.
    if NUMBER_QUANTITY_WORDS.contains(&honuc) {
        return true;
    }
    // The vector opener and name opener open something; the quote is the quote.
    if honuc == VECTOR_WORD || honuc == NAME_WORD || honuc == WORD_QUOTE {
        return true;
    }
    // Typed-literal sign and float openers.
    if honuc == SIGN_WORD_HNUC || honuc == FLOAT_CLASS_HNUC {
        return true;
    }
    // Any quote header: a key whose first word is `881d 0000` would otherwise be
    // read as a number literal rather than as words.
    if (honuc & 0x1f) == crate::QUOTE_DENOTE {
        return true;
    }
    false
}

/// Check whether a Pyac **grammatical case**, key `gvak`, closes a field.
pub fn is_case(word: u16) -> bool {
    CASE_WORDS.contains(&u32::from(word))
}
