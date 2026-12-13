//! Spelling a key name into HNUC words.

//! Named after `hdif tyec` ("identifier", unique translation).
//! Pyac key: `hdif tyec`. Dictionary lookup: *something that identifies or distinguishes*.

use super::error_slip::SourceError;
use pyac_vliw_core::word_code;

/// Structural role names the source uses as keys, which are not spellings the
/// codec can encode. Programlet `fromindex`/`toindex` resolve to the Sequence
/// source/destination words `jlah`/`fwuh`; Quantity `tloh` and Time `srah` keep
/// their own case meanings.
/// The same table lives in `program/library/vliw/sentence.mjs`
/// (`ROLE_ENTRIES`), and this is the minimal subset that keys need.
pub(super) const STRUCTURAL_KEYS: [(&str, u16); 2] = [
    ("fromindex", 0x4baf), // `jlah`, Sequence source.
    ("toindex", 0x5167),   // `fwuh`, Sequence destination.
];
/// Resolve one key word: structural roles first, then the codec.
pub(super) fn key_word(word: &str) -> Option<u16> {
    if let Some((_, value)) = STRUCTURAL_KEYS.iter().find(|(name, _)| *name == word) {
        return Some(*value);
    }
    word_code::encode(word).ok()
}
/// Resolve a Pyac spelling to its HNUC key. The codec is the only identity.
pub(super) fn key_for_name(name: &str, line: usize) -> Result<Vec<u16>, SourceError> {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.is_empty() {
        return Err(SourceError::EmptyText {
            line,
            field: "entry key",
        });
    }
    words
        .into_iter()
        .map(|word| {
            key_word(word).ok_or_else(|| SourceError::UnknownWord {
                line,
                word: word.to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computerProgram_continuousInterval_names_use_the_sequence_cases() {
        assert_eq!(key_word("fromindex"), Some(0x4baf));
        assert_eq!(key_word("toindex"), Some(0x5167));
    }
}
