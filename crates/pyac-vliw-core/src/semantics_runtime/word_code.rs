//! PyAC word codec: the glyph spelling of one HNUC word.
//!
//! A PyAC word is a 16-bit identity packed from its glyphs: a sort, a first
//! consonant, an optional second, a vowel, a tone, and a final consonant. The
//! packing is positional and fixed, so spelling and identity are one function
//! and its inverse — nothing is looked up.
//!
//! Ported from `program/library/vliw/word_code.mjs`; the two must agree, and a
//! differential test pins that.

/// Which structural class a spelling belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordClass {
    /// Four or five glyphs starting with `h`.
    LongRoot,
    /// Four glyphs, not starting with `h`.
    ShortRoot,
    /// Four glyphs ending in `h`.
    LongGrammar,
    /// Two or three glyphs.
    ShortGrammar,
}

/// Why a spelling or identity was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordError {
    /// Not one of the four glyph shapes.
    UnsupportedShape,
    /// A glyph is not in the table for its position.
    UnsupportedGlyph,
    /// The packed value belongs to no word class.
    UnsupportedIdentity,
    /// A spelling must be 2 to 5 ASCII glyphs.
    UnsupportedLength,
}

const CONSONANT_ONE: [(u8, u8); 23] = [
    (b'm', 1),
    (b'k', 2),
    (b'y', 3),
    (b'p', 4),
    (b'w', 5),
    (b'n', 6),
    (b's', 9),
    (b't', 10),
    (b'l', 11),
    (b'f', 12),
    (b'c', 13),
    (b'r', 14),
    (b'b', 17),
    (b'g', 18),
    (b'd', 19),
    (b'z', 20),
    (b'j', 21),
    (b'v', 22),
    (b'q', 25),
    (b'x', 26),
    (b'4', 27),
    (b'8', 28),
    (b'Q', 29),
];

const VOWEL: [(u8, u8); 8] = [
    (b'i', 0),
    (b'a', 1),
    (b'u', 2),
    (b'e', 3),
    (b'o', 4),
    (b'6', 5),
    (b'1', 6),
    (b'3', 7),
];

const TONE: [(u8, u8); 4] = [(b'E', 0), (b'M', 1), (b'7', 2), (b'2', 3)];

const CONSONANT_THREE: [(u8, u8); 14] = [
    (b'm', 0),
    (b'k', 1),
    (b'p', 2),
    (b'n', 3),
    (b's', 4),
    (b't', 5),
    (b'f', 6),
    (b'c', 7),
    (b'z', 4),
    (b'g', 1),
    (b'v', 6),
    (b'b', 2),
    (b'd', 5),
    (b'j', 7),
];

const CONSONANT_THREE_CANONICAL: [u8; 8] = [b'm', b'k', b'p', b'n', b's', b't', b'f', b'c'];

const CONSONANT_TWO_VOCAL: [u8; 8] = [b'y', b'w', b'z', b'l', b'v', b'j', b'r', b'x'];
const CONSONANT_TWO_ASPIRATE: [u8; 8] = [b'y', b'w', b's', b'l', b'f', b'c', b'r', b'x'];

/// Maximum UTF-8 byte count of an IPA word returned by [`decode_ipa`].
pub const MAX_IPA_BYTES: usize = 15;

fn table_lookup(table: &[(u8, u8)], glyph: u8) -> Option<u8> {
    table
        .iter()
        .find(|(key, _)| *key == glyph)
        .map(|(_, value)| *value)
}

fn table_inverse(table: &[(u8, u8)], code: u8) -> Option<u8> {
    table
        .iter()
        .find(|(_, value)| *value == code)
        .map(|(key, _)| *key)
}

/// Classify a spelling by its glyph shape.
///
/// Order matters and mirrors the C (`code_ACC_type`): a 4-glyph word ending in
/// `h` is long grammar, one *starting* with `h` is a short root, and any other
/// 4-glyph word is a long root. A 5-glyph word starting with `h` is a short
/// root; ending in `h` is long grammar; otherwise long root.
pub fn classify(word: &[u8]) -> Result<WordClass, WordError> {
    match word {
        [_, _] | [_, _, _] => Ok(WordClass::ShortGrammar),
        [_, _, _, b'h'] => Ok(WordClass::LongGrammar),
        [b'h', _, _, _] => Ok(WordClass::ShortRoot),
        [_, _, _, _] => Ok(WordClass::LongRoot),
        [b'h', _, _, _, _] => Ok(WordClass::ShortRoot),
        [_, _, _, _, b'h'] => Ok(WordClass::LongGrammar),
        [_, _, _, _, _] => Ok(WordClass::LongRoot),
        _ => Err(WordError::UnsupportedShape),
    }
}

