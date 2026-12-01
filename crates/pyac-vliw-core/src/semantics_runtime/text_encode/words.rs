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
pub(super) const NOMINATIVE_WORD: u32 = 0x24de;
/// The word quote (`wo`). It marks the word after it as data: `wo li` is the word
/// `li` as a value, not the realis mood. Both words are pushed as non-boundary.
pub(super) const WORD_QUOTE: u32 = 0x30be;
/// Bit-width words that type a numeric literal: `po` 8, `do` 16, `pu` 32, `tl6h`
/// 64. `do` is the same word the literal already opened with, so it is not listed
/// twice; a width word opens the literal exactly as `do` does.
///
/// The width is carried by the type word itself on the codelet today, so the
/// number quote's value is unchanged. Wider and narrower widths select which
/// codelet profile the literal belongs to; that profile is not yet emitted here.
pub(super) const WIDTH_WORDS: &[u32] = &[
    0x309e, // po   — 8-bit
    0x289e, // pu   — 32-bit
    0x6b57, // tl6h — 64-bit
];
/// The classification a derived word falls into, which picks the appender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WordClass {
    /// A numeric literal terminator (`do`), which collects the digit run before it.
    Number,
    /// A number-word digit, buffered until a terminator arrives.
    Digit,
    /// A hash name, appended like a lexical value.
    Referential,
    /// A grammatical case word, appended as grammar (sets a boundary).
    Case,
    /// A mood, appended as grammar (sets a boundary).
    Perspective,
    /// A clause marker (`la`, `ko`): grammar words that open and close a
    /// subordinate clause. They are appended as grammar but set no boundary,
    /// because a clause is not a field.
    Clause,
    /// Any other word, appended as a lexical value.
    Lexical,
}
/// Sentence-field case words, by HNUC. The compositional grid reuses existing
/// case identities and has explicit assigned words for every cell.
pub(crate) const CASE_WORDS: &[u32] = &[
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
/// Mood words, by HNUC, from `perspective_word_sequence`.
pub(super) const PERSPECTIVE_WORDS: &[u32] = &[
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
pub(super) const CLAUSE_WORDS: &[u32] = &[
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
pub(super) fn classify(honuc: u32) -> WordClass {
    if honuc == NUMBER_WORD {
        WordClass::Number
    } else if honuc == REFERENTIAL_WORD {
        WordClass::Referential
    } else if number_digit(honuc).is_some() {
        // A digit is only a digit after `do` introduces a number; on its own it is
        // an ordinary word (e.g. `hyik` alone is the word "one").
        WordClass::Digit
    } else if CASE_WORDS.contains(&honuc) {
        WordClass::Case
    } else if PERSPECTIVE_WORDS.contains(&honuc) {
        WordClass::Perspective
    } else if CLAUSE_WORDS.contains(&honuc) {
        WordClass::Clause
    } else {
        WordClass::Lexical
    }
}

/// Whether a word at the head of a sentence would be read as grammar or as the start
/// of a typed literal, rather than as a key.
///
/// A key spelling one of these must be word-quoted to stay data. A lexical word —
/// `pyac`, `myim`, `lyin` — needs nothing.
///
/// This delegates to `classify` and the literal headers rather than listing words,
/// because a hand-picked list missed the dative case, the epistemic mood and the
/// vector opener, and each omission silently truncated a record at the wrong word.
pub fn is_grammar(word: u16) -> bool {
    let honuc = u32::from(word);
    // Everything `classify` calls anything other than lexical is read as grammar at
    // the head of a sentence: cases, moods, clause markers, the number opener, and a
    // bare digit (which a `do` would collect into a literal).
    !matches!(classify(honuc), WordClass::Lexical | WordClass::Referential)
        // The width words (`po`, `pu`, `tl6h`) type a literal, so `classify` calls
        // them lexical but the encoder reads them as openers.
        || WIDTH_WORDS.contains(&honuc)
        // The vector opener and the name opener open something; the quote is the quote.
        || matches!(honuc, VECTOR_WORD | NAME_WORD | WORD_QUOTE)
        // The typed-literal sign and float openers.
        || matches!(word, 0x6d57 | 0x4067)
        // Any quote header: a key whose first word is `881d 0000` would otherwise be
        // read as a number literal rather than as words. The quote denote is the low
        // five bits, the same test `numeric::quote_header` makes.
        || (honuc & 0x1f) == crate::QUOTE_DENOTE
}

/// Check whether a Pyac **grammatical case**, key `gvak`, closes a field.
pub fn is_case(word: u16) -> bool {
    CASE_WORDS.contains(&u32::from(word))
}
