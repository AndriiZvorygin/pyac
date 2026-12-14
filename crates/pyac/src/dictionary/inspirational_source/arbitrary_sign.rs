//! Parse the glyph `.pya` source into a volume.
//!
//! This is the other half of `pyac::decode_linguisticCommunicationProcess_informationSource`. That turns a volume into
//! glyph text; this turns glyph text back into a volume, so the glyph form is a
//! source tree rather than a one-way dump.
//!
//! # Line parsing
//!
//! Ordinary glyph rows go through `encode_sentence` and the volume's sentence
//! reader. Operation signatures use a positional parser because their type words
//! are data by field position: in particular, the generic encoder reads `do` as a
//! numeric literal opener and changes it instead of preserving the `do` type word.
//! The positional path preserves type words directly, without adding quote
//! markers. Both paths produce sentence and codelet structures that this file
//! groups into the profile, entries, and records the volume needs.
//!
//! # How a line is classified
//!
//! Three tests, in order:
//!
//! 1. The subject is the profile subject (`lyin kwon`) — a profile sentence. The
//!    first is the kind marker, the second the metadata; `distinguishingMark_parser` and
//!    `metadata_parser` read them, because they are the same record shapes the
//!    volume reader already handles.
//! 2. The mood is `ksuh` (declarative) — an entry declaration, which opens an
//!    entry and names its key.
//! 3. Anything else is a record, and belongs to the entry the last declaration
//!    opened.
//!
//! # Reading ordinary rows back
//!
//! An ordinary rendered line is one sentence, but it can span several codelets: a
//! text quote over fourteen units spills into continuation codelets whose word 0 is
//! payload. `decode_dictionaryEntry` wants sentences, not codelets, so they are read back
//! through the reader's own splitter rather than re-derived. Signature rows instead
//! use their explicit type/case structure to build the same words and boundaries.

//! Named after `hfam tyec` ("arbitrary sign", unique translation).
//! Pyac key: `hfam tyec`. Dictionary lookup: *a sign that has no inherent connection to what it represents*.

use std::io::Cursor;

use super::super::decode::decode_dictionaryEntry;
use super::super::legal_record::{PROFILE_SUBJECT, PROFILE_VERSION_V8, PROFILE_VERSION_V9};
use super::super::rule_book::{DictionaryMetadata, DictionaryVolume, DictionaryVolumeError};
use super::super::spelling::{
    ACCUSATIVE, CLAUSE_TAIL, COMITATIVE, DECLARATIVE, DEPENDENT_CLAUSE, DICTIONARY_ENTRY, ESSIVE,
    INSTRUMENTAL, MOODS, OPERATION_SIGNATURE, REALIS, SOURCE, TEXT_QUOTE,
};
use super::super::understandable_hearing::{
    RecordSubject, Sentence, logicalSubject_endExtremity, distinguishingMark_parser, read_sentence,
    take_note_logicalSubject, take_textualMatter, take_vector, validityConfirmation_word,
};
use crate::WORDS_PER_CODELET;

/// Why a glyph source could not be read.
#[derive(Debug)]
pub enum GlyphError {
    /// A line is not Pyac.
    Encode { line: usize, reason: String },
    /// The source is missing the profile pair, or a record precedes any entry.
    Shape(&'static str),
    /// A sentence is well-formed but not a record the volume carries.
    Entry {
        line: usize,
        error: DictionaryVolumeError,
    },
}

impl std::fmt::Display for GlyphError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Encode { line, reason } => {
                write!(
                    formatter,
                    "line {line}: glyph line does not parse: {reason}"
                )
            }
            Self::Shape(reason) => formatter.write_str(reason),
            Self::Entry { line, error } => write!(formatter, "line {line}: {error}"),
        }
    }
}

impl std::error::Error for GlyphError {}

/// Whether a source text uses glyph Pyac syntax.
///
/// Glyph sentences do not have a fixed first word: `wo` is needed only when a key
/// spelling would otherwise be read as grammar. Testing for `wo` would therefore
/// misread ordinary entries whose keys do not need the quote.
pub fn is_glyph_informationSource(text: &str) -> bool {
    match text
        .lines()
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim_start())
    {
        Some(line) => !line.starts_with("su "),
        None => false,
    }
}

