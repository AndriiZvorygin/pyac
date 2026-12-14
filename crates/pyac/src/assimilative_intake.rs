//! Exact dictionary lookup primitives for the Rust sentence-lowering path.
//!
//! Named after `tlak hcoip` ("assimilative intake", unique translation).
//! Pyac key: `tlak hcoip`. Dictionary lookup: *assimilate or take in*.
//!
//! A **word form**, Pyac key `tlat hfam` (*"the phonological or orthographic
//! sound or appearance of a word"*), may identify one or several entries. Each
//! returned key is a canonical **computer address**, Pyac key `kyut hdiis`
//! (*"the code that identifies where a piece of information is stored"*). This
//! module resolves one supplied form; sentence parsing, semantic-role assignment,
//! and complete Pyac lowering belong to the caller.

use std::io::{Read, Seek};
#[cfg(test)]
use std::ops::Range;

use crate::dictionary::{DictionaryFileReader, DictionaryReadError};

#[cfg(test)]
#[path = "absorption/tests.rs"]
mod tests;

/// The exact dictionary keys supported by one language-qualified surface.
///
/// An empty result is unknown, one key is unambiguous at the dictionary surface
/// layer, and multiple keys remain ambiguous. This result alone does not decide
/// whether a complete source sentence can be lowered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceResolution {
    Unknown,
    Unique { key: Vec<u16> },
    Ambiguous { keys: Vec<Vec<u16>> },
}

/// One greedily selected dictionary form over a range of caller-supplied words.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceMatch {
    /// Half-open word range in the supplied token slice.
    pub token_range: Range<usize>,
    /// The joined surface queried in the dictionary index.
    pub surface: String,
    /// The distinct dictionary keys for that surface.
    pub resolution: SurfaceResolution,
}

/// **locate-attempt**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover, or try to establish the
/// existence of"*. Resolve one language-qualified form to its distinct
/// canonical dictionary keys.
///
/// Lookup normalization is owned by the dictionary index. Keys are sorted so the
/// result is deterministic even if the index's offset order changes.
pub fn locateAttempt_surface<R: Read + Seek>(
    reader: &mut DictionaryFileReader<R>,
    language: &str,
    surface: &str,
) -> Result<SurfaceResolution, DictionaryReadError> {
    let offsets = reader.lookup_surface(language, surface)?;
    let mut keys = Vec::with_capacity(offsets.len());
    for offset in offsets {
        let key =
            reader
                .orthodoxConforming_key_at_computerAddress(offset)?
                .ok_or(DictionaryReadError::InvalidRecord(
                    "surface index offset has no canonical dictionary key",
                ))?;
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys.sort();

    Ok(match keys.len() {
        0 => SurfaceResolution::Unknown,
        1 => SurfaceResolution::Unique {
            key: keys.remove(0),
        },
        _ => SurfaceResolution::Ambiguous { keys },
    })
}

/// The **examine** step of `locateAttempt_surface`, Pyac identifier `hzi7n`
/// (Open English WordNet 2025 `v:00646245-v`): *"consider in detail and subject
/// to an analysis in order to discover essential features or meaning"*. Resolve
/// a token sequence with longest exact dictionary forms first.
///
/// The caller supplies tokens from one phrase region, already split at sentence
/// and punctuation boundaries. An ambiguous longest match is retained as
/// ambiguous; it is never replaced with a shorter match that happens to be unique.
#[cfg(test)]
pub fn examine_longest_phrases<R: Read + Seek>(
    reader: &mut DictionaryFileReader<R>,
    language: &str,
    tokens: &[&str],
) -> Result<Vec<SurfaceMatch>, DictionaryReadError> {
    let mut matches = Vec::new();
    let mut start = 0;
    while start < tokens.len() {
        let mut selected = None;
        let mut single_word = SurfaceResolution::Unknown;
        for end in (start + 1..=tokens.len()).rev() {
            let surface = tokens[start..end].join(" ");
            let resolution = locateAttempt_surface(reader, language, &surface)?;
            if end == start + 1 {
                single_word = resolution.clone();
            }
            if resolution != SurfaceResolution::Unknown {
                selected = Some((end, surface, resolution));
                break;
            }
        }
        let (end, surface, resolution) =
            selected.unwrap_or_else(|| (start + 1, tokens[start].to_owned(), single_word));
        matches.push(SurfaceMatch {
            token_range: start..end,
            surface,
            resolution,
        });
        start = end;
    }
    Ok(matches)
}
