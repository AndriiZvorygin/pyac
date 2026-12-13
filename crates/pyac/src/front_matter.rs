//! The pack header: one Pyac sentence at the front of every `.pyac` file.
//!
//! **`.pyac` is a written document.** It is stored as uint16 codelets, which is
//! storage, not medium — a `.docx` is a written document though it is not ASCII.
//! So the thing at the front of the file is written matter, and it says what the
//! file is in the language itself rather than in a struct.
//!
//! ```text
//! pyac na do hyik mwah hyif hwus li
//! ```
//!
//! - `pyac` — the subject: the language (`0xE904`).
//! - `do hyik` — the version, one, as a decimal literal.
//! - `mwah` — comitative: the version comes with the language.
//! - `hyif hwus` — the verb: *is front matter*.
//! - `li` — realis, which closes the sentence.
//!
//! # It is exactly one codelet, and that is load-bearing
//!
//! `HEADER_BYTES` is 32 and a codelet is 32, so `pack[HEADER_BYTES..]` is the first
//! payload codelet. The GPU path relies on that: `cuda.rs` borrows the payload and
//! casts it to codelets with `bytemuck`, with no sentence decode. A header that
//! spilled to two codelets would silently point `HEADER_BYTES` into the middle of
//! the header, so the one-codelet property is asserted in the writer and checked in
//! the reader.
//!
//! # What the old struct said that this does not
//!
//! The 32-byte header carried nine fields. Eight were constants or arithmetic:
//! `word_bits` and `words_per_codelet` follow from the version, `header_bytes` was
//! its own size, `codelet_bytes` is sixteen words of two bytes, `count` is
//! `(len - 32) / 32`, `total_bytes` is the file length, and `reserved` was always
//! zero and validated to be zero. Only the magic and the version carried
//! information, and this states both.
//!
//! The codelet count now falls out of the file length, which means a truncated pack
//! is **detectable**: today both `count` and `total_bytes` can lie consistently and
//! the header check passes.

//! Named after `hyif hwus` ("front matter", unique translation).
//! Pyac key: `hyif hwus`. Dictionary lookup: *written matter preceding the main text of a book*.

use crate::{HEADER_BYTES, PyacError, WORDS_PER_CODELET, computerDataRecord_u16, read_u16};

/// The header sentence's subject, `pyac` (`0xE904`, "language").
pub const HEADER_SUBJECT: u16 = 0xe904;
/// Nominative case (`na`), which closes the subject.
const NOMINATIVE: u16 = 0x24de;
/// The number quote header, which opens a decimal literal.
///
/// The width is **in the header**, not a separate word: `0x881d` decodes as sort 4
/// (unsigned), scalar thickness 1 (two bytes), vector thickness 0 (one word). The
/// `do` that introduces the literal in source is what selects this header, and it
/// does not appear in the codelet — so `do hyik` is exactly `881d 0001`.
const NUMBER_QUOTE: u16 = 0x881d;
/// Comitative case (`mwah`), "with".
const COMITATIVE: u16 = 0x490f;
/// The verb's first word, `hyif` ("forward").
pub const VERB_FORWARD: u16 = 0xc818;
/// The verb's second word, `hwus` ("text").
pub const VERB_TEXT: u16 = 0x8a28;
/// Realis mood (`li`).
pub const REALIS: u16 = 0x217e;

/// Where the version sits in the codelet: `pyac na quote <version> mwah …`.
///
/// Slot 0 is the head, so this is the fourth payload word.
const VERSION_SLOT: usize = 4;

/// Build the header codelet for `version`.
///
/// The layout is the one `encode_sentence` produces for
/// `pyac na do hyik mwah hyif hwus li`, proved equal in the tests below rather than
/// restated from memory.
pub fn frontMatter_constituentUnit(version: u16) -> Result<[u16; WORDS_PER_CODELET], PyacError> {
    let mut codelet = [0u16; WORDS_PER_CODELET];
    let words = [
        HEADER_SUBJECT,
        NOMINATIVE,
        NUMBER_QUOTE,
        version,
        COMITATIVE,
        VERB_FORWARD,
        VERB_TEXT,
        REALIS,
    ];
    codelet[1..=words.len()].copy_from_slice(&words);
    // Slot `i` is a boundary when its bit equals bit 0, and bit 0 marks completion.
    // The boundaries are the case words and the closing mood.
    let mut head = 1u16;
    for (offset, word) in words.iter().enumerate() {
        if matches!(*word, NOMINATIVE | COMITATIVE | REALIS) {
            head |= 1 << (offset + 1);
        }
    }
    codelet[0] = head;
    Ok(codelet)
}