/// One entry's sentences, gathered between its declaration and the next.
///
/// The codelets are kept beside the sentences because `decode_dictionaryEntry` takes both and
/// resolves a definition body by slicing the codelet run; dropping them would shift
/// every span after the first definition.
type EntryRun = (Vec<u16>, Vec<[u16; WORDS_PER_CODELET]>, Vec<Sentence>);

/// Parse a glyph source into a volume.
pub fn glyph_informationSource_parser(text: &str) -> Result<DictionaryVolume, GlyphError> {
    let mut kind: Option<String> = None;
    let mut metadata: Option<DictionaryMetadata> = None;
    let mut runs: Vec<EntryRun> = Vec::new();

    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw.trim();
        if line.is_empty() || line == "prah" {
            continue;
        }
        let (codelets, sentence) = encode_line(line, line_number)?;

        // The first line is the pack header — `pyac na do hyik mwah hyif hwus li`.
        // It states the format version, which `encode_dictionary` writes itself, so
        // the parser skips it rather than treating it as a record.
        //
        // The test is the **verb**, not the subject: `pyac` is also a real dictionary
        // entry, so its declaration and records begin with the same subject. Only the
        // header carries the `hyif hwus` verb.
        if is_frontMatter_sentence(&sentence) {
            continue;
        }

        // A declaration is tested first, because `lyin kwon` is also a dictionary
        // entry: its declaration and records begin with the profile subject, and
        // only the declarative mood tells them apart. The profile sentences are the
        // two that come before any declaration.
        if sentence.words.last() == Some(&DECLARATIVE) {
            let key = declaration_key(&sentence).map_err(|error| {
                GlyphError::Shape(Box::leak(
                    format!(
                        "line {line_number}: {error}; words were {:04x?}",
                        sentence.words
                    )
                    .into_boxed_str(),
                ))
            })?;
            runs.push((key, Vec::new(), Vec::new()));
            continue;
        }

        // Before the first declaration, a profile-subject sentence is the marker or
        // the metadata. After it, the same subject is that entry's record.
        if runs.is_empty() && is_metadata_sentence(&sentence) {
            // The marker is the one that comes first; the metadata follows it.
            if kind.is_none() {
                kind = Some(
                    distinguishingMark_parser(&sentence.words)
                        .map_err(|_| GlyphError::Shape("the kind marker is malformed"))?,
                );
            } else {
                metadata = Some(read_metadata(
                    &sentence.words,
                    kind.clone().unwrap_or_default(),
                )?);
            }
            continue;
        }

        let Some((_, run_codelets, sentences)) = runs.last_mut() else {
            return Err(GlyphError::Shape(
                "a record appears before any entry declaration",
            ));
        };
        run_codelets.extend(codelets);
        sentences.push(sentence);
    }

    let Some(metadata) = metadata else {
        return Err(GlyphError::Shape(
            "the glyph source has no profile metadata record",
        ));
    };
    if runs.is_empty() {
        return Err(GlyphError::Shape("the glyph source has no entries"));
    }

    let mut entries = Vec::with_capacity(runs.len());
    for (key, codelets, sentences) in &runs {
        let entry = decode_dictionaryEntry(key, codelets, sentences)
            .map_err(|error| GlyphError::Entry { line: 0, error })?;
        entries.push(entry);
    }

    Ok(DictionaryVolume { metadata, entries })
}

/// Alias for glyph_informationSource_parser with clearer naming.
pub fn glyph_linguisticCommunicationProcess_parser(text: &str) -> Result<DictionaryVolume, GlyphError> {
    glyph_informationSource_parser(text)
}

