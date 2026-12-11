//! Float64 reduction and extremum probes, and the storage-backed variants.

use std::io;

use pyac::PyacValue;
use serde_json::{Value, json};

use super::dispatch::WideFloat64Reduction;

pub(crate) fn wide_float64_reduction_probe(
    reduction: WideFloat64Reduction,
) -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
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
    const NAME_MARKER: u16 = 0x225e;
    const SUM: u16 = 0xbc8a;
    const NUMBER: u16 = 0x327e;
    const MAXIMUM_FIRST: u16 = 0xa9b2;
    const MAXIMUM_SECOND: u16 = 0xa831;
    const MINIMUM_FIRST: u16 = 0xeb44;
    const MINIMUM_SECOND: u16 = 0xa831;
    const ROUTINE: [u16; 2] = [0xeb0b, 0x49b3];
    const INPUT: u16 = 0xa8a0;
    const OUTPUT: u16 = 0x4930;
    const LANES: usize = 65_535;

    fn addenda_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
        let boundaries = [
            NOMINATIVE,
            SOURCE,
            DESTINATION,
            DEFINITION,
            RETURN,
            PARAGRAPH,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
            let mut codelet = [0; WORDS];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (index, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (index + 1);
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

    let mut codelets = Vec::new();
    let vector_type = [FLOAT_CLASS, VECTOR];
    let output_type: &[u16] = if matches!(
        reduction,
        WideFloat64Reduction::MaximumIndex | WideFloat64Reduction::MinimumIndex
    ) {
        &[NUMBER]
    } else {
        &[FLOAT_CLASS]
    };
    let mut definition = vec![NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE];
    definition.extend(specified_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(output_type, OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut sum = vec![NAME, INPUT, SOURCE];
    sum.extend(specified_name(output_type, OUTPUT));
    sum.push(DESTINATION);
    match reduction {
        WideFloat64Reduction::Sum => sum.push(SUM),
        WideFloat64Reduction::MaximumIndex => {
            sum.extend([MAXIMUM_FIRST, MAXIMUM_SECOND]);
        }
        WideFloat64Reduction::MinimumIndex | WideFloat64Reduction::MinimumValue => {
            sum.extend([MINIMUM_FIRST, MINIMUM_SECOND]);
        }
    }
    sum.push(DEONTIC);
    addenda_sentence(&mut codelets, &sum);
    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    addenda_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE, CEREMONY, PARAGRAPH,
        ],
    );

    let mut quote = vec![0xde1d, LANES as u16];
    let mut expected = 0.0f64;
    for lane in 0..LANES {
        let value = match reduction {
            WideFloat64Reduction::Sum => (lane % 4) as f64 / 4.0 - 0.25,
            WideFloat64Reduction::MaximumIndex => {
                if lane == 65_533 || lane == 65_534 {
                    100.0
                } else {
                    -1.0
                }
            }
            WideFloat64Reduction::MinimumIndex | WideFloat64Reduction::MinimumValue => {
                if lane == 65_533 || lane == 65_534 {
                    -100.0
                } else {
                    (lane % 13) as f64
                }
            }
        };
        if reduction == WideFloat64Reduction::Sum {
            expected += value;
        }
        let bits = value.to_bits();
        quote.extend([
            bits as u16,
            (bits >> 16) as u16,
            (bits >> 32) as u16,
            (bits >> 48) as u16,
        ]);
    }
    quote.push(SOURCE);
    quote.extend(specified_name(output_type, OUTPUT));
    quote.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    addenda_sentence(&mut codelets, &quote);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::implement_cluster(&decoded)?;
    if matches!(
        reduction,
        WideFloat64Reduction::MaximumIndex | WideFloat64Reduction::MinimumIndex
    ) {
        let [PyacValue::Unsigned(value)] = output.as_slice() else {
            return Err(io::Error::other(format!(
                "CPU wide float64 extremum-index probe returned unexpected values: {output:?}"
            ))
            .into());
        };
        if *value != 65_533 {
            return Err(io::Error::other(format!(
                "CPU wide float64 extremum-index probe returned {value}, expected 65,533"
            ))
            .into());
        }
        Ok((pack, json!({"type": "unsigned", "value": value})))
    } else {
        let [PyacValue::Float64(value)] = output.as_slice() else {
            return Err(io::Error::other(format!(
                "CPU wide float64 sum probe returned unexpected values: {output:?}"
            ))
            .into());
        };
        let expected_value = if reduction == WideFloat64Reduction::MinimumValue {
            -100.0
        } else {
            8191.5
        };
        if f64::from_bits(*value) != expected_value
            || expected_value != expected && reduction == WideFloat64Reduction::Sum
        {
            return Err(io::Error::other(format!(
                "CPU wide float64 reduction probe returned {}, expected {expected_value}",
                f64::from_bits(*value)
            ))
            .into());
        }
        Ok((
            pack,
            json!({"type": "float64", "value": f64::from_bits(*value)}),
        ))
    }
}

pub(crate) fn wide_float64_storage_argmin_probe()
-> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_storage_extremePoint_probe(true)
}

pub(crate) fn wide_float64_storage_minimum_probe()
-> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_storage_extremePoint_probe(false)
}