fn is_vocal(first: u8) -> bool {
    matches!(first, b'b' | b'g' | b'd')
}

/// Classify an identity by its class bits, without spelling it.
///
/// The sort bits alone are not enough: a short root and a long root both have
/// sort zero, because a short root's leading `h` occupies the first-consonant
/// field with the code for "none". So this spells the identity and classifies
/// the result, which is exactly what [`decode`] and [`classify`] already
/// guarantee — and both are pinned against the reference codec over the whole
/// vocabulary.
pub fn classify_identity(value: u16) -> Option<WordClass> {
    let mut buffer = [0u8; 6];
    let length = decode(value, &mut buffer).ok()?;
    classify(&buffer[..length]).ok()
}

/// Return the first legal root identity in ascending packed HNUC order.
///
/// This order is the deterministic sequence of roots derived from the codec;
/// it does not depend on dictionary contents or a generated side table. A
/// caller can use [`next_legal_root`] as the sequence-successor operation when
/// it needs another source-level name.
pub fn first_legal_root() -> Option<u16> {
    find_legal_root(0)
}

/// Return the next legal root identity after `after` in the codec-defined
/// packed HNUC sequence.
///
/// Grammar words and unused identities are skipped. The sequence ends at the
/// largest legal root identity and does not wrap, so callers cannot silently
/// reuse an earlier name after exhaustion. This is an algorithmic successor
/// lookup, not a dictionary lookup or a phoneme-guessing rule.
pub fn next_legal_root(after: u16) -> Option<u16> {
    find_legal_root(u32::from(after) + 1)
}

/// Return the next legal root after `after` that is not already in `occupied`.
///
/// This is the collision-aware step for generated source names. The caller
/// supplies names used in the current scope; the search still follows only
/// the codec-defined legal-root sequence and reports exhaustion without
/// wrapping.
pub fn next_unassigned_legal_root(after: u16, occupied: &[u16]) -> Option<u16> {
    let mut candidate = next_legal_root(after)?;
    while occupied.contains(&candidate) {
        candidate = next_legal_root(candidate)?;
    }
    Some(candidate)
}

fn find_legal_root(mut candidate: u32) -> Option<u16> {
    while candidate <= u32::from(u16::MAX) {
        let identity = candidate as u16;
        if matches!(
            classify_identity(identity),
            Some(WordClass::LongRoot | WordClass::ShortRoot)
        ) {
            return Some(identity);
        }
        candidate += 1;
    }
    None
}

