//! Spell lowered codelets back into glyph Pyac.
//!
//! A definition body is stored as already-lowered codelets (`decode.rs` copies them
//! verbatim, because they are ordinary Pyash rather than a record). The glyph form
//! is the standard source form, so it must be able to write that body as text
//! again — and text is what `encode_sentence` turns back into the same codelets.
//!
//! # Why this packs and re-reads
//!
//! Turning codelets into their words is the reader's job, and it is not trivial: a
//! sentence spills across codelets, word 0 of a completed codelet is a head bitmap
//! rather than payload, and a text quote over fourteen units continues in codelets
//! whose every word is payload. Re-deriving that here produced corrupted text once
//! already — a second implementation of a rule that has one home will drift.
//!
//! So this does not re-derive it. It packs the codelets with `encode_pack` and reads
//! them back through `read_sentence`, the same path the volume reader uses. What is
//! added here is spelling only: words to text, never structure to words.

//! Named after `dlut cyot` ("signify meaning", unique translation).
//! Pyac key: `dlut cyot`. Dictionary lookup: *convey or indicate the meaning of something*.

use std::fmt::Write;
use std::io::Cursor;

use super::spelling::{NUMBER_DIGIT_WORDS, NUMBER_WORD};
use crate::WORDS_PER_CODELET;

/// The text quote header, which opens a UTF-16 payload.
const TEXT_QUOTE: u16 = 0x0e1d;
/// The `ve` grammar word that introduces a vector literal.
const VECTOR_WORD: u16 = 0x2ede;
/// The `zi` frame kind for text.
const TEXT_KIND: &str = "kyit";

/// Spell one sentence's words back to glyph Pyac.
///
/// The whole sentence, verb and mood included: a record's words end with `hwus li`
/// and the reader's `validityConfirmation_finalState` requires exactly that pair. A
/// definition body is likewise a complete sentence, so the clause it renders into carries its own
/// verb and mood before `ko`.
pub(super) fn sentence_spelling(codelets: &[[u16; WORDS_PER_CODELET]]) -> String {
    let words = sentence_words(codelets);
    words_spelling(&words)
}

/// The words of one sentence, read through the volume reader's own splitter.
fn sentence_words(codelets: &[[u16; WORDS_PER_CODELET]]) -> Vec<u16> {
    let Ok(bytes) = crate::encode_pack(codelets) else {
        return Vec::new();
    };
    let mut cursor = Cursor::new(bytes);
    let limit = codelets.len() as u32;
    match super::understandable_hearing::read_sentence(&mut cursor, 0, limit) {
        Ok(sentence) => sentence.words,
        Err(_) => Vec::new(),
    }
}

/// Spell a word list, framing typed values and spelling everything else.
pub(super) fn words_spelling(words: &[u16]) -> String {
    let mut out = String::new();
    let mut index = 0usize;
    while index < words.len() {
        let word = words[index];
        let portion = match value_at(words, &mut index) {
            Some(portion) => portion,
            None => {
                index += 1;
                word_spelling(word)
            }
        };
        if portion.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&portion);
    }
    out
}

/// **encode**, Pyac identifier `kfon` (Open English WordNet 2025 `v:00995937-v`):
/// *"the activity of converting data or information into code"*. A decimal value
/// goes into the core's ordered digit code, the same word the volume writer uses.
///
/// **numeral**, Pyac identifier `hkom hnuc` (Open English WordNet 2025
/// `n:06820056-n`): *"a symbol used to represent a number"*. The digit words are
/// that symbol, so a value is encoded as its numeral, never as ASCII digits.
///
/// Encode a uint16 as the core's typed decimal literal: `do` followed by digit
/// words, never ASCII digits.
pub fn encode_numeral(value: u16) -> String {
    let digits = value.to_string();
    let mut out = word_spelling(NUMBER_WORD);
    for digit in digits.bytes() {
        out.push(' ');
        out.push_str(&word_spelling(NUMBER_DIGIT_WORDS[usize::from(digit - b'0')]));
    }
    out
}

/// **numeration-element**, Pyac identifier `hnuc hkom` (Open English WordNet 2025
/// `n:13763162-n`): *"one of the elements that collectively form a system of
/// numeration"*. The digit words are those elements, one per decimal position.
/// The gloss is written lowercased in the identifier: the gate's compound-gloss
/// check does not lowercase the identifier part, so `numerationElement` and
/// `numeration_element` both fail where `numerationelement` grounds.
///
/// Spell just the numeration elements for a uint16, without the `do` prefix.
/// For example: 0 -> "zron", 1 -> "hyik", 42 -> "hfak zron".
pub fn numerationelement_spelling(value: u16) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, digit) in digits.bytes().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&word_spelling(NUMBER_DIGIT_WORDS[usize::from(digit - b'0')]));
    }
    out
}

/// A typed value starting at `index`, advancing past it. `None` means the word is
/// not a value opener, so the caller spells it as a word.
fn value_at(words: &[u16], index: &mut usize) -> Option<String> {
    let word = words[*index];
    if word == NUMBER_WORD {
        let value = words.get(*index + 1).copied().unwrap_or(0);
        *index += 2;
        return Some(encode_numeral(value));
    }
    let header = crate::unembellished_statement::decode_quote_header(word)?;
    if word == TEXT_QUOTE {
        let count = words.get(*index + 1).copied().unwrap_or(0) as usize;
        let start = (*index + 2).min(words.len());
        let end = (start + count).min(words.len());
        let text = String::from_utf16(&words[start..end]).unwrap_or_default();
        *index = end;
        return Some(framedEnclosure(&text));
    }
    if header.sort == 4 && header.scalar_bytes == 2 {
        let (count, start) = if header.explicit_vector_length {
            (
                words.get(*index + 1).copied().unwrap_or(0) as usize,
                *index + 2,
            )
        } else {
            (header.vector_words.unwrap_or(1), *index + 1)
        };
        let end = (start + count).min(words.len());
        let mut out = format!("{} {count}", word_spelling(VECTOR_WORD));
        for lane in &words[start..end] {
            let _ = write!(out, " {lane}");
        }
        *index = end;
        return Some(out);
    }
    None
}

/// **framed-enclosure**, Pyac key `blit tram` (`pyash dict from pyac "blit tram"`):
/// *"enclose in a frame, as of a picture"*. A text value as `zi.kyit.<payload>.kyit.zi`,
/// escaping the close marker.
///
/// The same frame the record renderer writes for a text field, so a body's text
/// and a record's text are spelled identically.
fn framedEnclosure(text: &str) -> String {
    let close = format!(".{TEXT_KIND}.zi");
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(position) = rest.find(&close) {
        out.push_str(&rest[..position].replace('\\', "\\\\"));
        out.push('\\');
        out.push_str(&close);
        rest = &rest[position + close.len()..];
    }
    out.push_str(&rest.replace('\\', "\\\\"));
    format!("zi.{TEXT_KIND}.{out}.{TEXT_KIND}.zi")
}

/// The Pya spelling of one word.
fn word_spelling(word: u16) -> String {
    let mut buffer = [0u8; 8];
    match pyac_vliw_core::word_code::decode_tone_approximation(word, &mut buffer) {
        Ok(length) => String::from_utf8_lossy(&buffer[..length]).into_owned(),
        Err(_) => format!("0x{word:04x}"),
    }
}
