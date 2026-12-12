//! Typed u16 vectors returned to Pyac words: the echo program fixture.

use super::*;

const WORD_FORM_NAME: [u32; 2] = [0xa96a, 0x0960]; // `tlat hfam`, word form.

fn append_u16_echo_program(words: &mut std::vec::Vec<u32>, values: &[u16]) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &WORD_FORM_NAME));
    definition.push(SOURCE);
    definition.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut returned = typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &WORD_FORM_NAME);
    returned.extend([NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &returned);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = std::vec![0x8e1d, values.len() as u32];
    invocation.extend(values.iter().map(|value| *value as u32));
    invocation.push(SOURCE);
    invocation.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &[ANSWER_NAME]));
    invocation.push(DESTINATION);
    invocation.extend([ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

#[test]
fn programlet_returns_a_typed_u16_vector_for_pyac_words() {
    let mut words = std::vec::Vec::new();
    append_u16_echo_program(&mut words, &[0xaaa2, 0x8a28]);

    let result = run(&words);

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_VECTOR_U16);
    assert_eq!(result.length, 2);
    assert_eq!(&result.values[..2], &[0xaaa2, 0x8a28]);
}
