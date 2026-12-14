//! Codelet addenda: the projection and rowwise program definitions and the sentence, storage-section, and vector packing primitives they append.

use super::*;

pub(super) fn addenda_projection_program(codelets: &mut Vec<[u16; CODELET_WORDS]>) {
    let mut definition = vec![NAME_TYPE];
    definition.extend(ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(INPUT_NAME)],
    ));
    definition.push(SOURCE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(WEIGHTS_NAME)],
    ));
    definition.push(INSTRUMENTAL);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    definition.extend([DESTINATION, CEREMONY, DEFINITION_MOOD]);
    addenda_auto_sentence(codelets, &definition);

    addenda_mutable_output_vector(codelets, u32::from(OUTPUT_NAME), WIDTH as u32);
    addenda_sentence(
        codelets,
        &[
            NAME_TYPE,
            u32::from(INPUT_NAME),
            ACCUSATIVE,
            NAME_TYPE,
            u32::from(OUTPUT_NAME),
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            u32::from(WEIGHTS_NAME),
            INSTRUMENTAL,
            SCALAR_WORD,
            PRODUCE_WORD,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 17],
    );
    addenda_auto_sentence(
        codelets,
        &[NAME_TYPE, u32::from(OUTPUT_NAME), NOMINATIVE, RETURN_MOOD],
    );
    addenda_auto_sentence(codelets, &[PARAGRAPH_MOOD]);
    let mut invocation = vec![
        NAME_TYPE,
        u32::from(INPUT_NAME),
        SOURCE,
        NAME_TYPE,
        u32::from(WEIGHTS_NAME),
        INSTRUMENTAL,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        WIDTH as u32,
        TO_INDEX,
    ];
    invocation.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    invocation.push(DESTINATION);
    invocation.extend(ROUTINE_NAME);
    invocation.push(DEONTIC);
    addenda_auto_sentence(codelets, &invocation);
}

/// **mathematical-product**, Pyac identifier `gyik psas` (Open English WordNet 2025
/// `n:05868214-n`): *"a quantity obtained by multiplication"*. Appends the row program
/// for `selected_row`: its definition sentence, output vector, computation sentence,
/// and invocation, which together produce one row of the matrix product.
pub(super) fn addenda_horizontalStrip_along_matrix_mathematicalProduct_program(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    selected_row: usize,
) {
    let mut definition = vec![NAME_TYPE];
    definition.extend(ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(INPUT_NAME)],
    ));
    definition.push(SOURCE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(WEIGHTS_NAME)],
    ));
    definition.extend([INSTRUMENTAL, NUMBER_QUOTE, 0, SEQUENCE_WAY]);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    definition.extend([DESTINATION, CEREMONY, DEFINITION_MOOD]);
    addenda_auto_sentence(codelets, &definition);

    addenda_mutable_output_vector(codelets, u32::from(OUTPUT_NAME), WIDTH as u32);
    addenda_sentence(
        codelets,
        &[
            NAME_TYPE,
            u32::from(INPUT_NAME),
            ACCUSATIVE,
            NAME_TYPE,
            u32::from(OUTPUT_NAME),
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            u32::from(WEIGHTS_NAME),
            INSTRUMENTAL,
            THIS_WORD,
            GENITIVE_CASE,
            SEQUENCE_WAY,
            GENITIVE_CASE,
            NUMBER_TYPE,
            SEQUENCE_WAY,
            SCALAR_WORD,
            PRODUCE_WORD,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 20, 23],
    );
    addenda_auto_sentence(
        codelets,
        &[NAME_TYPE, u32::from(OUTPUT_NAME), NOMINATIVE, RETURN_MOOD],
    );
    addenda_auto_sentence(codelets, &[PARAGRAPH_MOOD]);

    let mut invocation = vec![
        NAME_TYPE,
        u32::from(INPUT_NAME),
        SOURCE,
        NAME_TYPE,
        u32::from(WEIGHTS_NAME),
        INSTRUMENTAL,
        NUMBER_QUOTE,
        selected_row as u32,
        SEQUENCE_WAY,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        WIDTH as u32,
        TO_INDEX,
    ];
    invocation.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    invocation.push(DESTINATION);
    invocation.extend(ROUTINE_NAME);
    invocation.push(DEONTIC);
    addenda_auto_sentence(codelets, &invocation);
}

fn specified_name(kind: &[u32], name: &[u32]) -> Vec<u32> {
    let mut field = kind.to_vec();
    field.push(NAME_TYPE);
    field.extend_from_slice(name);
    field
}

fn addenda_mutable_output_vector(codelets: &mut Vec<[u16; CODELET_WORDS]>, name: u32, length: u32) {
    let mut tokens = specified_name(&FLOAT32_VECTOR_TYPE, &[name]);
    tokens.push(NOMINATIVE);
    tokens.extend([NUMBER_QUOTE, length]);
    tokens.extend([INSTRUMENTAL, VARIABLE, REALIS]);
    addenda_auto_sentence(codelets, &tokens);
}

pub(super) fn addenda_auto_sentence(codelets: &mut Vec<[u16; CODELET_WORDS]>, tokens: &[u32]) {
    let boundaries = tokens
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
                    | INSTRUMENTAL
                    | FROM_INDEX
                    | TO_INDEX
                    | LOCATIVE
                    | SEQUENCE_WAY
                    | GENITIVE_CASE
                    | REALIS
                    | DEONTIC
                    | DEFINITION_MOOD
                    | RETURN_MOOD
                    | PARAGRAPH_MOOD
            )
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    addenda_sentence(codelets, tokens, &boundaries);
}

