//! Codelet builders and the return-layout check shared by the probes.

use std::io;

use pyac::PyacValue;

/// **contingent-dependency**, Pyac identifier `drat` (Open English WordNet 2025
/// `v:02670312-v`): *"be contingent upon (something that is elided)"*.
/// Independent wave, then combines two results in a dependent wave.
pub(crate) fn vector_contingentDependency_probe_constituentUnit()
-> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const COMITATIVE: u16 = 0x490f;
    const DESTINATION: u16 = 0x243e;
    const INSTRUMENTAL: u16 = 0x287e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const PARAGRAPH: u16 = 0x4e27;
    const REALIS: u16 = 0x217e;
    const CEREMONY: u16 = 0xe8c9;
    const VECTOR: u16 = 0x2ede;
    const FLOAT: u16 = 0x4067;
    const PLURAL_WIDTH: u16 = 0x289e;
    const FLOAT_CLASS: u16 = 0x4067;
    const NUMBER_QUOTE: u16 = 0x881d;
    const VARIABLE: u16 = 0xc8c4;
    const PLUS: u16 = 0x8a64;
    const MULTIPLY: u16 = 0xec90;
    const MAXIMUM_FIRST: u16 = 0xa9b2;
    const MINIMUM_FIRST: u16 = 0xeb44;
    const BOUNDARY: u16 = 0xa831;
    const SUBTRACT: u16 = 0xabd2;
    const DIVIDE: u16 = 0x8893;
    const EXPONENTIAL: u16 = 0x8c29;
    const ROUTINE_FIRST: u16 = 0x6844;
    const ROUTINE_SECOND: u16 = 0xa8a0;
    const LEFT: u16 = 0xa8a0;
    const RIGHT: u16 = 0x6844;
    const SUM: u16 = 0x5184;
    const PRODUCT: u16 = 0x51a6;
    const MAXIMUM: u16 = 0x4ac6;
    const MINIMUM: u16 = 0x6c0d;
    const SUBTRACTED: u16 = 0xeb0b;
    const DIVIDED: u16 = 0x49b3;
    const EXPONENTIALS: u16 = 0x6845;
    const ANSWER: u16 = 0x4930;
    const WIDTH: u16 = 4;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries = [
            NOMINATIVE,
            SOURCE,
            COMITATIVE,
            DESTINATION,
            INSTRUMENTAL,
            DEONTIC,
            DEFINITION,
            RETURN,
            PARAGRAPH,
            REALIS,
        ];
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn specified_vector(name: u16) -> [u16; 4] {
        [VECTOR, FLOAT, NAME, name]
    }

    fn f32_quote(values: &[f32]) -> Vec<u16> {
        let mut quote = vec![match values.len() {
            2 => 0xd11d,
            3 => 0xd71d,
            4 => 0xd21d,
            8 => 0xd31d,
            16 => 0xd41d,
            _ => unreachable!("probe uses inline float32 vectors"),
        }];
        for value in values {
            let bits = value.to_bits();
            quote.extend([bits as u16, (bits >> 16) as u16]);
        }
        quote
    }

    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(specified_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(specified_vector(ANSWER));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    for output in [
        SUM,
        PRODUCT,
        MAXIMUM,
        MINIMUM,
        SUBTRACTED,
        DIVIDED,
        EXPONENTIALS,
        ANSWER,
    ] {
        addenda_sentence(
            &mut codelets,
            &[
                FLOAT_CLASS,
                PLURAL_WIDTH,
                VECTOR,
                NAME,
                output,
                NOMINATIVE,
                NUMBER_QUOTE,
                WIDTH,
                INSTRUMENTAL,
                VARIABLE,
                REALIS,
            ],
        );
    }

    let mut add = vec![NAME, LEFT, SOURCE];
    add.extend(specified_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(specified_vector(SUM));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    addenda_sentence(&mut codelets, &add);

    let scalar = 2.0f32.to_bits();
    let mut multiply = vec![
        NAME,
        LEFT,
        SOURCE,
        0xd01d,
        scalar as u16,
        (scalar >> 16) as u16,
    ];
    multiply.push(COMITATIVE);
    multiply.extend(specified_vector(PRODUCT));
    multiply.extend([DESTINATION, MULTIPLY, DEONTIC]);
    addenda_sentence(&mut codelets, &multiply);

    for (output, verb) in [(MAXIMUM, MAXIMUM_FIRST), (MINIMUM, MINIMUM_FIRST)] {
        let mut action = vec![NAME, LEFT, SOURCE];
        action.extend(specified_vector(RIGHT));
        action.push(COMITATIVE);
        action.extend(specified_vector(output));
        action.extend([DESTINATION, verb, BOUNDARY, DEONTIC]);
        addenda_sentence(&mut codelets, &action);
    }

    for (output, verb) in [(SUBTRACTED, SUBTRACT), (DIVIDED, DIVIDE)] {
        let scalar = 2.0f32.to_bits();
        let mut action = vec![
            NAME,
            LEFT,
            SOURCE,
            0xd01d,
            scalar as u16,
            (scalar >> 16) as u16,
        ];
        action.push(COMITATIVE);
        action.extend(specified_vector(output));
        action.extend([DESTINATION, verb, DEONTIC]);
        addenda_sentence(&mut codelets, &action);
    }

    let mut exponential = vec![NAME, LEFT, SOURCE];
    exponential.extend(specified_vector(EXPONENTIALS));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    addenda_sentence(&mut codelets, &exponential);

    let mut combine = vec![NAME, SUM, SOURCE];
    combine.extend(specified_vector(MAXIMUM));
    combine.push(COMITATIVE);
    combine.extend(specified_vector(ANSWER));
    combine.extend([DESTINATION, PLUS, DEONTIC]);
    addenda_sentence(&mut codelets, &combine);

    addenda_sentence(&mut codelets, &[NAME, ANSWER, NOMINATIVE, RETURN]);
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

    let left = [1.0, -2.0, 0.5, 8.0];
    let right = [3.0, 4.0, -0.25, 2.0];
    let mut invocation = f32_quote(&left);
    invocation.push(SOURCE);
    invocation.extend(f32_quote(&right));
    invocation.push(COMITATIVE);
    invocation.extend(specified_vector(ANSWER));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);
    codelets
}

