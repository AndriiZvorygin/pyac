//! Digest-bound lookup **index**, Pyac key `lwat txik` (Open English WordNet
//! 2025 `n:06503777-n`), stored beside rather than inside a dictionary volume.
//! Its **computer address**, Pyac key `kyut hdiis` (Open English WordNet 2025
//! `n:06367922-n`), is the code used to locate stored information.

//! Named after `lwat txik` ("index number", unique translation).
//! Pyac key: `lwat txik`. Dictionary lookup: *a number that identifies an index entry*.

#[path = "lookup_index/convert_to_new_faith.rs"]
mod convert_to_new_faith;
#[path = "lookup_index/purpose_built_path.rs"]
mod purpose_built_path;
#[path = "lookup_index/understandable_hearing_sub.rs"]
mod understandable_hearing_sub;

use std::io::Cursor;
use std::ops::Range;
use unicode_normalization::UnicodeNormalization;

use super::lector::DictionaryReadError;
use super::understandable_hearing::read_sentence;
use pyac_vliw_core::text_encode::CODELET_WIDTH;

pub(super) use convert_to_new_faith::encode_index_pack;
pub(super) use purpose_built_path::load_or_rebuild;

pub(super) const INDEX_SCHEMA: &str = "definition-terms-source-relations-surface-aliases/4";

/// Normalize a language-tagged **translation** surface for derived lookup
/// postings. Pyac spellings use the separate `tlat hfam` word-form relation.
///
/// The Pyac branch stores the canonical spelling, so a posting written from the
/// dictionary and a posting derived from a query are the same string for the same
/// key — whatever form either side happened to be written in.
pub(super) fn normalise_surface(language: &str, surface: &str) -> String {
    if language == "pyac" {
        return orthodoxConforming_linguisticCommunicationProcess_spelling(surface).unwrap_or_else(|| surface.to_owned());
    }

    let mut normalized = String::new();
    for character in surface.nfc() {
        if character.is_whitespace() || is_separator(character) {
            if !normalized.is_empty() && !normalized.ends_with(' ') {
                normalized.push(' ');
            }
        } else {
            normalized.push(character);
        }
    }
    if normalized.ends_with(' ') {
        normalized.pop();
    }
    normalized
}

/// Parse a **computer address**, Pyac key `kyut hdiis` (Open English WordNet 2025
/// `n:06367922-n`), as one or more HNUC word identities.
pub(super) fn linguisticCommunicationProcess_surface_words(surface: &str) -> Option<Vec<u16>> {
    let canonical = orthodoxConforming_linguisticCommunicationProcess_spelling(surface)?;
    canonical
        .split(' ')
        .map(pyac_vliw_core::word_code::encode)
        .collect::<Result<Vec<_>, _>>()
        .ok()
}