/// Encode one glyph line and return its sentence representation.
///
/// Ordinary rows use the shared sentence encoder and reader. Signature rows use a
/// positional parser so their type and case words remain unchanged.
pub(crate) fn encode_line(
    line: &str,
    line_number: usize,
) -> Result<(Vec<[u16; WORDS_PER_CODELET]>, Sentence), GlyphError> {
    let tokens = line.split_whitespace().collect::<Vec<_>>();
    if let Some((clause_end, handler_frame)) =
        ruleSpecifiedDataProcessing_signatureMark_parts(&tokens)
    {
        let (sentence, raw_text) =
            signatureMark_sentence(&tokens, clause_end, handler_frame, line_number)?;
        let boundaries = sentence
            .boundaries
            .iter()
            .enumerate()
            .filter_map(|(index, boundary)| boundary.then_some(index + 1))
            .collect::<Vec<_>>();
        let codelets = super::super::data_arrangement_format::pack_sentence_words(
            &sentence.words,
            &boundaries,
            &raw_text,
        )
        .map_err(|error| GlyphError::Encode {
            line: line_number,
            reason: error.to_string(),
        })?;
        return Ok((codelets, sentence));
    }

    let mut buffer = [[0u32; CODELET_WIDTH]; 64];
    let filled =
        pyac_vliw_core::text_encode::encode_sentence(line, &mut buffer).map_err(|error| {
            GlyphError::Encode {
                line: line_number,
                reason: format!("{error:?}"),
            }
        })?;
    let codelets: Vec<[u16; WORDS_PER_CODELET]> = buffer[..filled]
        .iter()
        .map(|codelet| codelet.map(|word| word as u16))
        .collect();
    let bytes = crate::encode_pack(&codelets).map_err(|error| GlyphError::Encode {
        line: line_number,
        reason: error.to_string(),
    })?;
    let mut cursor = Cursor::new(bytes);
    let limit = codelets.len() as u32;
    let sentence = read_sentence(&mut cursor, 0, limit).map_err(|error| GlyphError::Encode {
        line: line_number,
        reason: error.to_string(),
    })?;
    Ok((codelets, sentence))
}

/// Locate a signature clause whose type words are written directly, without a
/// `wo` quote word. Signature fields have a fixed structure, so grammar words in
/// these positions are data by position.
fn ruleSpecifiedDataProcessing_signatureMark_parts<'a>(
    tokens: &[&'a str],
) -> Option<(usize, Option<&'a str>)> {
    if tokens.first() != Some(&"la") {
        return None;
    }
    tokens
        .iter()
        .enumerate()
        .skip(1)
        .rev()
        .find_map(|(clause_end, token)| {
            if *token != "ko" {
                return None;
            }
            match &tokens[clause_end + 1..] {
                ["so", "nyak", "srim", "li"] => Some((clause_end, None)),
                ["so", handler, "yu", "nyak", "srim", "li"] if is_text_framedEnclosure(handler) => {
                    Some((clause_end, Some(*handler)))
                }
                _ => None,
            }
        })
}

/// **framed-enclosure**, Pyac identifier `blit tram`: *"enclose in a frame, as
/// of a picture"*. Whether `token` is a `zi.kyit.` text frame.
fn is_text_framedEnclosure(token: &str) -> bool {
    token.starts_with("zi.kyit.") && token.ends_with(".kyit.zi")
}

/// Build a dictionary signature record from its literal Pyac words. This keeps
/// signature types one-to-one with the source instead of routing them through the
/// sentence parser's quote and literal shortcuts.
fn signatureMark_sentence(
    tokens: &[&str],
    clause_end: usize,
    handler_frame: Option<&str>,
    line_number: usize,
) -> Result<(Sentence, Vec<(usize, usize)>), GlyphError> {
    let parse_word = |spelling: &str| {
        pyac_vliw_core::word_code::encode(spelling).map_err(|error| GlyphError::Encode {
            line: line_number,
            reason: format!("invalid word in operation signature `{spelling}`: {error:?}"),
        })
    };

    let body = tokens[1..clause_end]
        .iter()
        .map(|word| parse_word(word))
        .collect::<Result<Vec<_>, _>>()?;
    if body.is_empty() || !MOODS.contains(body.last().expect("non-empty checked")) {
        return Err(GlyphError::Encode {
            line: line_number,
            reason: "operation signature must end its clause with a mood".into(),
        });
    }

    let mut words = vec![DEPENDENT_CLAUSE];
    let mut boundaries = vec![false];
    let mut raw_text = Vec::new();
    for (index, word) in body.iter().copied().enumerate() {
        words.push(word);
        let final_mood = index + 1 == body.len();
        let end_of_case = pyac_vliw_core::text_encode::is_case(word)
            && (index + 1 == body.len() - 1
                || !pyac_vliw_core::text_encode::is_case(body[index + 1]));
        boundaries.push(final_mood || end_of_case);
    }
    words.push(CLAUSE_TAIL);
    boundaries.push(false);
    words.push(SOURCE);
    boundaries.push(true);

    if let Some(frame) = handler_frame {
        let text = text_framedEnclosure_parser(frame).ok_or_else(|| GlyphError::Encode {
            line: line_number,
            reason: "malformed Rust handler text frame in operation signature".into(),
        })?;
        let payload = text.encode_utf16().collect::<Vec<_>>();
        let length = u16::try_from(payload.len()).map_err(|_| GlyphError::Encode {
            line: line_number,
            reason: "Rust handler text frame exceeds the uint16 text length".into(),
        })?;
        words.push(TEXT_QUOTE);
        boundaries.push(false);
        words.push(length);
        boundaries.push(false);
        let raw_start = words.len();
        for word in payload {
            words.push(word);
            boundaries.push(false);
        }
        raw_text.push((raw_start, usize::from(length)));
        words.push(INSTRUMENTAL);
        boundaries.push(true);
    }

    words.extend(OPERATION_SIGNATURE);
    boundaries.extend([false; 2]);
    words.push(REALIS);
    boundaries.push(true);

    Ok((
        Sentence {
            words,
            boundaries,
            consumed: 0,
        },
        raw_text,
    ))
}