pub(crate) fn vector_lane_worker_probe_constituentUnit() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const COMITATIVE: u16 = 0x490f;
    const DESTINATION: u16 = 0x243e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const PARAGRAPH: u16 = 0x4e27;
    const CEREMONY: u16 = 0xe8c9;
    const VECTOR: u16 = 0x2b73;
    const FLOAT: u16 = 0xaa6c;
    const PLUS: u16 = 0x8a64;
    const MAXIMUM_FIRST: u16 = 0xa9b2;
    const MAXIMUM_SECOND: u16 = 0xa831;
    const MINIMUM_FIRST: u16 = 0xeb44;
    const MINIMUM_SECOND: u16 = 0xa831;
    const MULTIPLY: u16 = 0xec90;
    const SUBTRACT: u16 = 0xabd2;
    const DIVIDE: u16 = 0x8893;
    const EXPONENTIAL: u16 = 0x8c29;
    const LEFT: u16 = 0xa8a0;
    const RIGHT: u16 = 0x6844;
    const OUTPUT: u16 = 0x4930;
    const ROUTINE_FIRST: u16 = 0x6844;
    const ROUTINE_SECOND: u16 = 0xa8a0;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries = [
            NOMINATIVE,
            SOURCE,
            COMITATIVE,
            DESTINATION,
            DEONTIC,
            DEFINITION,
            RETURN,
            PARAGRAPH,
        ];
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn specified_vector(name: u16) -> [u16; 4] {
        [VECTOR, FLOAT, NAME, name]
    }

    fn f32_quote(values: &[f32]) -> Vec<u16> {
        let header = match values.len() {
            2 => 0xd11d,
            3 => 0xd71d,
            4 => 0xd21d,
            8 => 0xd31d,
            16 => 0xd41d,
            _ => unreachable!("probe uses an inline float32 vector width"),
        };
        let mut quote = vec![header];
        for value in values {
            let bits = value.to_bits();
            quote.extend([bits as u16, (bits >> 16) as u16]);
        }
        quote
    }

    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(specified_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(specified_vector(OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut add = vec![NAME, LEFT, SOURCE];
    add.extend(specified_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(specified_vector(OUTPUT));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    addenda_sentence(&mut codelets, &add);

    let mut maximum = vec![NAME, OUTPUT, SOURCE];
    maximum.extend(specified_vector(RIGHT));
    maximum.push(COMITATIVE);
    maximum.extend(specified_vector(OUTPUT));
    maximum.extend([DESTINATION, MAXIMUM_FIRST, MAXIMUM_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &maximum);

    let mut minimum = vec![NAME, LEFT, SOURCE];
    minimum.extend(specified_vector(RIGHT));
    minimum.push(COMITATIVE);
    minimum.extend(specified_vector(OUTPUT));
    minimum.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &minimum);

    let scalar = 2.0f32.to_bits();
    let mut multiply = vec![
        NAME,
        OUTPUT,
        SOURCE,
        0xd01d,
        scalar as u16,
        (scalar >> 16) as u16,
    ];
    multiply.push(COMITATIVE);
    multiply.extend(specified_vector(OUTPUT));
    multiply.extend([DESTINATION, MULTIPLY, DEONTIC]);
    addenda_sentence(&mut codelets, &multiply);

    let scalar = 3.0f32.to_bits();
    let mut subtract = vec![
        NAME,
        OUTPUT,
        SOURCE,
        0xd01d,
        scalar as u16,
        (scalar >> 16) as u16,
    ];
    subtract.push(COMITATIVE);
    subtract.extend(specified_vector(OUTPUT));
    subtract.extend([DESTINATION, SUBTRACT, DEONTIC]);
    addenda_sentence(&mut codelets, &subtract);

    let scalar = 2.0f32.to_bits();
    let mut divide = vec![
        NAME,
        OUTPUT,
        SOURCE,
        0xd01d,
        scalar as u16,
        (scalar >> 16) as u16,
    ];
    divide.push(COMITATIVE);
    divide.extend(specified_vector(OUTPUT));
    divide.extend([DESTINATION, DIVIDE, DEONTIC]);
    addenda_sentence(&mut codelets, &divide);

    let mut exponential = vec![NAME, OUTPUT, SOURCE];
    exponential.extend(specified_vector(OUTPUT));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    addenda_sentence(&mut codelets, &exponential);

    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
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

    let left = [
        1.0, -2.0, 0.5, 8.0, 2.0, 4.0, -3.0, 0.125, 9.0, -5.0, 6.0, 7.0, -8.0, 10.0, 11.0, 12.0,
    ];
    let right = [
        3.0, 4.0, -0.25, 2.0, -2.0, 1.0, 3.0, 0.375, -1.0, 5.0, 2.0, -7.0, 8.0, 10.0, -11.0, 0.5,
    ];
    let mut invocation = f32_quote(&left);
    invocation.push(SOURCE);
    invocation.extend(f32_quote(&right));
    invocation.push(COMITATIVE);
    invocation.extend(specified_vector(OUTPUT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);
    codelets
}

pub(crate) fn vector_f64_lane_probe_constituentUnit(
    divisor: f64,
) -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const COMITATIVE: u16 = 0x490f;
    const DESTINATION: u16 = 0x243e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const PARAGRAPH: u16 = 0x4e27;
    const CEREMONY: u16 = 0xe8c9;
    const VECTOR: u16 = 0x2b73;
    const FLOAT: u16 = 0xaa6c;
    const PLUS: u16 = 0x8a64;
    const MAXIMUM_FIRST: u16 = 0xa9b2;
    const MAXIMUM_SECOND: u16 = 0xa831;
    const MINIMUM_FIRST: u16 = 0xeb44;
    const MINIMUM_SECOND: u16 = 0xa831;
    const MULTIPLY: u16 = 0xec90;
    const SUBTRACT: u16 = 0xabd2;
    const DIVIDE: u16 = 0x8893;
    const EXPONENTIAL: u16 = 0x8c29;
    const LEFT: u16 = 0xa8a0;
    const RIGHT: u16 = 0x6844;
    const OUTPUT: u16 = 0x4930;
    const ROUTINE_FIRST: u16 = 0x6844;
    const ROUTINE_SECOND: u16 = 0xa8a0;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries = [
            NOMINATIVE,
            SOURCE,
            COMITATIVE,
            DESTINATION,
            DEONTIC,
            DEFINITION,
            RETURN,
            PARAGRAPH,
        ];
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn specified_vector(name: u16) -> [u16; 4] {
        [VECTOR, FLOAT, NAME, name]
    }

    fn f64_quote(values: &[f64]) -> Vec<u16> {
        let header = match values.len() {
            2 => 0xd91d,
            3 => 0xdf1d,
            4 => 0xda1d,
            8 => 0xdb1d,
            16 => 0xdc1d,
            _ => unreachable!("probe uses an inline float64 vector width"),
        };
        let mut quote = vec![header];
        for value in values {
            let bits = value.to_bits();
            quote.extend([
                bits as u16,
                (bits >> 16) as u16,
                (bits >> 32) as u16,
                (bits >> 48) as u16,
            ]);
        }
        quote
    }

    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(specified_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(specified_vector(OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut add = vec![NAME, LEFT, SOURCE];
    add.extend(specified_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(specified_vector(OUTPUT));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    addenda_sentence(&mut codelets, &add);

    let mut maximum = vec![NAME, OUTPUT, SOURCE];
    maximum.extend(specified_vector(RIGHT));
    maximum.push(COMITATIVE);
    maximum.extend(specified_vector(OUTPUT));
    maximum.extend([DESTINATION, MAXIMUM_FIRST, MAXIMUM_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &maximum);

    let mut minimum = vec![NAME, LEFT, SOURCE];
    minimum.extend(specified_vector(RIGHT));
    minimum.push(COMITATIVE);
    minimum.extend(specified_vector(OUTPUT));
    minimum.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &minimum);

    for (scalar, verb) in [(2.0f64, MULTIPLY), (3.0f64, SUBTRACT), (divisor, DIVIDE)] {
        let bits = scalar.to_bits();
        let mut action = vec![
            NAME,
            OUTPUT,
            SOURCE,
            0xd81d,
            bits as u16,
            (bits >> 16) as u16,
            (bits >> 32) as u16,
            (bits >> 48) as u16,
            COMITATIVE,
        ];
        action.extend(specified_vector(OUTPUT));
        action.extend([DESTINATION, verb, DEONTIC]);
        addenda_sentence(&mut codelets, &action);
    }

    let mut exponential = vec![NAME, OUTPUT, SOURCE];
    exponential.extend(specified_vector(OUTPUT));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    addenda_sentence(&mut codelets, &exponential);

    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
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

    let mut invocation = f64_quote(&[1.5, -4.0, 0.125, 16.0]);
    invocation.push(SOURCE);
    invocation.extend(f64_quote(&[2.5, 1.0, -0.125, -8.0]));
    invocation.push(COMITATIVE);
    invocation.extend(specified_vector(OUTPUT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);
    codelets
}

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

/// Two independently named programlets return `1` and `2`; CUDA reports
/// section completion order, so the parity script associates values by section
/// index before comparing with this CPU reference.
pub(crate) fn section_scheduler_probe_constituentUnit() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const WORDS_PER_CODELET: usize = pyac::WORDS_PER_CODELET;
    const LOCAL_NUMBER_PROGRAMLET: [[u16; WORDS_PER_CODELET]; 6] = [
        [
            0x2911, 0x225e, 0xaa90, 0x8918, 0x24de, 0x327e, 0x225e, 0x4930, 0x243e, 0x881d, 0x0000,
            0x4baf, 0xe8c9, 0x5217, 0x0000, 0x0000,
        ],
        [
            0x0a49, 0x225e, 0xaa90, 0x24de, 0x881d, 0, 0x245e, 0x225e, 0xc8c4, 0x414f, 0xea30,
            0x217e, 0, 0, 0, 0,
        ],
        [
            0x0289, 0x881d, 0x0001, 0x245e, 0x327e, 0x225e, 0xaa90, 0x243e, 0x8a64, 0x295e, 0x0000,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
        [
            0x0019, 0x225e, 0xaa90, 0x24de, 0x2d9e, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        [
            0x0051, 0x225e, 0xaa90, 0x8918, 0x24de, 0xe8c9, 0x4e27, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        [
            0x0091, 0x327e, 0x225e, 0x4930, 0x243e, 0xaa90, 0x8918, 0x295e, 0x0000, 0x0000, 0x0000,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
    ];

    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the name-marker codelet for a section.
    fn label(name: u16, mood: u16) -> [u16; WORDS_PER_CODELET] {
        let mut codelet = [0; WORDS_PER_CODELET];
        codelet[0] = 0x0049;
        codelet[1..7].copy_from_slice(&[0x225e, name, 0x24de, 0xec01, 0x6a84, mood]);
        codelet
    }

    let mut codelets = Vec::with_capacity(16);
    for (name, value) in [(0xaa90, 1), (0xa86a, 2)] {
        let mut programlet = LOCAL_NUMBER_PROGRAMLET;
        programlet[2][2] = value;
        codelets.push(label(name, 0x5217));
        codelets.extend(programlet);
        codelets.push(label(name, 0x4e27));
    }
    codelets
}

/// **contingent-dependency**, Pyac identifier `drat` (Open English WordNet 2025
/// `v:02670312-v`): *"be contingent upon (something that is elided)"*.
///
/// A real programlet with a `MULTIPLY` action reading `SOURCE` (`so`, `0x313e`)
/// and `COMITATIVE` (`mwah`, `0x490f`), an independent numeric write, a boolean
/// copy, and a same-destination conditional join followed by a dependent sum.
/// The multiply and right accumulator share a named effect **channel**, Pyac
/// `dwac hl6n` (OEWN `n:06271913-n`), through Perlative `lwah`. CUDA runs the
/// resulting four waves; the CPU result remains the source-order baseline.
pub(crate) fn contingentDependency_scheduler_probe_constituentUnit()
-> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOM: u16 = 0x24de;
    const ACC: u16 = 0x245e;
    const ESSIVE: u16 = 0x414f;
    const DEST: u16 = 0x243e;
    const SOURCE: u16 = 0x313e;
    const COMITATIVE: u16 = 0x490f;
    const PERLATIVE: u16 = 0x495f;
    const SEQUENCE_WAY: u16 = 0x6127;
    const REALIS: u16 = 0x217e;
    const DEONTIC: u16 = 0x295e;
    const RETURN: u16 = 0x2d9e;
    const DEFINITION: u16 = 0x5217;
    const PARAGRAPH: u16 = 0x4e27;
    const CONDITIONAL: u16 = 0x29be;
    const CEREMONY: u16 = 0xe8c9;
    const NUMBER: u16 = 0x327e;
    const NUMBER_QUOTE: u16 = 0x881d;
    const NUMBER_VERB: u16 = 0xea30;
    const BOOLEAN_VERB: u16 = 0x7271;
    const BOOLEAN_TYPE: u16 = 0x538f;
    const TRUTH: u16 = 0x6909;
    const VARIABLE: u16 = 0xc8c4;
    const PLUS: u16 = 0x8a64;
    const MULTIPLY: u16 = 0xec90;
    const TINY: u16 = 0x6c0d;
    const SUBTRACT: u16 = 0xabd2;
    const ROUTINE: u16 = 0xaa90;
    const INPUT: u16 = 0x4930;
    const OUTPUT: u16 = 0x4ac6;
    const LEFT: u16 = 0xa8a0;
    const RIGHT: u16 = 0x6844;
    const FLAG: u16 = 0x6845;
    const ROUTE: u16 = 0x5c60;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        assert!(tokens.len() < pyac::WORDS_PER_CODELET);
        let boundaries = [
            NOM,
            ACC,
            ESSIVE,
            DEST,
            SOURCE,
            COMITATIVE,
            PERLATIVE,
            SEQUENCE_WAY,
            REALIS,
            DEONTIC,
            RETURN,
            DEFINITION,
            PARAGRAPH,
            CONDITIONAL,
        ];
        let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
        codelet[0] = 1;
        codelet[1..tokens.len() + 1].copy_from_slice(tokens);
        for (index, token) in tokens.iter().enumerate() {
            if boundaries.contains(token) {
                codelet[0] |= 1 << (index + 1);
            }
        }
        codelets.push(codelet);
    }

    fn addenda_long_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries = [
            NOM,
            ACC,
            ESSIVE,
            DEST,
            SOURCE,
            COMITATIVE,
            PERLATIVE,
            REALIS,
            DEONTIC,
            RETURN,
            DEFINITION,
            PARAGRAPH,
            CONDITIONAL,
        ];
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    let mut codelets = Vec::with_capacity(12);
    addenda_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE, NOM, NUMBER, NAME, INPUT, SOURCE, NUMBER, NAME, OUTPUT, DEST, CEREMONY,
            DEFINITION,
        ],
    );
    for (name, initial) in [(LEFT, 0), (RIGHT, 0)] {
        addenda_sentence(
            &mut codelets,
            &[
                NAME,
                name,
                NOM,
                NUMBER_QUOTE,
                initial,
                ACC,
                NAME,
                VARIABLE,
                ESSIVE,
                NUMBER_VERB,
                REALIS,
            ],
        );
    }
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            FLAG,
            NOM,
            TRUTH,
            ACC,
            NAME,
            VARIABLE,
            ESSIVE,
            BOOLEAN_VERB,
            REALIS,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            ROUTE,
            NOM,
            NUMBER_QUOTE,
            0,
            ACC,
            NAME,
            VARIABLE,
            ESSIVE,
            NUMBER_VERB,
            REALIS,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            2,
            SOURCE,
            NUMBER_QUOTE,
            3,
            COMITATIVE,
            NAME,
            ROUTE,
            PERLATIVE,
            NUMBER,
            NAME,
            LEFT,
            DEST,
            MULTIPLY,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            TRUTH,
            ACC,
            BOOLEAN_TYPE,
            NAME,
            FLAG,
            DEST,
            BOOLEAN_VERB,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            5,
            ACC,
            NAME,
            ROUTE,
            PERLATIVE,
            NUMBER_QUOTE,
            0,
            SEQUENCE_WAY,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            PLUS,
            DEONTIC,
        ],
    );
    addenda_long_sentence(
        &mut codelets,
        &[
            NUMBER,
            NAME,
            LEFT,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            SUBTRACT,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER, NAME, LEFT, ACC, NUMBER, NAME, RIGHT, SOURCE, NUMBER, NAME, OUTPUT, DEST, PLUS,
            DEONTIC,
        ],
    );
    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOM, RETURN]);
    addenda_sentence(&mut codelets, &[NAME, ROUTINE, NOM, CEREMONY, PARAGRAPH]);
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            10,
            SOURCE,
            NUMBER,
            NAME,
            OUTPUT,
            DEST,
            ROUTINE,
            DEONTIC,
        ],
    );
    codelets
}

pub(crate) fn return_layout_failure_pack_hex(
    excess_return: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const RETURN: u16 = 0x2d9e;
    const OUTPUT: u16 = 0x4ac6;
    let mut codelets = contingentDependency_scheduler_probe_constituentUnit();
    let return_index = codelets
        .iter()
        .position(|codelet| codelet[1..5] == [NAME, OUTPUT, NOMINATIVE, RETURN])
        .ok_or_else(|| io::Error::other("dependency probe has no terminal return sentence"))?;
    if excess_return {
        let return_sentence = codelets[return_index];
        codelets.insert(return_index + 1, return_sentence);
    } else {
        codelets.remove(return_index);
    }

    let pack_bytes = pyac::encode_pack(&codelets)?;
    let pack = pyac::decode_pack(&pack_bytes)?;
    let expected = if excess_return {
        "klok hwit"
    } else {
        "pret hwit"
    };
    let message = implement_scheduled_probe(&pack)?;
    if !message.contains(expected) {
        return Err(io::Error::other(format!(
            "CPU return-layout probe expected {expected}, got {message}"
        ))
        .into());
    }
    Ok(pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub(crate) fn implement_scheduled_probe(
    pack: &pyac::PyacPack,
) -> Result<String, Box<dyn std::error::Error>> {
    let words = pack.codelets.as_flattened();
    let codelet_count = pack.codelets.len();
    let mut symbols = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = pyac_vliw_core::ProgramletStack::EMPTY;
    let mut dependencies = pyac_vliw_core::DependencyExecutionScratch::EMPTY;
    let mut working_bindings = [pyac_vliw_core::WorkingStorageBinding::EMPTY;
        pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS];
    let mut working_names = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_count) =
        pyac_vliw_core::discover_programlet_working_storage(
            words,
            0,
            codelet_count,
            &mut working_bindings,
            &mut working_names,
        )
        .map_err(pyac::programlet_error)?;
    let mut working_payload = vec![0; payload_count];
    let mut working_storage = pyac_vliw_core::WorkingStorageView::new(
        &working_bindings[..binding_count],
        &working_names[..name_count],
        &mut working_payload,
    );
    let mut routine_directory = [0; pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    pyac_vliw_core::build_programlet_routine_directory_words(
        words,
        0,
        codelet_count,
        &mut routine_directory,
    )
    .map_err(pyac::programlet_error)?;
    let result =
        pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch(
            words,
            0,
            codelet_count,
            pyac_vliw_core::DEFAULT_PROGRAMLET_STEP_BUDGET,
            &routine_directory,
            0,
            &pyac_vliw_core::StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
            &mut dependencies,
        );
    if result.error == 0 {
        return Err(
            io::Error::other("scheduled return-layout probe unexpectedly succeeded").into(),
        );
    }
    Ok(pyac::programlet_error(result.error).to_string())
}