/// **orthodox-conforming**, Pyac key `hrif hwaf` (Open English WordNet 2025
/// `s:01694697-s`): *"conforming to orthodox or recognized rules"* — the entry
/// carries *canonical* as a lexical form. The canonical Pyac spelling of a
/// written surface.
///
/// **Lowering comes first, then the encoder.** An IPA reading is not a Pyac spelling:
/// it is lowered to the Pyac it notates, and only then handed to the encoder. Doing it
/// the other way round let `ʰdi˦s` be read as `di` — a real but unrelated word.
///
/// # There is no segmentation here
///
/// [`pyac_vliw_core::text_encode::encode_sentence`] already cuts a spelling into
/// words: a word's length follows from its glyph shape and the scan is forward-only,
/// so `kfenpcat` is two words without any separator. Re-implementing that scan would
/// be a second copy of the rule, and the two would eventually disagree. This function
/// only *reads back* what the encoder decided.
///
/// # Detection is the codec's verdict, not a character class
///
/// [`word_code::encode`] and [`word_code::encode_ipa`] are strict complements: exactly
/// one accepts a given spelling. So a piece the glyph codec rejects and the IPA codec
/// accepts **is** an IPA reading, and lowering it is decoding the identity it just
/// produced back to glyphs.
pub fn orthodoxConforming_linguisticCommunicationProcess_spelling(surface: &str) -> Option<String> {
    // A single atom names itself. Some atoms are also grammar at a sentence head — `do`
    // is the 16-bit number opener, `po`/`pu`/`tl6h` are width words — so encoding the
    // surface as a *sentence* reads them as syntax and returns the wrong spelling: `do`
    // comes back as the quote header word, `po` as itself plus that word. One atom is
    // that atom, and the case is settled before the sentence reading is tried.
    let trimmed = surface.trim();
    if !trimmed.is_empty() && !trimmed.contains(char::is_whitespace) {
        if let Ok(identity) = pyac_vliw_core::word_code::encode(trimmed) {
            return Some(words_spelling(&[identity]));
        }
        if let Ok(identity) = pyac_vliw_core::word_code::encode_ipa(trimmed) {
            return Some(words_spelling(&[identity]));
        }
    }

    if let Some(words) = encode_words(surface) {
        return Some(words_spelling(&words));
    }

    // The encoder rejected it, so a piece is an IPA reading. Lower each piece and
    // hand the canonical result back to the same encoder.
    let mut lowered = String::with_capacity(surface.len());
    for (position, piece) in surface.split_whitespace().enumerate() {
        let identity = pyac_vliw_core::word_code::encode(piece)
            .or_else(|_| pyac_vliw_core::word_code::encode_ipa(piece))
            .ok()?;
        let mut reading = [0u8; 5];
        let length =
            pyac_vliw_core::word_code::decode_tone_approximation(identity, &mut reading).ok()?;
        if position > 0 {
            lowered.push(' ');
        }
        lowered.push_str(std::str::from_utf8(&reading[..length]).ok()?);
    }
    encode_words(&lowered).map(|words| words_spelling(&words))
}

/// The word identities the encoder produces for a spelling.
///
/// Read back through the pack writer and the reader's own sentence splitter, so a
/// spelling that spans several codelets is handled the same way the dictionary reader
/// handles it.
fn encode_words(surface: &str) -> Option<Vec<u16>> {
    let mut buffer = [[0u32; CODELET_WIDTH]; 64];
    let filled = pyac_vliw_core::text_encode::encode_sentence(surface, &mut buffer).ok()?;
    let codelets = buffer[..filled]
        .iter()
        .map(|codelet| codelet.map(|word| word as u16))
        .collect::<Vec<_>>();
    let bytes = crate::encode_pack(&codelets).ok()?;
    let mut cursor = Cursor::new(bytes);
    let sentence = read_sentence(&mut cursor, 0, filled as u32).ok()?;
    Some(sentence.words)
}