/// Pack a spelling into its 16-bit identity.
pub fn encode(word: &str) -> Result<u16, WordError> {
    let input = word.as_bytes();
    if !(2..=5).contains(&input.len()) || !input.is_ascii() {
        return Err(WordError::UnsupportedLength);
    }
    // Glyph Pyac's default tone spelling uses `u`/`i` where the historical
    // compact spelling used `2`/`7`. These aliases are meaningful only in the
    // positional tone field; the same letters remain vowels everywhere else.
    let mut normalized = [0u8; 5];
    normalized[..input.len()].copy_from_slice(input);
    let tone_index = match input.len() {
        3 => Some(2),
        5 => Some(3),
        _ => None,
    };
    if let Some(index) = tone_index {
        normalized[index] = match normalized[index] {
            b'u' => b'2',
            b'i' => b'7',
            glyph => glyph,
        };
    }
    let bytes = &normalized[..input.len()];
    let class = classify(bytes)?;
    let mut value: u32 = match class {
        WordClass::ShortGrammar => 0x1e,
        WordClass::LongGrammar => 0x7,
        _ => 0,
    };

    let first = bytes[0];
    let (vowel, tone, second, third): (u8, u8, Option<u8>, Option<u8>) = match (bytes.len(), class)
    {
        (2, _) => (bytes[1], b'M', None, None),
        (3, _) => (bytes[1], bytes[2], None, None),
        (5, WordClass::ShortRoot) => (bytes[2], bytes[3], Some(bytes[1]), Some(bytes[4])),
        (5, _) => (bytes[2], bytes[3], Some(bytes[1]), Some(bytes[4])),
        (4, WordClass::ShortRoot) => (bytes[2], b'M', Some(bytes[1]), Some(bytes[3])),
        (4, _) => (bytes[2], b'M', Some(bytes[1]), Some(bytes[3])),
        _ => return Err(WordError::UnsupportedShape),
    };

    // First consonant: shifted by class.
    if first != b'\0' && class != WordClass::ShortRoot {
        let code =
            u32::from(table_lookup(&CONSONANT_ONE, first).ok_or(WordError::UnsupportedGlyph)?);
        value |= match class {
            WordClass::LongRoot => code,
            WordClass::LongGrammar => code << 3,
            _ => code << 5,
        };
    }
    // Second consonant.
    if let Some(glyph) = second {
        if class == WordClass::ShortRoot {
            let code =
                u32::from(table_lookup(&CONSONANT_ONE, glyph).ok_or(WordError::UnsupportedGlyph)?);
            value |= code << 3;
        } else if class != WordClass::ShortGrammar {
            let code = if is_vocal(first) {
                CONSONANT_TWO_VOCAL
                    .iter()
                    .position(|candidate| *candidate == glyph)
            } else {
                CONSONANT_TWO_ASPIRATE
                    .iter()
                    .position(|candidate| *candidate == glyph)
            }
            .ok_or(WordError::UnsupportedGlyph)? as u32;
            value |= match class {
                WordClass::LongRoot => code << 5,
                _ => code << 8,
            };
        }
    }
    // Vowel.
    let vowel_code = u32::from(table_lookup(&VOWEL, vowel).ok_or(WordError::UnsupportedGlyph)?);
    value |= match class {
        WordClass::LongRoot | WordClass::ShortRoot => vowel_code << 8,
        WordClass::LongGrammar => vowel_code << 11,
        WordClass::ShortGrammar => vowel_code << 10,
    };
    // Tone.
    let tone_code = u32::from(table_lookup(&TONE, tone).ok_or(WordError::UnsupportedGlyph)?);
    value |= match class {
        WordClass::LongRoot | WordClass::ShortRoot => tone_code << 11,
        WordClass::LongGrammar => tone_code << 14,
        WordClass::ShortGrammar => tone_code << 13,
    };
    // Final consonant.
    if let Some(glyph) = third {
        if class != WordClass::LongGrammar && class != WordClass::ShortGrammar {
            let code = u32::from(
                table_lookup(&CONSONANT_THREE, glyph).ok_or(WordError::UnsupportedGlyph)?,
            );
            value |= code << 13;
        }
    }
    Ok(value as u16)
}

