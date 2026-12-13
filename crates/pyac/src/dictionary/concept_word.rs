//! The concept-word set: which English words the dictionary grounds as names.
//!
//! **grounding**, Pyac key `hze2t` (the profile file, `kwon/hze2t.pya`): the set
//! this module builds is the one the naming gate reads. A word is grounded when
//! it is a *complete* unique translation: the dictionary's canonical English
//! gloss for a concept, carried by a `nwuk ryan li` row. A plain `ryan li` row is
//! an ordinary translation and does not ground anything. The `ka` before them in
//! the glyph source belongs to the value phrase; the verb phrase and mood are
//! `nwuk ryan li`. It is ungrounded when the word appears only inside a
//! longer gloss, or is one *component* of a compound.
//!
//! **examine**, Pyac key `hzi7n`: *"consider in detail and subject to analysis"*.
//! `render` is the worked example. The volume carries eleven senses of it, every
//! one about fat, but no sense is glossed with the bare word "render" — they are
//! compounds like "rendered-fat". A gloss search finds all eleven and reports a
//! hit; the naming gate rejects the name, because the word is not a complete
//! unique translation. This is why an agent that asks "does the dictionary know
//! this word?" gets a different answer from the gate, and why the answer has to
//! come from one shared set rather than two similar-looking searches.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// **tell of**, Pyac key `hze2t`: report the verdict for each candidate word.
///
/// The result keeps the caller's order so a reader can match candidates to
/// verdicts one line at a time. A word that appears more than once is reported
/// once, at its first position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptWordVerdict {
    /// The candidate exactly as the caller spelled it.
    pub candidate: String,
    /// The lowercase form that was looked up in the set.
    pub normalized: String,
    /// Whether the set contains `normalized` as a complete unique translation.
    pub grounded: bool,
}

/// Build the set of English concept words from unique translations only.
///
/// Unique translations are the dictionary's canonical English glosses for each
/// entry — they carry the specific sense, not the general one. A function name's
/// content words must appear here as **complete unique translations**, not as
/// components of compounds.
///
/// Using unique translations (not all translations) catches cases like `render`:
/// the word exists in the dictionary with 11 senses about fat, but its *unique*
/// translations are compounds like "rendered-fat" or "interpretation-of-thought" —
/// never the standalone word "render". By not splitting on hyphens, the gate
/// correctly rejects "render" as a function name component.
///
/// The authored glyph source under `<workspace>/kwon` is the input, not the
/// compiled volume: the gate runs from a clean checkout, where the volume may be
/// absent.
pub fn concept_words_from_authored_informationSource(
    dictionary_root: &Path,
) -> Result<BTreeSet<String>, ConceptWordError> {
    let parts = read_glyph_parts(dictionary_root)?;
    let source = crate::dictionary::foregather_parts(&parts)?;
    let volume = crate::dictionary::glyph_informationSource_parser(&source)?;

    let mut words = BTreeSet::new();
    for entry in &volume.entries {
        // Only collect from unique translations, not regular translations.
        // Treat each unique translation as a complete concept, not split into words.
        for form in &entry.unique_translation {
            // Normalize to lowercase but keep the full surface (including hyphens).
            let normalized = form.surface.to_ascii_lowercase();
            words.insert(normalized.clone());

            // Also add space-separated versions for multi-word unique translations.
            // This handles cases like "cause to become" as a complete concept.
            if normalized.contains(' ') {
                words.insert(normalized);
            }
        }
    }

    Ok(words)
}

/// Read every `.pya` glyph shard in the dictionary directory, keyed by filename.
fn read_glyph_parts(dictionary_root: &Path) -> Result<BTreeMap<String, String>, ConceptWordError> {
    let mut parts = BTreeMap::new();
    for entry in fs::read_dir(dictionary_root)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "pya") {
            let name = path
                .file_name()
                .expect("dictionary source has a filename")
                .to_string_lossy()
                .into_owned();
            let contents = fs::read_to_string(&path)?;
            parts.insert(name, contents);
        }
    }
    Ok(parts)
}

/// Whether a lowercased identifier word spells a hyphenated gloss.
///
/// `_` separates words and a hyphen joins them into one concept, so a compound
/// gloss is written CamelCase in an identifier: `signify-meaning` is
/// `signifyMeaning` — one word — not `signify_meaning`, which asks for two binds.
/// The identifier has been lowercased by the time this is called, so the capital
/// that marked the boundary is gone; the boundary is recovered from the vocabulary
/// by collapsing each hyphenated gloss and comparing.
///
/// This lives here, beside the set, because two copies of this rule is exactly how
/// `grounding` came to tell an agent that `englishLanguage` was illegal while the
/// gate accepted it.
pub fn spells_compound_gloss(word: &str, concept_words: &BTreeSet<String>) -> bool {
    concept_words
        .iter()
        .any(|gloss| gloss.contains('-') && gloss.replace('-', "") == word)
}

/// Whether one underscore-separated part of an identifier is grounded.
///
/// `_` separates words. A hyphenated gloss inside one of those words is spelled
/// camelCase, so `addenda_dictionaryEntry` asks for two binds: `addenda`, a plain
/// grounded word, and `dictionaryEntry`, which is the gloss `dictionary-entry`
/// written as one word. A part is legal if it is either.
pub fn is_legal_name_component(word: &str, concept_words: &BTreeSet<String>) -> bool {
    concept_words.contains(word) || spells_compound_gloss(word, concept_words)
}

