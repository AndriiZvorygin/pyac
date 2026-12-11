//! Helper functions for glyph source shard classification and line parsing.

//! Named after `drin hput` ("contributory help", unique translation).
//! Pyac key: `drin hput`. Dictionary lookup: *assistance that contributes to a result*.

use super::LineShape;
use crate::dictionary::understandable_hearing::{RecordSubject, take_note_logicalSubject};
use crate::dictionary::inspirational_source::encode_line;
use crate::dictionary::spelling::{
    CLAUSE_TAIL, DECLARATIVE, DEPENDENT_CLAUSE, DICTIONARY_ENTRY, LEGACY_COMPONENT,
    OPERATION_SIGNATURE, REALIS,
};

pub(super) fn line_shape(line: &str) -> Option<LineShape> {
    let (_, sentence) = encode_line(line, 1).ok()?;
    let words = &sentence.words;
    if words.last() != Some(&REALIS) {
        if words.last() == Some(&DECLARATIVE) {
            let mut cursor = 0;
            let RecordSubject::Name(key_words) =
                take_note_logicalSubject(&sentence, &mut cursor).ok()?
            else {
                return Some(LineShape::Other);
            };
            if words.get(cursor..)
                == Some(&[DICTIONARY_ENTRY[0], DICTIONARY_ENTRY[1], DECLARATIVE][..])
            {
                return Some(LineShape::Entry(key_spelling(&key_words)?));
            }
        }
        return Some(LineShape::Other);
    }

    if ends_with_verb(words, &OPERATION_SIGNATURE) {
        if words.first() == Some(&DEPENDENT_CLAUSE) {
            let close = words.iter().rposition(|word| *word == CLAUSE_TAIL)?;
            let signature = crate::dictionary::decode::decode_signatureMark_sentence(
                words.get(1..close)?,
                sentence.boundaries.get(1..close)?,
            )
            .ok()?;
            return Some(LineShape::OperationSignature(key_spelling(
                &signature.verb,
            )?));
        }
        return Some(LineShape::Other);
    }
    if ends_with_verb(words, &LEGACY_COMPONENT) {
        return Some(LineShape::Other);
    }
    Some(LineShape::Record)
}

fn ends_with_verb(words: &[u16], verb: &[u16]) -> bool {
    words.len() > verb.len()
        && words.last() == Some(&REALIS)
        && words[words.len() - verb.len() - 1..words.len() - 1] == *verb
}

/// **computer-file-name**, Pyac identifier `vlam` (Open English WordNet 2025
/// `n:06346543-n`): *"(computer science) the name given to a computer file in order
/// to distinguish it from other files; may contain an extension that indicates the
/// type of file"*. Builds the `.pya` operation file name for a signature verb.
pub(super) fn ruleSpecifiedDataProcessing_computerFileName(verb: &str) -> String {
    format!(
        "{}.pya",
        verb.split_whitespace().collect::<Vec<_>>().join("_")
    )
}

fn key_spelling(words: &[u16]) -> Option<String> {
    let mut spellings = Vec::with_capacity(words.len());
    for word in words {
        let mut bytes = [0u8; 8];
        let length =
            pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut bytes).ok()?;
        spellings.push(std::str::from_utf8(&bytes[..length]).ok()?.to_owned());
    }
    Some(spellings.join(" "))
}

/// **separate-part**, Pyac key `drec pfun` (`n:03938441-n`): *"a separate part of
/// a whole"*. The separate-part prefix for an entry identifier: the first two
/// characters, which name the separate-part computer-file that carries it.
pub(super) fn separatePart_prefix(key: &str) -> String {
    key.chars().take(2).collect()
}

/// **separate-part**, Pyac key `drec pfun` (`n:03938441-n`): *"a separate part of
/// a whole"*. **computer-file-name**, Pyac identifier `vlam` (Open English WordNet
/// 2025 `n:06346543-n`): *"the name given to a computer file in order to
/// distinguish it from other files"*. Extracts the separate-part prefix from a
/// separate-part computer-file-name like `hr.pya`.
pub(super) fn separatePart_prefix_from_computerFileName(name: &str) -> String {
    name.strip_suffix(".pya")
        .unwrap_or(name)
        .to_owned()
}

/// **separate-part**, Pyac key `drec pfun` (`n:03938441-n`): *"a separate part of
/// a whole"*. **computer-file-name**, Pyac identifier `vlam` (Open English WordNet
/// 2025 `n:06346543-n`): *"the name given to a computer file in order to
/// distinguish it from other files"*. A separate-part computer-file is named
/// `<prefix>.pya` where the prefix is exactly two characters from the Pyac
/// alphabet (lowercase letters and digits).
pub(super) fn is_separatePart_computerFileName(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".pya") else {
        return false;
    };
    stem.len() == 2 && stem.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}