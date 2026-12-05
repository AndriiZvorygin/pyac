//! Parser functions to distinguish grammar words from root words.
//!
//! Grammar words (function words) structure sentences and have grammatical functions.
//! Root words (content words) convey lexical meaning.
//!
//! This module provides functions to identify which category a word belongs to.

/// Returns true if the word is a grammar word (function word).
///
/// Grammar words include:
/// - Case markers (na, ka, ti, ma, so, ga, swih, yu, ye, etc.)
/// - Mood markers (li, ksuh, etc.)
/// - Clause role markers (ta, wu, je, xwih, rweh, gveh, bu, etc.)
/// - Other grammatical particles
pub fn is_grammar_word(word: &str) -> bool {
    matches!(word,
        // Case markers
        "na" | "ka" | "ti" | "ma" | "so" | "ga" | "swih" | "yu" | "ye" |
        "ta" | "wu" | "je" | "xwih" | "rweh" | "gveh" | "bu" |
        "twah" | "nweh" | "twih" | "lwih" | "psuh" | "sweh" |
        "pwih" | "bveh" | "gvah" | "tsi7h" | "myah" | "tweh" |
        "txih" | "kxeh" | "mwah" | "yi" | "sa7" | "pwah" |
        "nwah" | "twoh" | "dwoh" | "bweh" | "kwuh" | "pwuh" | "fyuh" |
        "jlah" | "pwoh" | "fwuh" | "lwah" |
        
        // Mood markers
        "li" | "ksuh" | "hpim" | "nwim" | "twim" | "ksim" |
        "htim" | "hdim" | "hjim" | "tcim" | "fyam" | "ryam" |
        "htam" | "hkum" | "hnum" | "hsum" | "htum" | "tlem" | "pxom" |
        "si" | "ri" | "ni" | "mi" | "pi" | "ki" | "ti" | "ci" |
        
        // Other grammar particles
        "ve" | "ka" | "na" | "ta" | "ra" | "la" | "sa" |
        "ya" | "wa" | "ha" | "ma" | "ba" | "da" | "ga"
    )
}

/// Returns true if the word is a root word (content word).
///
/// Root words convey lexical meaning and include:
/// - Nouns, verbs, adjectives, adverbs
/// - Content words with specific meanings
pub fn is_root_word(word: &str) -> bool {
    !is_grammar_word(word) && word.len() > 0
}

/// Returns the word category for a given word.
pub fn word_category(word: &str) -> WordCategory {
    if is_grammar_word(word) {
        WordCategory::Grammar
    } else if is_root_word(word) {
        WordCategory::Root
    } else {
        WordCategory::Unknown
    }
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
    fn test_case_markers_are_grammar_words() {
        assert!(is_grammar_word("na"));  // nominative
        assert!(is_grammar_word("ka"));  // accusative
        assert!(is_grammar_word("ti"));  // genitive
        assert!(is_grammar_word("ma"));  // destination
        assert!(is_grammar_word("so"));  // source
        assert!(is_grammar_word("ga"));  // way/location
        assert!(is_grammar_word("swih")); // essive
        assert!(is_grammar_word("yu"));  // instrumental
    }

    #[test]
    fn test_mood_markers_are_grammar_words() {
        assert!(is_grammar_word("li"));    // realis
        assert!(is_grammar_word("ksuh"));  // declarative
        assert!(is_grammar_word("si"));    // potential
        assert!(is_grammar_word("ri"));    // optative
    }

    #[test]
    fn test_root_words_are_not_grammar_words() {
        assert!(!is_grammar_word("myim"));   // immune
        assert!(!is_grammar_word("swoh"));   // sequential
        assert!(!is_grammar_word("tlat"));   // word
        assert!(!is_grammar_word("kwon"));   // dictionary
        assert!(!is_grammar_word("ryan"));   // translation
    }

    #[test]
    fn test_word_category() {
        assert_eq!(word_category("na"), WordCategory::Grammar);
        assert_eq!(word_category("ka"), WordCategory::Grammar);
        assert_eq!(word_category("myim"), WordCategory::Root);
        assert_eq!(word_category("swoh"), WordCategory::Root);
        assert_eq!(word_category("tlat"), WordCategory::Root);
    }
}