//! Extreme-point probes: the storage-backed probe that returns the planted
//! minimum or maximum float32 value, and the constituent-unit probe for the
//! extremum routine.

use pyac::PyacValue;

/// **extreme-point**, Pyac key `trum pcoc` (Open English WordNet 2025
/// `n:08586694-n`): *"the point located farthest from the middle of something"*. Builds
/// a storage-backed probe whose routine returns the planted minimum or maximum float32
/// value, and returns the encoded pack with the expected result.
pub(crate) fn extremePoint_storage_probe(
    output_type: u16,
    verb: [u16; 2],
) -> Result<(Vec<u8>, Vec<PyacValue>), Box<dyn std::error::Error>> {
    const WORDS: usize = pyac::WORDS_PER_CODELET;
    const PAYLOAD_WORDS: usize = WORDS - 1;
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const DESTINATION: u16 = 0x243e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const CEREMONY: u16 = 0xe8c9;
    const PARAGRAPH: u16 = 0x4e27;
    const VECTOR: u16 = 0x2ede;
    const FLOAT_CLASS: u16 = 0x4067;
    const FLOAT32_WIDTH: u16 = 0x289e;
    const NAME_MARKER: u16 = 0x225e;
    const TEXT_QUOTE: u16 = 0x0e1d;
    const INSTRUMENTAL: u16 = 0x287e;
    const COMITATIVE: u16 = 0x490f;
    const ESSIVE: u16 = 0x414f;
    const STORAGE_PART: u16 = 0x6a84;
    const STORAGE_MODULE: u16 = 0xec01;
    const ROUTINE_FIRST: u16 = 0xeb0b;
    const ROUTINE_SECOND: u16 = 0x49b3;
    const INPUT: u16 = 0xa8a0;
    const RESULT: u16 = 0xaa90;
    const LANES: usize = 65_535;

    fn addenda_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
        let boundaries = tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| {
                matches!(
                    **token,
                    NOMINATIVE
                        | SOURCE
                        | DESTINATION
                        | INSTRUMENTAL
                        | ESSIVE
                        | COMITATIVE
                        | DEFINITION
                        | RETURN
                        | PARAGRAPH
                        | DEONTIC
                )
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
            let mut codelet = [0u16; WORDS];
            codelet[0] = u16::from(final_codelet);
            let offset = chunk_index * PAYLOAD_WORDS;
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, _) in chunk.iter().enumerate() {
                if boundaries.contains(&(offset + slot)) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn specified_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut field = kind.to_vec();
        field.extend([NAME_MARKER, root]);
        field
    }

    fn addenda_u16_vector(tokens: &mut Vec<u16>, values: &[u16]) {
        let thickness = match values.len() {
            2 => 1,
            3 => 7,
            4 => 2,
            8 => 3,
            16 => 4,
            _ => 6,
        };
        tokens.push((4 << 13) | (1 << 11) | (thickness << 8) | 0x1d);
        if thickness == 6 {
            tokens.push(values.len() as u16);
        }
        tokens.extend_from_slice(values);
    }

    fn addenda_storage_section(codelets: &mut Vec<[u16; WORDS]>, name: u16, values: &[f32]) {
        let byte_length = values.len() * 4;
        let mut locator = "extremum-input.bin".encode_utf16().collect::<Vec<_>>();
        let mut metadata = vec![NAME, name, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
        metadata.append(&mut locator);
        metadata.push(SOURCE);
        addenda_u16_vector(
            &mut metadata,
            &[byte_length as u16, (byte_length >> 16) as u16],
        );
        metadata.extend([INSTRUMENTAL, FLOAT_CLASS, FLOAT32_WIDTH, ESSIVE]);
        addenda_u16_vector(&mut metadata, &[values.len() as u16]);
        metadata.extend([COMITATIVE, STORAGE_PART, STORAGE_MODULE, DEFINITION]);
        addenda_sentence(codelets, &metadata);

        let mut bytes = Vec::with_capacity(byte_length);
        for value in values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for chunk in bytes.chunks(PAYLOAD_WORDS * 2) {
            let mut codelet = [0u16; WORDS];
            for (index, byte) in chunk.iter().enumerate() {
                codelet[1 + index / 2] |= u16::from(*byte) << ((index % 2) * 8);
            }
            codelets.push(codelet);
        }
    }

    let mut codelets = Vec::new();
    let vector_type = [FLOAT_CLASS, FLOAT32_WIDTH, VECTOR];
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(&[output_type], RESULT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut extremum = vec![NAME, INPUT, SOURCE];
    extremum.extend(specified_name(&[output_type], RESULT));
    extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
    addenda_sentence(&mut codelets, &extremum);
    addenda_sentence(&mut codelets, &[NAME, RESULT, NOMINATIVE, RETURN]);
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            ROUTINE_FIRST,
            ROUTINE_SECOND,
            NOMINATIVE,
            CEREMONY,
            PARAGRAPH,
        ],
    );

    let mut invocation = specified_name(&vector_type, INPUT);
    invocation.push(SOURCE);
    invocation.extend(specified_name(&[output_type], RESULT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);

    let mut values = (0..LANES)
        .map(|index| (index % 13) as f32)
        .collect::<Vec<_>>();
    let selected_extremum = if verb[0] == 0xeb44 { -100.0 } else { 100.0 };
    values[65_533] = selected_extremum;
    values[65_534] = selected_extremum;
    addenda_storage_section(&mut codelets, INPUT, &values);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let expected = pyac::implement_cluster(&decoded)?;
    Ok((pack, expected))
}

/// **extreme-point**, Pyac key `trum pcoc` (Open English WordNet 2025
/// `n:08586694-n`): *"the point located farthest from the middle of something"*. Builds
/// the constituent-unit probe for the extremum routine, whose **minimum** fixtures
/// (`psec bwit`, *"the smallest possible quantity"*) and maximum fixtures exercise
/// first-tie behavior at full counted width.
pub(crate) fn extremePoint_probe_constituentUnit(
    output_type: u16,
    verb: [u16; 2],
) -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const DESTINATION: u16 = 0x243e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const CEREMONY: u16 = 0xe8c9;
    const PARAGRAPH: u16 = 0x4e27;
    const VECTOR: u16 = 0x2b73;
    const FLOAT: u16 = 0xaa6c;
    const NAME_MARKER: u16 = 0x225e;
    const ROUTINE_FIRST: u16 = 0xeb0b;
    const ROUTINE_SECOND: u16 = 0x49b3;
    const INPUT: u16 = 0xa8a0;
    const RESULT: u16 = 0xaa90;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries: Vec<usize> = tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| {
                matches!(
                    **token,
                    NOMINATIVE | SOURCE | DESTINATION | DEONTIC | DEFINITION | RETURN | PARAGRAPH
                )
            })
            .map(|(index, _)| index)
            .collect();
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            let offset = chunk_index * (pyac::WORDS_PER_CODELET - 1);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for slot in 0..chunk.len() {
                if boundaries.contains(&(offset + slot)) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn specified_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut result = kind.to_vec();
        result.extend([NAME_MARKER, root]);
        result
    }

    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_name(&[VECTOR, FLOAT], INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(&[output_type], RESULT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut extremum = vec![NAME, INPUT, SOURCE];
    extremum.extend(specified_name(&[output_type], RESULT));
    extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
    addenda_sentence(&mut codelets, &extremum);
    addenda_sentence(&mut codelets, &[NAME, RESULT, NOMINATIVE, RETURN]);
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            ROUTINE_FIRST,
            ROUTINE_SECOND,
            NOMINATIVE,
            CEREMONY,
            PARAGRAPH,
        ],
    );

    let mut values = (0..65_535)
        .map(|index| (index % 13) as f32)
        .collect::<Vec<_>>();
    let extremum = if verb[0] == 0xeb44 { -100.0 } else { 100.0 };
    values[65_533] = extremum;
    values[65_534] = extremum;
    let mut quote = vec![0xd61d, values.len() as u16];
    for value in values {
        let bits = value.to_bits();
        quote.extend([bits as u16, (bits >> 16) as u16]);
    }
    quote.push(SOURCE);
    quote.extend(specified_name(&[output_type], RESULT));
    quote.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &quote);
    codelets
}
