//! Programlet-vector runtime tests, grouped by the feature each module
//! exercises.
//!
//! The shared fixture vocabulary lives here: the word atoms, the sentence
//! builders, the quote encoders, the reduction-program chain, and the
//! sequential runner. Each concern is a module below. The split regroups the
//! same code; no assertion moved out of the test run.

use super::*;

#[path = "programlet_vectors/counted_quote.rs"]
mod counted_quote;
#[path = "programlet_vectors/counted_storage.rs"]
mod counted_storage;
#[path = "programlet_vectors/counting_lane_executor.rs"]
mod counting_lane_executor;
#[path = "programlet_vectors/extremum_reductions.rs"]
mod extremum_reductions;
#[path = "programlet_vectors/matrix_product.rs"]
mod matrix_product;
#[path = "programlet_vectors/parallel_vector_workers.rs"]
mod parallel_vector_workers;
#[path = "programlet_vectors/projection.rs"]
mod projection;
#[path = "programlet_vectors/softmax.rs"]
mod softmax;
#[path = "programlet_vectors/u16_vector.rs"]
mod u16_vector;
#[path = "programlet_vectors/wide_storage.rs"]
mod wide_storage;

// Section names in this fixture, each written as the atom it actually is. The
// aliases beside each atom say what the test is using it for, which is the only
// place that intent belongs — an atom does not mean "logits" because a test
// section is called logits.
//
// `psin` = weight, `hzit` = feature, `hgut` = count, `dlek` = vector root
// used as an identifier, `hnap` = answer. Type declarations use `ve`.
const WEIGHT_WORD: u32 = 0x6844;
const FEATURE_WORD: u32 = 0xa8a0;
const COUNT_WORD: u32 = 0xaa90;
const VECTOR_WORD: u32 = 0x2b73;
const ANSWER_WORD: u32 = 0x4930;

const PROJECTION_ROUTINE_NAME: [u32; 2] = [0xeb0b, 0x49b3];
const FLOAT32_VECTOR_GRAMMAR: [u32; 3] = [FLOAT_CLASS, PLURAL_WIDTH, VECTOR_GRAMMAR];

/// The softmax section name is the two-word `weight feature`.
const SOFTMAX_NAME: [u32; 2] = [WEIGHT_WORD, FEATURE_WORD];
const LOGITS_NAME: u32 = FEATURE_WORD;
const ANSWER_NAME: u32 = ANSWER_WORD;

const EXPONENTIALS_NAME: u32 = VECTOR_WORD;

const ANSWER_ROUTINE: u32 = ANSWER_WORD;

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    for (index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let mut codelet = [0u32; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        let offset = index * (CODELET_WORDS - 1);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for (slot, _) in chunk.iter().enumerate() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }
}

/// A typed field: the class words lead, then the name. `gi` marks names only,
/// and a class word already identifies the field, so there is exactly one tag.
fn typed_name(kind: &[u32], name: &[u32]) -> std::vec::Vec<u32> {
    let mut field = kind.to_vec();
    field.push(NAME_TYPE);
    field.extend_from_slice(name);
    field
}

/// Append a sentence whose field boundaries are the case words and the mood.
///
/// Deriving them instead of listing them by hand keeps fixtures from drifting
/// when a field gains or loses a word.
fn append_auto(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
    let boundaries: std::vec::Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| {
            matches!(
                **token,
                NOMINATIVE
                    | ACCUSATIVE
                    | ESSIVE
                    | DESTINATION
                    | SOURCE
                    | COMITATIVE
                    | INSTRUMENTAL
                    | FROM_INDEX
                    | TO_INDEX
                    | LOCATIVE
                    | SEQUENCE_WAY
                    | GENITIVE_CASE
                    | REALIS
                    | DEONTIC
                    | CONDITIONAL
                    | MOOD_DEFINITION
                    | MOOD_RETURN
                    | MOOD_PARAGRAPH
            )
        })
        .map(|(index, _)| index)
        .collect();
    append_sentence(words, tokens, &boundaries);
}

fn append_argmax_program(words: &mut std::vec::Vec<u32>, quote: std::vec::Vec<u32>) {
    append_maximum_reduction_program(words, quote, NUMBER_TYPE);
}

fn append_maximum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
) {
    append_extremum_reduction_program(words, quote, output_type, &[0xa9b2, 0xa831]);
}

fn append_minimum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
) {
    append_extremum_reduction_program(words, quote, output_type, &[0xeb44, 0xa831]);
}

fn append_extremum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
    verb: &[u32],
) {
    append_extremum_reduction_program_with_comitative(words, quote, output_type, verb, None);
}

fn append_extremum_reduction_program_with_comitative(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
    verb: &[u32],
    comitative: Option<f32>,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if comitative.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut extremum_index = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if comitative.is_some() {
        extremum_index.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        extremum_index.push(COMITATIVE);
    }
    extremum_index.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    extremum_index.push(DESTINATION);
    extremum_index.extend_from_slice(verb);
    extremum_index.push(DEONTIC);
    append_auto(words, &extremum_index);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = quote;
    invocation.push(SOURCE);
    if let Some(comitative) = comitative {
        let bits = comitative.to_bits();
        invocation.extend([0xd01d, bits & 0xffff, bits >> 16, COMITATIVE]);
    }
    invocation.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

fn f32_quote(values: &[f32]) -> std::vec::Vec<u32> {
    let mut quote = std::vec![match values.len() {
        2 => 0xd11d,
        3 => 0xd71d,
        4 => 0xd21d,
        8 => 0xd31d,
        16 => 0xd41d,
        _ => 0xd61d,
    }];
    if !matches!(values.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(values.len() as u32);
    }
    for value in values {
        let bits = value.to_bits();
        quote.extend([bits & 0xffff, bits >> 16]);
    }
    quote
}

fn append_mutable_output_vector(words: &mut std::vec::Vec<u32>, name: u32, length: u32) {
    let mut tokens = typed_name(&FLOAT32_VECTOR_GRAMMAR, &[name]);
    tokens.extend([
        NOMINATIVE,
        NUMBER_QUOTE,
        length,
        INSTRUMENTAL,
        VARIABLE,
        REALIS,
    ]);
    append_auto(words, &tokens);
}

#[cfg(feature = "shader-f64")]
fn f64_quote(values: &[f64]) -> std::vec::Vec<u32> {
    let mut quote = std::vec![match values.len() {
        2 => 0xd91d,
        3 => 0xdf1d,
        4 => 0xda1d,
        8 => 0xdb1d,
        16 => 0xdc1d,
        _ => 0xde1d,
    }];
    if !matches!(values.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(values.len() as u32);
    }
    for value in values {
        let bits = value.to_bits();
        quote.extend([
            bits as u32 & 0xffff,
            (bits >> 16) as u32 & 0xffff,
            (bits >> 32) as u32 & 0xffff,
            (bits >> 48) as u32,
        ]);
    }
    quote
}

fn run(words: &[u32]) -> CoreResult {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    execute_numeric_programlet(words, codelet_count, 256, &mut symbols, &mut frames)
}