/// Report whether each candidate is grounded.
///
/// A candidate may be a whole identifier: `read_dictionaryEntry` is split on `_`
/// and every part checked, exactly as the naming gate does it. A single word
/// behaves as before.
pub fn tell_concept_word_verdicts(
    concept_words: &BTreeSet<String>,
    candidates: &[String],
) -> Vec<ConceptWordVerdict> {
    let mut reported = BTreeSet::new();
    let mut verdicts = Vec::new();
    for candidate in candidates {
        let normalized = candidate.to_ascii_lowercase();
        if !reported.insert(normalized.clone()) {
            continue;
        }
        // Split on `_` exactly as the naming gate does, and check each part. The
        // part is lowercased inside the check, which is where a camelCase
        // compound like `dictionaryEntry` becomes `dictionaryentry` and matches
        // its gloss `dictionary-entry`. Lowercasing the whole candidate first
        // would erase the boundary before it could be used.
        let grounded = candidate
            .split('_')
            .filter(|part| !part.is_empty())
            .all(|part| {
                let lower = part.to_ascii_lowercase();
                lower.len() < 3 || is_legal_name_component(&lower, concept_words)
            });
        verdicts.push(ConceptWordVerdict {
            candidate: candidate.clone(),
            normalized,
            grounded,
        });
    }
    verdicts
}

/// Why the concept-word set could not be built.
#[derive(Debug)]
pub enum ConceptWordError {
    /// The dictionary directory could not be read.
    ReadDirectory(std::io::Error),
    /// A glyph shard could not be read.
    ReadPart(std::io::Error),
    /// The shards could not be assembled into one authored source.
    Assemble(crate::dictionary::PartsError),
    /// The authored source could not be parsed.
    Parse(crate::dictionary::GlyphError),
}

impl std::fmt::Display for ConceptWordError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ReadDirectory(error) => write!(formatter, "read dictionary directory: {error}"),
            Self::ReadPart(error) => write!(formatter, "read dictionary glyph source: {error}"),
            Self::Assemble(error) => write!(formatter, "assemble authored dictionary: {error}"),
            Self::Parse(error) => write!(formatter, "parse authored dictionary: {error}"),
        }
    }
}

impl std::error::Error for ConceptWordError {}

impl From<crate::dictionary::PartsError> for ConceptWordError {
    fn from(error: crate::dictionary::PartsError) -> Self {
        Self::Assemble(error)
    }
}

impl From<crate::dictionary::GlyphError> for ConceptWordError {
    fn from(error: crate::dictionary::GlyphError) -> Self {
        Self::Parse(error)
    }
}

impl From<std::io::Error> for ConceptWordError {
    fn from(error: std::io::Error) -> Self {
        Self::ReadPart(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn authored_dictionary_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("kwon")
    }

    /// The verdicts an agent needs before naming a function, checked against the
    /// set the naming gate builds. These ten words are the worked example: every
    /// one appears somewhere in the dictionary's translations, and six of them are
    /// still not legal name components.
    #[test]
    fn the_concept_word_set_separates_complete_unique_translations_from_gloss_fragments() {
        let concept_words = concept_words_from_authored_informationSource(&authored_dictionary_root())
            .expect("build the concept-word set from the authored dictionary");

        let candidates: Vec<String> = [
            "append",
            "sentence",
            "end",
            "instructions",
            "entries",
            "source",
            "link",
            "tell",
            "quote",
            "reference",
        ]
        .iter()
        .map(|word| word.to_string())
        .collect();

        let verdicts = tell_concept_word_verdicts(&concept_words, &candidates);
        let report: Vec<(&str, bool)> = verdicts
            .iter()
            .map(|verdict| (verdict.normalized.as_str(), verdict.grounded))
            .collect();

        assert_eq!(
            report,
            vec![
                ("append", false),
                ("sentence", true),
                ("end", false),
                ("instructions", false),
                ("entries", false),
                ("source", false),
                ("link", false),
                ("tell", true),
                ("quote", true),
                ("reference", true),
            ],
            "`sentence` is grounded because entry `djes` carries it as a complete unique \
             translation. `append` is not: the only bare occurrence is a plain `ka ryan` \
             row, and every unique translation containing the string is longer \
             (`appendage`, `appendicitis`, `slender-flexible-appendage`)."
        );
    }

    /// The defect this whole module exists to prevent: a gloss search finds
    /// `render` and says yes, the concept-word set says no, because no sense of
    /// `render` is glossed with the bare word.
    #[test]
    fn a_word_present_only_inside_compound_glosses_is_not_grounded() {
        let concept_words = concept_words_from_authored_informationSource(&authored_dictionary_root())
            .expect("build the concept-word set from the authored dictionary");

        let verdicts = tell_concept_word_verdicts(&concept_words, &["render".to_string()]);

        assert!(
            !verdicts[0].grounded,
            "`render` must not be grounded: its unique translations are compounds like \
             `rendered-fat`, never the standalone word"
        );
    }

    #[test]
    fn candidates_are_reported_once_in_caller_order_and_lowercased() {
        let concept_words: BTreeSet<String> = ["append".to_string(), "tell".to_string()]
            .into_iter()
            .collect();
        let candidates: Vec<String> = ["Tell", "append", "TELL", "end"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let verdicts = tell_concept_word_verdicts(&concept_words, &candidates);

        let report: Vec<(&str, bool)> = verdicts
            .iter()
            .map(|verdict| (verdict.normalized.as_str(), verdict.grounded))
            .collect();
        assert_eq!(
            report,
            vec![("tell", true), ("append", true), ("end", false)],
            "the caller's order is kept, duplicates collapse at first position, \
             and case does not change the verdict"
        );
    }
}
