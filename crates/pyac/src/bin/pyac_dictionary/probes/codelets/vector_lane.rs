//! Vector lane probes: the f32 lane-worker probe and the f64 lane probe
//! (parameterised by divisor) that exercise vector lane execution.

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