/// **extreme-point**, Pyac key `trum pcoc` (Open English WordNet 2025
/// `n:08586694-n`): *"the point located farthest from the middle of something"*. Builds
/// a wide float64 storage probe for the extremum routine, returning the selected
/// extremum's index when `return_index` is set and its value otherwise.
pub(crate) fn wide_float64_storage_extremePoint_probe(
    return_index: bool,
) -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    const WORDS: usize = pyac::WORDS_PER_CODELET;
    const PAYLOAD_WORDS: usize = WORDS - 1;
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const DESTINATION: u16 = 0x243e;
    const INSTRUMENTAL: u16 = 0x287e;
    const ESSIVE: u16 = 0x414f;
    const COMITATIVE: u16 = 0x490f;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const DEONTIC: u16 = 0x295e;
    const CEREMONY: u16 = 0xe8c9;
    const PARAGRAPH: u16 = 0x4e27;
    const FLOAT_CLASS: u16 = 0x4067;
    const FLOAT64_WIDTH: u16 = 0x6b57;
    const VECTOR: u16 = 0x2ede;
    const NUMBER: u16 = 0x327e;
    const FLOAT: u16 = 0xaa6c;
    const TEXT_QUOTE: u16 = 0x0e1d;
    const STORAGE_PART: u16 = 0x6a84;
    const STORAGE_MODULE: u16 = 0xec01;
    const ROUTINE: [u16; 2] = [0xeb0b, 0x49b3];
    const INPUT: u16 = 0xa8a0;
    const OUTPUT: u16 = 0xaa90;
    const MINIMUM_FIRST: u16 = 0xeb44;
    const MINIMUM_SECOND: u16 = 0xa831;
    const LANES: usize = 65_535;

    fn addenda_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
        let boundaries = [
            NOMINATIVE,
            SOURCE,
            DESTINATION,
            INSTRUMENTAL,
            ESSIVE,
            COMITATIVE,
            DEFINITION,
            RETURN,
            PARAGRAPH,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
            let mut codelet = [0u16; WORDS];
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

    fn specified_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut field = kind.to_vec();
        field.extend([NAME, root]);
        field
    }

    let mut values = (0..LANES)
        .map(|lane| (lane % 13) as f64)
        .collect::<Vec<_>>();
    values[65_533] = -100.0;
    values[65_534] = -100.0;

    let mut codelets = Vec::new();
    let vector_type = [FLOAT_CLASS, FLOAT64_WIDTH, VECTOR];
    let output_type = if return_index {
        &[NUMBER][..]
    } else {
        &[FLOAT][..]
    };
    let mut definition = vec![NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE];
    definition.extend(specified_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(output_type, OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut reduce = vec![NAME, INPUT, SOURCE];
    reduce.extend(specified_name(output_type, OUTPUT));
    reduce.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &reduce);
    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    addenda_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE, CEREMONY, PARAGRAPH,
        ],
    );

    let mut invocation = specified_name(&vector_type, INPUT);
    invocation.push(SOURCE);
    invocation.extend(specified_name(output_type, OUTPUT));
    invocation.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);

    let byte_length = values.len() * 8;
    let mut locator = "float64-extremum.bin".encode_utf16().collect::<Vec<_>>();
    let mut metadata = vec![NAME, INPUT, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
    metadata.append(&mut locator);
    metadata.push(SOURCE);
    addenda_u16_vector(
        &mut metadata,
        &[byte_length as u16, (byte_length >> 16) as u16],
    );
    metadata.extend([INSTRUMENTAL, FLOAT_CLASS, FLOAT64_WIDTH, ESSIVE]);
    addenda_u16_vector(&mut metadata, &[LANES as u16]);
    metadata.extend([COMITATIVE, STORAGE_PART, STORAGE_MODULE, DEFINITION]);
    addenda_sentence(&mut codelets, &metadata);

    let mut bytes = Vec::with_capacity(byte_length);
    for value in &values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for chunk in bytes.chunks(PAYLOAD_WORDS * 2) {
        let mut codelet = [0u16; WORDS];
        for (index, byte) in chunk.iter().enumerate() {
            codelet[1 + index / 2] |= u16::from(*byte) << ((index % 2) * 8);
        }
        codelets.push(codelet);
    }

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::implement_cluster(&decoded)?;
    if return_index {
        let [PyacValue::Unsigned(index)] = output.as_slice() else {
            return Err(io::Error::other(format!(
                "CPU float64 storage argmin returned unexpected values: {output:?}"
            ))
            .into());
        };
        if *index != 65_533 {
            return Err(io::Error::other(format!(
                "CPU float64 storage argmin returned {index}, expected first tie at 65,533"
            ))
            .into());
        }
        Ok((pack, json!({"type": "unsigned", "value": index})))
    } else {
        let [PyacValue::Float64(bits)] = output.as_slice() else {
            return Err(io::Error::other(format!(
                "CPU float64 storage minimum returned unexpected values: {output:?}"
            ))
            .into());
        };
        if f64::from_bits(*bits) != -100.0 {
            return Err(io::Error::other(format!(
                "CPU float64 storage minimum returned {}, expected -100",
                f64::from_bits(*bits)
            ))
            .into());
        }
        Ok((pack, json!({"type": "float64", "value": -100.0})))
    }
}