/// **framed-enclosure**, Pyac identifier `blit tram`: *"enclose in a frame, as
/// of a picture"*. Parse a `zi.kyit.` text frame back to its payload text.
fn text_framedEnclosure_parser(frame: &str) -> Option<String> {
    let payload = frame.strip_prefix("zi.kyit.")?.strip_suffix(".kyit.zi")?;
    Some(
        payload
            .replace("\\.kyit.zi", ".kyit.zi")
            .replace("\\\\", "\\"),
    )
}

/// Whether a sentence is the pack header rather than a record.
///
/// The header is `pyac na do hyik mwah hyif hwus li`. Its subject is `pyac`, which is
/// also a real dictionary entry, so the subject cannot identify it — the verb can.
/// The header's verb is `hyif hwus`, and no record carries that.
fn is_frontMatter_sentence(sentence: &Sentence) -> bool {
    let words = &sentence.words;
    words.first() == Some(&crate::front_matter::HEADER_SUBJECT)
        && words.windows(2).any(|pair| {
            pair == [
                crate::front_matter::VERB_FORWARD,
                crate::front_matter::VERB_TEXT,
            ]
        })
}

/// **metadata**, Pyac key `hze2t` (the profile file, `kwon/hze2t.pya`):
/// *"data about data"*. Whether a sentence is one of the two metadata records.
///
/// The subject is the two-word `lyin kwon`, optionally preceded by the `wo` quote —
/// which is written only for a key that spells grammar, and `lyin` does not.
fn is_metadata_sentence(sentence: &Sentence) -> bool {
    // The subject is at the head of the words, with or without a `wo` quote before
    // it — `wo` is emitted only for a key that spells grammar, and `lyin` is not one.
    let words = &sentence.words;
    let start = usize::from(words.first() == Some(&super::super::spelling::WORD_NOUN_CLASS));
    words.get(start..start + PROFILE_SUBJECT.len()) == Some(&PROFILE_SUBJECT[..])
}