fn addenda_sentence(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    tokens: &[u32],
    boundaries: &[usize],
) {
    for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
        let final_codelet = (chunk_index + 1) * PAYLOAD_WORDS >= tokens.len();
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(final_codelet);
        let offset = chunk_index * PAYLOAD_WORDS;
        for (slot, token) in chunk.iter().enumerate() {
            codelet[slot + 1] = *token as u16;
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        codelets.push(codelet);
    }
}

/// Append one immutable storage section.
///
/// `locator` is the compile-time source filename carried in the `source` field
/// as a text quote. A text quote of more than 14 units must seal its indexed
/// codelet and continue in raw codelets — that is the layout `text_encode`
/// writes and `collect_sentence` requires — so this cannot be a plain 15-token
/// chunk once the locator is long.
pub(super) fn addenda_storage_section(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    name: u16,
    values: &[f32],
    dimensions: &[u16],
    locator: &str,
) -> Result<(), Box<dyn Error>> {
    let byte_length = u32::try_from(values.len() * 4)?;
    let units: Vec<u16> = locator.encode_utf16().collect();
    let count = units.len();

    let head = [
        NAME_TYPE,
        u32::from(name),
        NOMINATIVE,
        TEXT_QUOTE,
        count as u32,
    ];
    let mut tail: Vec<u32> = vec![SOURCE];
    push_u16_vector(&mut tail, &[byte_length as u16, (byte_length >> 16) as u16]);
    tail.push(INSTRUMENTAL);
    tail.extend([FLOAT_CLASS, FLOAT32_WIDTH]);
    tail.push(ESSIVE);
    push_u16_vector(&mut tail, dimensions);
    tail.extend([
        COMITATIVE,
        u32::from(STORAGE_PART),
        u32::from(STORAGE_MODULE),
        DEFINITION,
    ]);

    if count <= 14 {
        // Short locator: one logical stream, chunked 15 tokens per codelet.
        let mut tokens = head.to_vec();
        tokens.extend(units.iter().map(|unit| u32::from(*unit)));
        tokens.extend(tail.iter().copied());
        let mut boundaries = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            if matches!(
                *token,
                NOMINATIVE | SOURCE | INSTRUMENTAL | ESSIVE | COMITATIVE | DEFINITION
            ) {
                boundaries.push(index);
            }
        }
        push_indexed_tokens(codelets, &tokens, &boundaries);
    } else {
        // Wide locator: seal the indexed codelet after the unit count, write the
        // units as raw codelets, then continue the sentence in a new codelet.
        let mut sealed = [0u16; CODELET_WORDS];
        sealed[0] = 0; // not the final codelet
        for (offset, token) in head.iter().enumerate() {
            sealed[offset + 1] = *token as u16;
            // A boundary is a cleared bit in a non-final codelet.
            if *token != NOMINATIVE {
                sealed[0] |= 1 << (offset + 1);
            }
        }
        codelets.push(sealed);

        for chunk in units.chunks(CODELET_WORDS) {
            let mut codelet = [0u16; CODELET_WORDS];
            for (slot, unit) in chunk.iter().enumerate() {
                codelet[slot] = *unit;
            }
            codelets.push(codelet);
        }

        let mut boundaries = Vec::new();
        for (index, token) in tail.iter().enumerate() {
            if matches!(
                *token,
                NOMINATIVE | SOURCE | INSTRUMENTAL | ESSIVE | COMITATIVE | DEFINITION
            ) {
                boundaries.push(index);
            }
        }
        push_indexed_tokens(codelets, &tail, &boundaries);
    }

    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for chunk in bytes.chunks(PAYLOAD_WORDS * 2) {
        let mut codelet = [0u16; CODELET_WORDS];
        for (index, byte) in chunk.iter().enumerate() {
            codelet[1 + index / 2] |= u16::from(*byte) << ((index % 2) * 8);
        }
        codelets.push(codelet);
    }
    Ok(())
}

/// Pack logical tokens 15 per codelet, marking each listed boundary.
fn push_indexed_tokens(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    tokens: &[u32],
    boundaries: &[usize],
) {
    let codelet_count = tokens.len().div_ceil(PAYLOAD_WORDS);
    for chunk_index in 0..codelet_count {
        let start = chunk_index * PAYLOAD_WORDS;
        let chunk = &tokens[start..(start + PAYLOAD_WORDS).min(tokens.len())];
        let final_chunk = chunk_index + 1 == codelet_count;
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(final_chunk);
        for (offset, token) in chunk.iter().enumerate() {
            codelet[offset + 1] = *token as u16;
            if boundaries.contains(&(start + offset)) == final_chunk {
                codelet[0] |= 1 << (offset + 1);
            }
        }
        codelets.push(codelet);
    }
}

fn push_u16_vector(tokens: &mut Vec<u32>, values: &[u16]) {
    let thickness = match values.len() {
        2 => 1,
        4 => 2,
        8 => 3,
        16 => 4,
        3 => 7,
        _ => 6,
    };
    tokens.push((4 << 13) | (1 << 11) | (thickness << 8) | 0x1d);
    if thickness == 6 {
        tokens.push(values.len() as u32);
    }
    tokens.extend(values.iter().map(|value| u32::from(*value)));
}