/// Read the version from a header codelet, validating its complete canonical form.
pub fn read_frontMatter(codelet: &[u16; WORDS_PER_CODELET]) -> Result<u16, PyacError> {
    let version = codelet[VERSION_SLOT];
    if *codelet != frontMatter_constituentUnit(version)? {
        return Err(PyacError::InvalidHeader);
    }
    Ok(version)
}

/// Whether `bytes` begin with a header this reader accepts.
pub fn validityConfirmation(bytes: &[u8]) -> Result<u16, PyacError> {
    if bytes.len() < HEADER_BYTES {
        return Err(PyacError::TruncatedPack);
    }
    let codelet: [u16; WORDS_PER_CODELET] = std::array::from_fn(|word| read_u16(bytes, word * 2));
    read_frontMatter(&codelet)
}

/// **text-body**, Pyac identifier `hwus` (Open English WordNet 2025
/// `n:06400222-n`): *"the main body of a written work (as distinct from
/// illustrations or footnotes etc)"*. The computer address where a validated
/// pack's text-body begins: the pack is a written document whose `hyif hwus`
/// front-matter header is one codelet, so the text-body starts at `HEADER_BYTES`.
///
/// **computer-address**, Pyac key `kyut hdiis` (Open English WordNet 2025
/// `n:06367922-n`): *"(computer science) the code that identifies where a piece
/// of information is stored"*.
///
/// A constant, because the header is one codelet. Stated as a function so a future
/// variable-length header has one place to change rather than every pointer.
pub const fn textBody_computerAddress() -> usize {
    HEADER_BYTES
}

/// **computer-data-record**, Pyac key `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Copy the header codelet into
/// the front of `bytes`.
pub fn computerDataRecord(bytes: &mut [u8], version: u16) -> Result<(), PyacError> {
    let codelet = frontMatter_constituentUnit(version)?;
    for (word, value) in codelet.iter().enumerate() {
        computerDataRecord_u16(bytes, word * 2, *value);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hand-built layout is the one the parser produces. If these disagree, the
    /// writer is wrong — this is the check that keeps the two from drifting.
    #[test]
    fn the_hand_built_frontMatter_is_what_the_parser_produces() {
        use pyac_vliw_core::text_encode::encode_sentence;
        let mut codelets = [[0u32; WORDS_PER_CODELET]; 4];
        let count = encode_sentence("pyac na do hyik mwah hyif hwus li", &mut codelets)
            .expect("the header sentence parses");
        assert_eq!(count, 1, "the header must be exactly one codelet");
        let parsed: [u16; WORDS_PER_CODELET] = codelets[0].map(|word| word as u16);
        assert_eq!(
            frontMatter_constituentUnit(1).expect("header builds"),
            parsed,
            "hand-built header differs from the parsed sentence"
        );
    }

    #[test]
    fn the_frontMatter_is_unitOne_constituentUnit_and_names_the_language() {
        let codelet = frontMatter_constituentUnit(1).expect("header builds");
        assert_eq!(codelet[1], HEADER_SUBJECT, "pyac");
        assert_eq!(codelet[VERSION_SLOT], 1, "version one");
        assert_eq!(codelet[6], VERB_FORWARD, "hyif");
        assert_eq!(codelet[7], VERB_TEXT, "hwus");
        assert_eq!(codelet[8], REALIS, "li closes it");
        assert_eq!(codelet[0] & 1, 1, "completion bit");
    }

    #[test]
    fn a_frontMatter_round_trips_through_byte() {
        let mut bytes = [0u8; HEADER_BYTES];
        computerDataRecord(&mut bytes, 1).expect("writes");
        assert_eq!(validityConfirmation(&bytes).expect("validates"), 1);
    }

    #[test]
    fn a_foreign_frontMatter_is_rejected() {
        let mut bytes = [0u8; HEADER_BYTES];
        computerDataRecord(&mut bytes, 1).expect("writes");
        // Corrupt the subject word (slot 1), not the version — a wrong version is a
        // different failure and has its own meaning.
        bytes[2] ^= 0xff;
        assert!(
            validityConfirmation(&bytes).is_err(),
            "the subject word must match"
        );
    }

    #[test]
    fn frontMatter_boundary_bits_and_padding_are_validated() {
        for slot in [0, 9, 15] {
            let mut codelet = frontMatter_constituentUnit(1).expect("header builds");
            codelet[slot] ^= 1;
            assert!(
                read_frontMatter(&codelet).is_err(),
                "slot {slot} must be canonical"
            );
        }
    }

    #[test]
    fn the_textBody_computerAddress_is_unitOne_constituentUnit() {
        assert_eq!(textBody_computerAddress(), crate::CODELET_BYTES);
        assert_eq!(textBody_computerAddress(), HEADER_BYTES);
    }
}
