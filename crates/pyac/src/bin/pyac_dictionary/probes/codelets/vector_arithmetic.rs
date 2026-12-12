//! Vector arithmetic probe: builds the contingent-dependency wave probe whose
//! routine applies sum, product, maximum, minimum, subtract, divide, and
//! exponential vector actions, then joins results in a dependent wave.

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