/// **metadata**, Pyac key `hze2t` (the profile file, `kwon/hze2t.pya`):
/// *"data about data"*. Read the metadata sentence the source states.
///
/// The source carries four fields — title, revision, languages, policy — and omits
/// the three the volume derives: the TOC length, the metadata version, and the entry
/// count. So this is not `metadata_parser`, which requires all seven; it reads the
/// four and fills the derived ones from what the compiler already knows.
///
/// The revision is a two-word uint32 vector, little end first, the same layout the
/// writer produces.
fn read_metadata(words: &[u16], kind: String) -> Result<DictionaryMetadata, GlyphError> {
    let malformed = || GlyphError::Shape("the metadata record is malformed");
    // The profile subject is fixed, so `logicalSubject_endExtremity` can check it directly — the
    // same call `metadata_parser` makes. No boundary bitmap is needed for a subject
    // that cannot contain a grammar word.
    let mut cursor = logicalSubject_endExtremity(words, &PROFILE_SUBJECT)
        .map_err(|_| GlyphError::Shape("metadata: subject"))?;

    let title =
        take_textualMatter(words, &mut cursor).map_err(|_| GlyphError::Shape("metadata: title"))?;
    validityConfirmation_word(words, &mut cursor, ACCUSATIVE)
        .map_err(|_| GlyphError::Shape("metadata: title case"))?;
    let revision_words =
        take_vector(words, &mut cursor).map_err(|_| GlyphError::Shape("metadata: revision"))?;
    let revision = u32::from(revision_words.first().copied().unwrap_or(0))
        | (u32::from(revision_words.get(1).copied().unwrap_or(0)) << 16);
    validityConfirmation_word(words, &mut cursor, ESSIVE)
        .map_err(|_| GlyphError::Shape("metadata: revision case"))?;
    let language_text = take_textualMatter(words, &mut cursor)
        .map_err(|_| GlyphError::Shape("metadata: languages"))?;
    validityConfirmation_word(words, &mut cursor, SOURCE)
        .map_err(|_| GlyphError::Shape("metadata: languages case"))?;
    let normalization_policy = take_textualMatter(words, &mut cursor)
        .map_err(|_| GlyphError::Shape("metadata: policy"))?;
    validityConfirmation_word(words, &mut cursor, super::super::spelling::DESTINATION)
        .map_err(|_| GlyphError::Shape("metadata: policy case"))?;
    let version = take_textualMatter(words, &mut cursor)
        .map_err(|_| GlyphError::Shape("metadata: profile version"))?;
    validityConfirmation_word(words, &mut cursor, COMITATIVE)
        .map_err(|_| GlyphError::Shape("metadata: profile version case"))?;
    if version != PROFILE_VERSION_V8 && version != PROFILE_VERSION_V9 {
        return Err(GlyphError::Shape(
            "glyph source must declare a supported dictionary profile",
        ));
    }
    let _ = malformed;

    Ok(DictionaryMetadata {
        kind,
        title,
        revision,
        languages: language_text.split(',').map(str::to_owned).collect(),
        normalization_policy,
    })
}

/// The key a declaration introduces.
fn declaration_key(sentence: &Sentence) -> Result<Vec<u16>, GlyphError> {
    let mut cursor = 0;
    match take_note_logicalSubject(sentence, &mut cursor) {
        Ok(RecordSubject::Name(key))
            if sentence.words.get(cursor..)
                == Some(&[DICTIONARY_ENTRY[0], DICTIONARY_ENTRY[1], DECLARATIVE][..]) =>
        {
            Ok(key)
        }
        _ => Err(GlyphError::Shape(
            "an entry declaration must say `key na tlat kwon ksuh`",
        )),
    }
}

const CODELET_WIDTH: usize = 16;

#[cfg(test)]
mod operation_signature_encoder_tests {
    use super::*;

    #[test]
    fn normal_sentence_encoder_identicalEquivalent_unambiguous_signatureMark_constituentUnit() {
        for line in [
            "la tyeh gi ma tyac tu ko so nyak srim li",
            "la bluh swih tlic ksik tyac tu ko so nyak srim li",
            "la tyeh ma tyeh ka plus tu ko so zi.kyit.crates/pyac-vliw-core/src/semantics_runtime/numeric.rs::number_operator.kyit.zi yu nyak srim li",
        ] {
            let (signature_codelets, _) = encode_line(line, 1).unwrap();

            let mut buffer = [[0u32; CODELET_WIDTH]; 64];
            let count = pyac_vliw_core::text_encode::encode_sentence(line, &mut buffer)
                .expect("the ordinary sentence encoder accepts a signature clause");
            let sentence_codelets = buffer[..count]
                .iter()
                .map(|codelet| codelet.map(|word| word as u16))
                .collect::<Vec<_>>();

            assert_eq!(sentence_codelets, signature_codelets, "{line}");
        }
    }

    #[test]
    fn normal_sentence_encoder_treats_do_type_as_number_literal() {
        let line = "la do ma do ka plus tu ko so nyak srim li";
        let (signature_codelets, _) = encode_line(line, 1).unwrap();

        let mut buffer = [[0u32; CODELET_WIDTH]; 64];
        let count = pyac_vliw_core::text_encode::encode_sentence(line, &mut buffer)
            .expect("the ordinary sentence encoder parses the line");
        let sentence_codelets = buffer[..count]
            .iter()
            .map(|codelet| codelet.map(|word| word as u16))
            .collect::<Vec<_>>();

        assert_ne!(sentence_codelets, signature_codelets);
    }
}