/// The canonical spelling of a run of word identities.
fn words_spelling(words: &[u16]) -> String {
    words
        .iter()
        .map(|word| {
            let mut reading = [0u8; 5];
            match pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut reading) {
                Ok(length) => String::from_utf8_lossy(&reading[..length]).into_owned(),
                Err(_) => format!("<{word:04x}>"),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Render a canonical Pyac word-form vector for surface retrieval.
pub(super) fn linguisticCommunicationProcess_word_form_surface(key: &[u16]) -> Option<String> {
    let mut surface = String::new();
    for (position, word) in key.iter().enumerate() {
        let mut reading = [0u8; 5];
        let length =
            pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut reading).ok()?;
        if position > 0 {
            surface.push(' ');
        }
        surface.push_str(std::str::from_utf8(&reading[..length]).ok()?);
    }
    (!surface.is_empty()).then_some(surface)
}

fn is_separator(character: char) -> bool {
    matches!(
        character,
        '-' | '_' | '.' | '\u{2010}'..='\u{2014}' | '\u{2212}' | '\u{fe63}' | '\u{ff0d}'
    )
}

/// Companion path used by `DictionaryFileReader::open_with_index`.
pub fn companion_index_path(volume_path: &std::path::Path) -> std::path::PathBuf {
    purpose_built_path::sidecar_path(volume_path)
}

#[derive(Default)]
pub(super) struct SidecarIndex {
    pub(super) digest: String,
    pub(super) schema: String,
    pub(super) canonical: Vec<(Vec<u16>, u32)>,
    pub(super) surfaces: Vec<SurfaceRecord>,
    pub(super) sources: Vec<SourceRecord>,
    pub(super) relations: Vec<RelationRecord>,
    pub(super) definition_terms: Vec<DefinitionTermRecord>,
    pub(super) operations: Vec<OperationRecord>,
}

pub(super) struct SurfaceRecord {
    pub(super) surface: Vec<u16>,
    pub(super) language: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct SourceRecord {
    pub(super) identifier: String,
    pub(super) dataset: String,
    pub(super) release: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct RelationRecord {
    pub(super) identifier: String,
    pub(super) dataset: String,
    pub(super) release: String,
    pub(super) relation: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct DefinitionTermRecord {
    pub(super) term: String,
    pub(super) language: String,
    pub(super) keys: Vec<Vec<u16>>,
}

pub(super) struct OperationRecord {
    pub(super) signature: Vec<u16>,
    pub(super) keys: Vec<Vec<u16>>,
}

impl SidecarIndex {
    pub(super) fn orthodoxConforming_continuousInterval(
        &self,
        key: &[u16],
        entries_end: u32,
    ) -> Option<Range<u32>> {
        let position = self
            .canonical
            .binary_search_by(|row| row.0.as_slice().cmp(key))
            .ok()?;
        let start = self.canonical[position].1;
        let end = self
            .canonical
            .get(position + 1)
            .map_or(entries_end, |row| row.1);
        Some(start..end)
    }

    pub(super) fn orthodoxConforming_keys(&self) -> Vec<Vec<u16>> {
        self.canonical.iter().map(|row| row.0.clone()).collect()
    }

    /// **code-strip**, Pyac key `hkom traf`: the canonical key rows — each
    /// stripped to key plus computer address — in index order.
    pub(super) fn orthodoxConforming_codeStrip(&self) -> Vec<(Vec<u16>, u32)> {
        self.canonical.clone()
    }

    /// The canonical key whose entry is stored at a computer address.
    pub(super) fn orthodoxConforming_key_at_computerAddress(&self, offset: u32) -> Option<&[u16]> {
        self.canonical
            .binary_search_by_key(&offset, |row| row.1)
            .ok()
            .map(|position| self.canonical[position].0.as_slice())
    }

    /// The computer address at which a canonical key's entry is stored.
    pub(super) fn orthodoxConforming_computerAddress(&self, key: &[u16]) -> Option<u32> {
        self.canonical
            .binary_search_by(|row| row.0.as_slice().cmp(key))
            .ok()
            .map(|position| self.canonical[position].1)
    }

    pub(super) fn surface_keys(&self, language: &str, surface: &str) -> Option<&[Vec<u16>]> {
        let normalized = normalise_surface(language, surface);
        let form: Vec<u16> = normalized.encode_utf16().collect();
        self.surfaces
            .binary_search_by(|row| {
                row.surface
                    .cmp(&form)
                    .then_with(|| row.language.as_str().cmp(language))
            })
            .ok()
            .map(|position| self.surfaces[position].keys.as_slice())
    }

    pub(super) fn informationSource_keys(
        &self,
        dataset: &str,
        release: &str,
        identifier: &str,
    ) -> Option<&[Vec<u16>]> {
        self.sources
            .binary_search_by(|row| {
                (
                    row.identifier.as_str(),
                    row.dataset.as_str(),
                    row.release.as_str(),
                )
                    .cmp(&(identifier, dataset, release))
            })
            .ok()
            .map(|position| self.sources[position].keys.as_slice())
    }

    pub(super) fn relation_keys(
        &self,
        dataset: &str,
        release: &str,
        identifier: &str,
        relation: &str,
    ) -> Option<&[Vec<u16>]> {
        self.relations
            .binary_search_by(|row| {
                (
                    row.identifier.as_str(),
                    row.dataset.as_str(),
                    row.release.as_str(),
                    row.relation.as_str(),
                )
                    .cmp(&(identifier, dataset, release, relation))
            })
            .ok()
            .map(|position| self.relations[position].keys.as_slice())
    }

    pub(super) fn definition_keys(
        &self,
        language: &str,
        terms: &[String],
    ) -> Option<Vec<Vec<u16>>> {
        let mut matching: Option<Vec<Vec<u16>>> = None;
        for term in terms {
            let keys = self
                .definition_terms
                .binary_search_by(|row| {
                    (row.term.as_str(), row.language.as_str()).cmp(&(term.as_str(), language))
                })
                .ok()
                .map(|position| self.definition_terms[position].keys.as_slice())?;
            matching = Some(match matching {
                None => keys.to_vec(),
                Some(previous) => intersect_ordered_keys(&previous, keys),
            });
            if matching.as_ref().is_some_and(Vec::is_empty) {
                break;
            }
        }
        matching
    }

    pub(super) fn ruleSpecifiedDataProcessing_keys(&self, signature: &[u16]) -> Option<&[Vec<u16>]> {
        self.operations
            .binary_search_by(|row| row.signature.as_slice().cmp(signature))
            .ok()
            .map(|position| self.operations[position].keys.as_slice())
    }

    /// **computer-address**, Pyac key `kyut hdiis` (Open English WordNet 2025
    /// `n:06367922-n`): *"(computer science) the code that identifies where a piece
    /// of information is stored"*. The computer address at which each key's entry
    /// is stored in the canonical index.
    pub(super) fn computerAddress_for_keys(
        &self,
        keys: &[Vec<u16>],
    ) -> Result<Vec<u32>, DictionaryReadError> {
        keys.iter()
            .map(|key| {
                self.canonical
                    .binary_search_by(|row| row.0.cmp(key))
                    .ok()
                    .map(|position| self.canonical[position].1)
                    .ok_or(DictionaryReadError::InvalidRecord(
                        "sidecar posting names an unknown canonical key",
                    ))
            })
            .collect()
    }
}

/// Tokenize definition text and queries with the same deterministic rules:
/// lowercase Unicode, normalize to NFC, and split on non-alphanumeric characters.
pub(super) fn definition_terms(value: &str) -> Vec<String> {
    use unicode_normalization::UnicodeNormalization;

    let lowercase: String = value.chars().flat_map(char::to_lowercase).collect();
    let normalized: String = lowercase.nfc().collect();
    let mut terms = Vec::new();
    let mut current = String::new();
    for character in normalized.chars() {
        if character.is_alphanumeric() {
            current.push(character);
        } else if !current.is_empty() {
            terms.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        terms.push(current);
    }
    terms.sort_unstable();
    terms.dedup();
    terms
}

/// **ordered**, Pyac identifier `rwoc hlas` (Open English WordNet 2025
/// `a:01685687-a`): *"disposed or placed in a particular kind of order"*.
/// Merges two ordered key lists and returns the keys present in both.
fn intersect_ordered_keys(left: &[Vec<u16>], right: &[Vec<u16>]) -> Vec<Vec<u16>> {
    let (mut left_index, mut right_index) = (0, 0);
    let mut intersection = Vec::new();
    while left_index < left.len() && right_index < right.len() {
        match left[left_index].cmp(&right[right_index]) {
            std::cmp::Ordering::Less => left_index += 1,
            std::cmp::Ordering::Greater => right_index += 1,
            std::cmp::Ordering::Equal => {
                intersection.push(left[left_index].clone());
                left_index += 1;
                right_index += 1;
            }
        }
    }
    intersection
}

pub(super) use understandable_hearing_sub::decode_index_pack;
