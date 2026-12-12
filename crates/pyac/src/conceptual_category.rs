//! Parser functions to distinguish grammar words from root words.
//!
//! Grammar words (function words) structure sentences and have grammatical functions.
//! Root words (content words) convey lexical meaning.
//!
//! Classification is algorithmic, based on the glyph shape of the Pyac spelling,
//! not a hand-maintained list. The rule lives in the word codec
//! (`pyac_vliw_core::semantics_runtime::word_code::classify`):
//!
//! - 2-3 glyphs → short grammar
//! - 4-5 glyphs ending in `h` → long grammar
//! - 4-5 glyphs starting with `h` → short root
//! - any other 4-5 glyph word → long root
//!
//! This mirrors the C `code_ACC_type` classification and is pinned against the
//! reference codec over the whole vocabulary.

//! Named after `tyun tsuk` ("conceptual category", unique translation).
//! Pyac key: `tyun tsuk`. Dictionary lookup: *a general concept that marks divisions or coordinations in a conceptual scheme*.

use pyac_vliw_core::word_code::{self, WordClass};

/// Returns true if the word is a grammar word (function word).
///
/// A word is grammar when its glyph shape classifies as `ShortGrammar` or
/// `LongGrammar`: two or three glyphs, or four or five glyphs ending in `h`.
pub fn is_grammar_word(word: &str) -> bool {
    matches!(classify(word), Some(WordClass::ShortGrammar | WordClass::LongGrammar))
}

/// **root-word**, Pyac key `hbis hrif` (Open English WordNet 2025
/// `n:06305722-n`): *"a word serving as the basis for inflected or derived
/// forms"*. Returns true if the word is a root word (content word).
///
/// A word is a root when its glyph shape classifies as `ShortRoot` or
/// `LongRoot`: four or five glyphs, not ending in `h` and not starting with
/// `h` for the short form.
pub fn is_rootWord(word: &str) -> bool {
    matches!(classify(word), Some(WordClass::ShortRoot | WordClass::LongRoot))
}

/// **conceptual-category**, Pyac key `tyun tsuk` (Open English WordNet 2025
/// `n:05847274-n`): *"a general concept that marks divisions or coordinations
/// in a conceptual scheme"*. Returns the conceptual category (grammar or root)
/// for a given word.
pub fn word_conceptualCategory(word: &str) -> WordCategory {
    match classify(word) {
        Some(WordClass::ShortGrammar | WordClass::LongGrammar) => WordCategory::Grammar,
        Some(WordClass::ShortRoot | WordClass::LongRoot) => WordCategory::Root,
        _ => WordCategory::Unknown,
    }
}

/// Classify a spelling using the word codec's shape rule.
fn classify(word: &str) -> Option<WordClass> {
    word_code::classify(word.as_bytes()).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordCategory {
    /// Grammar word (function word) - case markers, mood markers, particles
    Grammar,
    /// Root word (content word) - nouns, verbs, adjectives, etc.
    Root,
    /// Unknown word type
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_words_are_grammar() {
        // 2-3 glyphs are short grammar by shape.
        assert!(is_grammar_word("na"));  // nominative
        assert!(is_grammar_word("ka"));  // accusative
        assert!(is_grammar_word("ti"));  // genitive
        assert!(is_grammar_word("ma"));  // destination
        assert!(is_grammar_word("so"));  // source
        assert!(is_grammar_word("ga"));  // way/location
        assert!(is_grammar_word("ca"));  // greeting particle
        assert!(is_grammar_word("ci"));  // adjective former
    }

    #[test]
    fn test_trailing_h_is_long_grammar() {
        // 4-5 glyphs ending in h are long grammar.
        assert!(is_grammar_word("swih")); // essive
        assert!(is_grammar_word("ksuh")); // declarative
        assert!(is_grammar_word("psuh")); // locative-ish
        assert!(is_grammar_word("sweh")); // onto
    }

    #[test]
    fn test_leading_h_is_short_root() {
        // 4-5 glyphs starting with h are short root.
        assert!(!is_grammar_word("hcan")); // hello (multi-word)
        assert!(!is_rootWord("hcan") == false); // sanity: it is a root
    }

    #[test]
    fn test_plain_4_5_glyphs_are_long_root() {
        assert!(!is_grammar_word("myim"));   // immune
        assert!(!is_grammar_word("tlat"));   // word
        assert!(!is_grammar_word("kwon"));   // dictionary
        assert!(!is_grammar_word("ryan"));   // translation
    }

    #[test]
    fn test_word_conceptualCategory() {
        assert_eq!(word_conceptualCategory("na"), WordCategory::Grammar);
        assert_eq!(word_conceptualCategory("ka"), WordCategory::Grammar);
        assert_eq!(word_conceptualCategory("ca"), WordCategory::Grammar);
        assert_eq!(word_conceptualCategory("myim"), WordCategory::Root);
        assert_eq!(word_conceptualCategory("tlat"), WordCategory::Root);
    }

    #[test]
    fn test_root_words_are_not_grammar_words() {
        assert!(!is_grammar_word("myim"));
        assert!(!is_grammar_word("tlat"));
        assert!(!is_grammar_word("kwon"));
        assert!(!is_grammar_word("ryan"));
    }
}