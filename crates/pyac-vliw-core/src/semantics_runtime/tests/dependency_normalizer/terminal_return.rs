//! Terminal FE layout validation and return error words: exactly one terminal return is required, and the error words pack their Pyac compounds.

use super::*;

#[test]
fn terminal_return_scan_accepts_a_conditional_action_sentence() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;

    fn append_long_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
        let boundaries = [
            NOMINATIVE,
            ACCUSATIVE,
            SOURCE,
            DESTINATION,
            CONDITIONAL,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
            let mut codelet = [0u32; CODELET_WORDS];
            codelet[0] = u32::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            words.extend(codelet);
        }
    }

    let mut words = std::vec::Vec::new();
    append_long_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            SUBTRACT,
            DEONTIC,
        ],
    );
    append_program_sentence(&mut words, &[NAME_TYPE, X, NOMINATIVE, MOOD_RETURN]);
    append_program_sentence(&mut words, &[MOOD_PARAGRAPH]);

    let codelet_count = words.len() / CODELET_WORDS;
    assert_eq!(
        super::super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &words,
            0,
            codelet_count,
            0,
            codelet_count,
        ),
        Ok(())
    );
}

#[test]
fn v1_return_layout_requires_exactly_one_terminal_fe() {
    const OUTPUT: u32 = 0x4ac6;

    let mut no_return = std::vec::Vec::new();
    append_program_sentence(&mut no_return, &[MOOD_PARAGRAPH]);
    let no_return_count = no_return.len() / CODELET_WORDS;
    assert_eq!(
        super::super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &no_return,
            0,
            no_return_count,
            0,
            no_return_count,
        ),
        Err(ERROR_INADEQUATE_RETURN)
    );

    let mut nonterminal_return = std::vec::Vec::new();
    append_program_sentence(
        &mut nonterminal_return,
        &[NUMBER_QUOTE, 7, NOMINATIVE, MOOD_RETURN],
    );
    append_program_sentence(
        &mut nonterminal_return,
        &[NUMBER_QUOTE, 8, NOMINATIVE, REALIS],
    );
    append_program_sentence(&mut nonterminal_return, &[MOOD_PARAGRAPH]);
    let nonterminal_return_count = nonterminal_return.len() / CODELET_WORDS;
    assert_eq!(
        super::super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &nonterminal_return,
            0,
            nonterminal_return_count,
            0,
            nonterminal_return_count,
        ),
        Err(ERROR_INADEQUATE_RETURN)
    );

    let mut multiple_returns = std::vec::Vec::new();
    for _ in 0..2 {
        append_program_sentence(
            &mut multiple_returns,
            &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN],
        );
    }
    append_program_sentence(&mut multiple_returns, &[MOOD_PARAGRAPH]);
    let multiple_return_count = multiple_returns.len() / CODELET_WORDS;
    assert_eq!(
        super::super::super::programlet_effects::validate_v1_terminal_fe_layout(
            &multiple_returns,
            0,
            multiple_return_count,
            0,
            multiple_return_count,
        ),
        Err(ERROR_EXCESS_RETURN)
    );
}

#[test]
fn return_error_words_pack_their_pyac_compounds() {
    fn spelling(word: u16) -> std::string::String {
        let mut bytes = [0; 8];
        let length = super::super::super::word_code::decode(word, &mut bytes)
            .expect("error word is a valid Pyac identity");
        std::string::String::from_utf8(bytes[..length].to_vec()).expect("glyph word is UTF-8")
    }

    assert_eq!(ERROR_EXCESS_RETURN, pack_error_word_pair(0x2c62, 0xa828));
    assert_eq!(
        ERROR_INADEQUATE_RETURN,
        pack_error_word_pair(0xabc4, 0xa828)
    );
    assert_eq!(
        std::format!(
            "{} {}",
            spelling((ERROR_EXCESS_RETURN >> 16) as u16),
            spelling(ERROR_EXCESS_RETURN as u16)
        ),
        "klok hwit"
    );
    assert_eq!(
        std::format!(
            "{} {}",
            spelling((ERROR_INADEQUATE_RETURN >> 16) as u16),
            spelling(ERROR_INADEQUATE_RETURN as u16)
        ),
        "pret hwit"
    );
}
