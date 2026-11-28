//! Spell lowered codelets back into glyph Pyac.
//!
//! A definition body is stored as already-lowered codelets (`decode.rs` copies them
//! verbatim, because they are ordinary Pyash rather than a `gi`-subject record).
//! The glyph form is the standard source form, so it must be able to write that
//! body as text again — and text is what `encode_sentence` turns back into the
//! same codelets.
//!
//! # What is not a word
//!
//! A codelet's first word is the head bitmap, not payload: bit 0 marks the last
//! codelet of a sentence and bits 1..15 mark phrase-closing slots. A speller that
//! walked all sixteen words would emit the bitmap as a word. The payload is words
//! 1..=15 of an indexed codelet.
//!
//! A text quote longer than fourteen UTF-16 units spills into continuation
//! codelets whose every word is payload, word 0 included. So the walk tracks when a
//! raw region is open instead of assuming every codelet is indexed.

use std::fmt::Write;

use crate::WORDS_PER_CODELET;

/// The text quote header, which opens a UTF-16 payload.
const TEXT_QUOTE: u16 = 0x0e1d;
/// The `ve` grammar word that introduces a vector literal.
const VECTOR_WORD: u16 = 0x2ede;
/// The `do` width word, which introduces a decimal number.
const NUMBER_WORD: u16 = 0x327e;
/// The `zi` frame kind for text.
const TEXT_KIND: &str = "kyit";

/// The payload words of a codelet run, with raw text regions unspilled.
///
/// `encode_message` packs one sentence into codelets whose words 1..=15 are
/// payload, and spills text longer than fourteen units into codelets whose sixteen
/// words are all payload. Reading the shape back needs both rules.
fn payload_words(codelets: &[[u16; WORDS_PER_CODELET]]) -> Vec<u16> {
    let mut words = Vec::new();
    let mut raw_remaining = 0usize;
    for codelet in codelets {
        if raw_remaining > 0 {
            let take = raw_remaining.min(WORDS_PER_CODELET);
            words.extend_from_slice(&codelet[..take]);
            raw_remaining -= take;
            continue;
        }
        words.extend_from_slice(&codelet[1..]);
        // A text quote is followed by its unit count; over fourteen units the run
        // continues in raw codelets whose words are all payload.
        let mut index = 0usize;
        while index + 1 < codelet.len() {
            if codelet[1 + index] == TEXT_QUOTE {
                let count = codelet.get(2 + index).copied().unwrap_or(0) as usize;
                if count > 14 {
                    raw_remaining = count.saturating_sub(WORDS_PER_CODELET - 1);
                }
                index += 1 + count.min(WORDS_PER_CODELET - 1);
                continue;
            }
            index += 1;
        }
    }
    words
}

/// Spell one sentence's payload back to glyph Pyac.
///
/// The caller supplies the surrounding structure: a definition body is bracketed
/// by `la` and `ko` in the record, so this writes only the body's own words.
pub(super) fn spell_sentence(codelets: &[[u16; WORDS_PER_CODELET]]) -> String {
    let words = payload_words(codelets);
    let mut out = String::new();
    let mut index = 0usize;
    while index < words.len() {
        let word = words[index];
        if word == 0 {
            index += 1;
            continue;
        }
        if let Some(portion) = value_at(&words, &mut index) {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&portion);
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&spell(word));
        index += 1;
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
        return Some(format!("{} {value}", spell(NUMBER_WORD)));
    }
    let header = crate::literal::decode_quote_header(word)?;
    if word == TEXT_QUOTE {
        let count = words.get(*index + 1).copied().unwrap_or(0) as usize;
        let start = (*index + 2).min(words.len());
        let end = (start + count).min(words.len());
        let text = String::from_utf16(&words[start..end]).unwrap_or_default();
        *index = end;
        return Some(frame(&text));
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
        let mut out = format!("{} {count}", spell(VECTOR_WORD));
        for lane in &words[start..end] {
            let _ = write!(out, " {lane}");
        }
        *index = end;
        return Some(out);
    }
    None
}

/// A text value as `zi.kyit.<payload>.kyit.zi`, escaping the close marker.
///
/// The same frame the record renderer writes for a text field, so a body's text
/// and a record's text are spelled identically.
fn frame(text: &str) -> String {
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
fn spell(word: u16) -> String {
    let mut buffer = [0u8; 8];
    match pyac_vliw_core::word_code::decode(word, &mut buffer) {
        Ok(length) => String::from_utf8_lossy(&buffer[..length]).into_owned(),
        Err(_) => format!("0x{word:04x}"),
    }
}