/// Spell a 16-bit identity back into its glyphs.
///
/// This is the same bit layout read backwards, not a table: the class bits
/// select the shape, then each field is shifted out and mapped through the same
/// glyph tables `encode` uses.
pub fn decode(value: u16, out: &mut [u8]) -> Result<usize, WordError> {
    if out.len() < 5 {
        return Err(WordError::UnsupportedLength);
    }
    if value == 0 {
        return Ok(0);
    }
    let mut len = 0usize;

    let short_sort = value & 0x7;
    let long_sort = value & 0x1f;

    if short_sort == 0 {
        // long root: h C V T c
        let first = table_inverse(&CONSONANT_ONE, ((value >> 3) & 0x1f) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let vowel = table_inverse(&VOWEL, ((value >> 8) & 0x7) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let tone = ((value >> 11) & 0x3) as u8;
        let third = *CONSONANT_THREE_CANONICAL
            .get(((value >> 13) & 0x7) as usize)
            .ok_or(WordError::UnsupportedIdentity)?;
        out[len] = b'h';
        len += 1;
        out[len] = first;
        len += 1;
        out[len] = vowel;
        len += 1;
        len = push_tone(out, len, tone);
        out[len] = third;
        len += 1;
        return Ok(len);
    }
    if short_sort == 7 {
        // long grammar: C C V T h
        let first = table_inverse(&CONSONANT_ONE, ((value >> 3) & 0x1f) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let second_table = if is_vocal(first) {
            &CONSONANT_TWO_VOCAL
        } else {
            &CONSONANT_TWO_ASPIRATE
        };
        let second = *second_table
            .get(((value >> 8) & 0x7) as usize)
            .ok_or(WordError::UnsupportedIdentity)?;
        let vowel = table_inverse(&VOWEL, ((value >> 11) & 0x7) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        out[len] = first;
        len += 1;
        out[len] = second;
        len += 1;
        out[len] = vowel;
        len += 1;
        len = push_tone(out, len, ((value >> 14) & 0x3) as u8);
        out[len] = b'h';
        len += 1;
        return Ok(len);
    }
    if long_sort == 0x1e {
        // short grammar: C V T
        let first = table_inverse(&CONSONANT_ONE, ((value >> 5) & 0x1f) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let vowel = table_inverse(&VOWEL, ((value >> 10) & 0x7) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        out[len] = first;
        len += 1;
        out[len] = vowel;
        len += 1;
        len = push_tone(out, len, ((value >> 13) & 0x3) as u8);
        return Ok(len);
    }
    if value > 0x800 {
        // short root: C C V T c
        let first = table_inverse(&CONSONANT_ONE, (value & 0x1f) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let second_table = if is_vocal(first) {
            &CONSONANT_TWO_VOCAL
        } else {
            &CONSONANT_TWO_ASPIRATE
        };
        let second = *second_table
            .get(((value >> 5) & 0x7) as usize)
            .ok_or(WordError::UnsupportedIdentity)?;
        let vowel = table_inverse(&VOWEL, ((value >> 8) & 0x7) as u8)
            .ok_or(WordError::UnsupportedIdentity)?;
        let third = *CONSONANT_THREE_CANONICAL
            .get(((value >> 13) & 0x7) as usize)
            .ok_or(WordError::UnsupportedIdentity)?;
        out[len] = first;
        len += 1;
        out[len] = second;
        len += 1;
        out[len] = vowel;
        len += 1;
        len = push_tone(out, len, ((value >> 11) & 0x3) as u8);
        out[len] = third;
        len += 1;
        return Ok(len);
    }
    Err(WordError::UnsupportedIdentity)
}

/// Decode a 16-bit word identity directly to its IPA transcription.
///
/// The output is raw IPA text without surrounding `/…/`. ASCII spelling is
/// decoded first, then each phonemic glyph is transliterated. The position
/// fields in the HNUC are still the authority for which glyphs are valid; this
/// does not search the dictionary. The output buffer must hold the UTF-8 bytes
/// of the result; [`MAX_IPA_BYTES`] is sufficient for every word. Reserved
/// glyphs without a phonemic value return
/// [`WordError::UnsupportedGlyph`].
pub fn decode_ipa(value: u16, out: &mut [u8]) -> Result<usize, WordError> {
    let mut spelling = [0u8; 5];
    let length = decode(value, &mut spelling)?;
    let mut written = 0usize;

    for &glyph in &spelling[..length] {
        let phoneme = ipa_glyph(glyph).ok_or(WordError::UnsupportedGlyph)?;
        let bytes = phoneme.as_bytes();
        let end = written
            .checked_add(bytes.len())
            .filter(|end| *end <= out.len())
            .ok_or(WordError::UnsupportedLength)?;
        out[written..end].copy_from_slice(bytes);
        written = end;
    }

    Ok(written)
}

/// Parse raw IPA for one word and encode it as the same 16-bit identity.
///
/// Input is the exact, undecorated output form of [`decode_ipa`], without `/…/`
/// delimiters. The parser maps phonemes to ASCII glyphs and then uses the
/// ordinary positional word codec. It rejects any sequence whose encode/decode
/// cycle would change the IPA, so noncanonical final-consonant aliases are not
/// silently accepted.
pub fn encode_ipa(ipa: &str) -> Result<u16, WordError> {
    let mut spelling = [0u8; 5];
    let mut glyph_count = 0usize;
    let mut cursor = 0usize;

    while cursor < ipa.len() {
        let remaining = &ipa[cursor..];
        let (phoneme, glyph) = IPA_GLYPHS
            .iter()
            .find(|(phoneme, _)| remaining.starts_with(phoneme))
            .ok_or(WordError::UnsupportedGlyph)?;
        if glyph_count == spelling.len() {
            return Err(WordError::UnsupportedLength);
        }
        spelling[glyph_count] = *glyph;
        glyph_count += 1;
        cursor += phoneme.len();
    }

    if !(2..=5).contains(&glyph_count) {
        return Err(WordError::UnsupportedLength);
    }
    let spelling =
        core::str::from_utf8(&spelling[..glyph_count]).map_err(|_| WordError::UnsupportedGlyph)?;
    let identity = encode(spelling)?;

    let mut round_trip = [0u8; MAX_IPA_BYTES];
    let round_trip_len = decode_ipa(identity, &mut round_trip)?;
    if &round_trip[..round_trip_len] != ipa.as_bytes() {
        return Err(WordError::UnsupportedGlyph);
    }
    Ok(identity)
}

/// Decode a 16-bit word identity to the ASCII reading aid for its tone marks.
///
/// This is the default glyph Pyac spelling: low tone `2` becomes `u` and high
/// tone `7` becomes `i`. For example, `tyo2t` becomes `tyout` and `tyo7t`
/// becomes `tyoit`. It is an approximation for reading aloud, not IPA. The
/// older `2`/`7` forms remain accepted by [`encode`]. The output buffer must
/// hold the result.
pub fn decode_tone_approximation(value: u16, out: &mut [u8]) -> Result<usize, WordError> {
    let mut spelling = [0u8; 5];
    let length = decode(value, &mut spelling)?;
    if length > out.len() {
        return Err(WordError::UnsupportedLength);
    }

    for (destination, glyph) in out.iter_mut().zip(&spelling[..length]) {
        *destination = match glyph {
            b'2' => b'u',
            b'7' => b'i',
            glyph => *glyph,
        };
    }
    Ok(length)
}

/// Parse the default glyph Pyac tone spelling and encode its 16-bit identity.
///
/// The approximation differs from canonical ASCII only in the tone slot:
/// `u` means low tone and `i` means high tone. It is accepted only when the
/// ordinary codec followed by [`decode_tone_approximation`] reproduces the
/// input exactly. [`encode`] also accepts this spelling directly.
pub fn encode_tone_approximation(reading: &str) -> Result<u16, WordError> {
    let bytes = reading.as_bytes();
    if !(2..=5).contains(&bytes.len()) || !bytes.is_ascii() {
        return Err(WordError::UnsupportedLength);
    }

    let mut spelling = [0u8; 5];
    spelling[..bytes.len()].copy_from_slice(bytes);
    let tone_index = match bytes.len() {
        3 => Some(2),
        5 => Some(3),
        _ => None,
    };
    if let Some(index) = tone_index {
        spelling[index] = match spelling[index] {
            b'u' => b'2',
            b'i' => b'7',
            glyph => glyph,
        };
    }

    let canonical =
        core::str::from_utf8(&spelling[..bytes.len()]).map_err(|_| WordError::UnsupportedGlyph)?;
    let identity = encode(canonical)?;
    let mut round_trip = [0u8; 5];
    let round_trip_len = decode_tone_approximation(identity, &mut round_trip)?;
    if &round_trip[..round_trip_len] != bytes {
        return Err(WordError::UnsupportedGlyph);
    }
    Ok(identity)
}

/// ASCII glyph and its one-to-one IPA rendering. `1` and `3` are vowel-field
/// symbols; `4` and `8` are click consonants in the current HNUC table. Longer
/// forms come first so `e̞` and `o̞` are parsed as single glyphs.
const IPA_GLYPHS: &[(&str, u8)] = &[
    ("e̞", b'e'),
    ("o̞", b'o'),
    ("ä", b'a'),
    ("b", b'b'),
    ("ʃ", b'c'),
    ("d", b'd'),
    ("f", b'f'),
    ("g", b'g'),
    ("ʰ", b'h'),
    ("i", b'i'),
    ("ʒ", b'j'),
    ("k", b'k'),
    ("l", b'l'),
    ("m", b'm'),
    ("n", b'n'),
    ("p", b'p'),
    ("ŋ", b'q'),
    ("r", b'r'),
    ("s", b's'),
    ("t", b't'),
    ("u", b'u'),
    ("v", b'v'),
    ("w", b'w'),
    ("x", b'x'),
    ("j", b'y'),
    ("z", b'z'),
    ("ɪ", b'1'),
    ("˨", b'2'),
    ("æ", b'3'),
    ("ǀ", b'4'),
    ("ə", b'6'),
    ("˦", b'7'),
    ("ǁ", b'8'),
];

/// IPA value of a canonical ASCII glyph.
fn ipa_glyph(glyph: u8) -> Option<&'static str> {
    IPA_GLYPHS
        .iter()
        .find(|(_, ascii)| *ascii == glyph)
        .map(|(ipa, _)| *ipa)
}

/// Append a tone glyph, omitting the unmarked tone.
fn push_tone(out: &mut [u8], len: usize, code: u8) -> usize {
    match table_inverse(&TONE, code) {
        Some(glyph) if glyph != b'M' => {
            out[len] = glyph;
            len + 1
        }
        _ => len,
    }
}
