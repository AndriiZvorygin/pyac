//! Vocabulary words the dictionary reader and writer share.
//!
//! Each constant is named after the English term for the word it holds, and the
//! Pya spelling sits in the doc comment. The spelling is the vocabulary's own
//! identity, but the identifier is code meant to be read in English: a field
//! called `NOMINATIVE` is no more informative than the `SU` it replaced.
//!
//! The old names were the English *role* for a Pya *case word*, which is where
//! the confusion came from: `SU` held `0x24de`, which is `na`, the nominative
//! case — not the word `su` (`0x293e`, "except_").
//!
//! The same nine constants were previously defined three times, in `wire.rs`,
//! `reader_codec.rs`, and `reader_index.rs`. Three copies of a value that must
//! agree is how this module's neighbours drifted before, so this is the single
//! source and the others import it.
//!
//! Quote headers are not vocabulary words. They are the marker words that open a
//! typed unembellished_statement, and they are kept separate at the bottom so nobody reads them
//! as words to look up.

//! Named after `jlin` ("spelling", unique translation).
//! Pyac key: `jlin`. Dictionary lookup: *the way in which a word is spelled*.

/// The word noun class (`wo`) labels the canonical **word form**, Pyac key
/// `tlat hfam` (Open English WordNet 2025 `n:06301417-n`). Its spelling acts as
/// the entry's **identifier**, Pyac key `hdif tyec` (`n:07285306-n`). The record
/// head therefore uses this class, not `name_` (`gi`, 0x225E), which names a
/// value.
pub(super) const WORD_NOUN_CLASS: u16 = 0x30be;
/// The name-type marker (`gi`, HNUC 0x225E) used after a signature's type words.
pub(super) const NAME_TYPE: u16 = 0x225e;
/// Nominative case (`na`).
pub(super) const NOMINATIVE: u16 = 0x24de;
/// Accusative case (`ka`).
pub(super) const ACCUSATIVE: u16 = 0x245e;
/// Essive case (`swih`), the "as" role.
pub(super) const ESSIVE: u16 = 0x414f;
/// Language case (`byah`), marks the language tag in translation records.
pub(super) const LANGUAGE: u16 = 0x488f;
/// Source case (`so`), the "from" role.
pub(super) const SOURCE: u16 = 0x313e;
/// Destination case (`ma`), the "to" role.
pub(super) const DESTINATION: u16 = 0x243e;
/// Instrumental case (`yu`), the "by" role.
pub(super) const INSTRUMENTAL: u16 = 0x287e;
/// Comitative case (`mwah`), the "with" role.
pub(super) const COMITATIVE: u16 = 0x490f;
/// Locative case (`lwoh`), the "at" role.
pub(super) const LOCATIVE: u16 = 0x615f;
/// Sequence-way case (`pwoh`, `atindex`), for a zero-based source-link row.
pub(super) const SEQUENCE_WAY_CASE: u16 = 0x6127;
/// Numeric unembellished_statement word (`do`), which prefixes the zero-based source-link index.
pub(super) const NUMBER_WORD: u16 = 0x327e;
/// Decimal digit words (`zron` through `twun`) used to spell numeric literals.
pub(super) const NUMBER_DIGIT_WORDS: [u16; 10] = [
    0x6cd4, 0x2818, 0xaa0a, 0x680a, 0x8942, 0x2960, 0x8858, 0x4848, 0x4928, 0x6a2a,
];
/// Realis mood (`li`).
pub(super) const REALIS: u16 = 0x217e;
/// Deontic mood (`tu`).
pub(super) const DEONTIC: u16 = 0x295e;
/// Conditional mood.
pub(super) const CONDITIONAL: u16 = 0x29be;
/// Return mood (`fe`, `finally_GRAMMAR`).
pub(super) const MOOD_RETURN: u16 = 0x2d9e;
/// The moods that close a sentence. `hwus` is not one of them: it is the text verb,
/// and a record's verb may be any word or none.
pub(super) const MOODS: [u16; 6] = [
    REALIS,
    DEONTIC,
    CONDITIONAL,
    0x5217, // declarative, ksuh / def
    MOOD_RETURN,
    0x4e27, // paragraph, prah
];
/// Dependent clause marker (`la`). Opens a subordinate clause. Grammar, not a
/// case word: it marks that a sub-sentence follows, and the case word after the
/// clause tail names the clause's role in the outer sentence.
pub(super) const DEPENDENT_CLAUSE: u16 = 0x257e;
/// Clause tail (`ko`). Closes the clause a `la` opened.
pub(super) const CLAUSE_TAIL: u16 = 0x305e;
/// Declarative mood (`ksuh`), used to declare an entry. Distinct from `li` (realis),
/// which closes a record that asserts.
pub(super) const DECLARATIVE: u16 = 0x5217;
/// Paragraph mood (`prah`). Ends the source tree.
pub(super) const PARAGRAPH: u16 = 0x4e27;

/// The lexical verb "text" (`hwus`), which closes a record sentence. Distinct
/// from the text quote header below.
pub(super) const TEXT_VERB: u16 = 0x8a28;

/// Semantic verbs used by the glyph dictionary rows. These are ordinary
/// vocabulary HNUCs, kept here so the source parser and volume writer share one
/// spelling-to-identity mapping.
pub(super) const DICTIONARY_ENTRY: [u16; 2] = [43370, 27682]; // tlat kwon
pub(super) const WORD_FORM: [u16; 2] = [43370, 2400]; // tlat hfam
/// **grammatical form**, Pyac key `hgaf hfam` (Zim Wiktionary
/// `en_all_nopic_2026-08`, `grammatical_form`): an inflected or otherwise
/// grammatically marked form of a word.
pub(super) const GRAMMATICAL_FORM: [u16; 2] = [0xc990, 0x0960]; // hgaf hfam
pub(super) const TRANSLATION: [u16; 1] = [26894]; // ryan
/// **unique-translation** verb `nwuk ryan`: `nwuk` *unique* + `ryan`
/// *translation*. Marks the row whose surface is the entry's disambiguating English
/// handle. Same row shape as `ryan`; the verb is what separates them.
pub(super) const UNIQUE_TRANSLATION: [u16; 2] = [0x2a26, 0x690e]; // nwuk ryan
pub(super) const SERIES_LINK: [u16; 2] = [60462, 27992]; // rwoc hl6n
pub(super) const DEFINITION: [u16; 2] = [43428, 51206]; // pcat nyif
/// Retired v6 record marker, kept only so the source classifier rejects stale rows.
pub(super) const LEGACY_COMPONENT: [u16; 2] = [10448, 27268]; // hxik pfun
pub(super) const TASK: [u16; 2] = [35117, 44074]; // cwas twot
pub(super) const OPERATION_SIGNATURE: [u16; 2] = [10502, 2249]; // nyak srim
pub(super) const FINAL_RESULT: [u16; 2] = [59498, 10306]; // tlic ksik

// Quote headers. These open a typed unembellished_statement in the codelet stream; they are not
// vocabulary words and must not be looked up as such.

/// Opens a uint16 unembellished_statement.
pub(super) const NUMBER_QUOTE: u16 = 0x881d;
/// Opens a uint32 unembellished_statement (low word, then high word).
pub(super) const UINT32_QUOTE: u16 = 0x901d;
/// Opens a text unembellished_statement (length, then the bytes as words).
pub(super) const TEXT_QUOTE: u16 = 0x0e1d;
