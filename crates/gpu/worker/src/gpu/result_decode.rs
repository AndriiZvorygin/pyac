use super::*;
use pyac::{PyacValue, VectorElements};

#[derive(Debug)]
pub(super) struct DecodedSectionResult {
    pub(super) section_index: usize,
    pub(super) name_words: Vec<u32>,
    pub(super) completion_order: usize,
    pub(super) value: PyacValue,
}

fn decode_value(kind: u32, length: usize, data: &[u32]) -> Result<PyacValue, String> {
    let scalar = |value| {
        if length != 1 {
            Err(format!("scalar result has invalid length {length}"))
        } else {
            Ok(value)
        }
    };
    match kind {
        pyac_vliw_core::VALUE_UNSIGNED => scalar(PyacValue::Unsigned(u64::from(data[0]))),
        pyac_vliw_core::VALUE_SIGNED => scalar(PyacValue::Signed(i64::from(data[0] as i32))),
        pyac_vliw_core::VALUE_FLOAT32 => scalar(PyacValue::Float32(data[0])),
        pyac_vliw_core::VALUE_FLOAT64 => scalar(PyacValue::Float64(
            u64::from(data[0]) | (u64::from(data[1]) << 32),
        )),
        pyac_vliw_core::VALUE_FIXED16 => scalar(PyacValue::Fixed16(data[0] as u16)),
        pyac_vliw_core::VALUE_BOOLEAN => scalar(PyacValue::Boolean(data[0] != 0)),
        pyac_vliw_core::VALUE_VECTOR_U16 if length <= data.len() => Ok(PyacValue::Vector(
            VectorElements::Numbers(data[..length].iter().map(|value| *value as u16).collect()),
        )),
        pyac_vliw_core::VALUE_VECTOR_U32 if length <= data.len() => Ok(PyacValue::Vector(
            VectorElements::Numbers32(data[..length].to_vec()),
        )),
        pyac_vliw_core::VALUE_VECTOR_BOOL if length <= data.len() => Ok(PyacValue::Vector(
            VectorElements::Booleans(data[..length].iter().map(|value| *value != 0).collect()),
        )),
        pyac_vliw_core::VALUE_VECTOR_FLOAT32 if length <= data.len() => Ok(PyacValue::Vector(
            VectorElements::Float32(data[..length].to_vec()),
        )),
        pyac_vliw_core::VALUE_VECTOR_FLOAT64 if length <= data.len() / 2 => {
            Ok(PyacValue::Vector(VectorElements::Float64(
                data[..length * 2]
                    .chunks_exact(2)
                    .map(|pair| u64::from(pair[0]) | (u64::from(pair[1]) << 32))
                    .collect(),
            )))
        }
        _ => Err(format!(
            "unsupported or malformed GPU result kind {kind} length {length}"
        )),
    }
}

pub(super) fn decode_programlet_result(
    codelet_count: usize,
    output: &[u32],
) -> Result<Vec<PyacValue>, String> {
    if output.len() < RESULT_STRIDE {
        return Err("programlet: GPU result is truncated".to_owned());
    }
    if output[1] != 0 {
        return Err(format!("programlet: {}", pyac::computerProgram_error(output[1])));
    }
    if output[3] as usize != codelet_count {
        return Err(format!(
            "programlet: invalid GPU result record (kind={}, length={}, consumed={}, expected={codelet_count})",
            output[0], output[2], output[3]
        ));
    }
    let value = decode_value(output[0], output[2] as usize, &output[4..])?;
    Ok(vec![value])
}

pub(super) fn decode_section_records(
    section_count: usize,
    output: &[u32],
) -> Result<Vec<DecodedSectionResult>, String> {
    decode_section_records_with_storage(section_count, output, &[], &[], &[], &[])
}

pub(super) fn decode_section_records_with_storage(
    section_count: usize,
    output: &[u32],
    layouts: &[super::pack_io::SectionWorkingStorageLayout],
    all_bindings: &[pyac_vliw_core::WorkingStorageBinding],
    all_names: &[u32],
    all_payload: &[u32],
) -> Result<Vec<DecodedSectionResult>, String> {
    if output.len() < section_count * SECTION_RESULT_STRIDE {
        return Err("sectioned programlet: GPU result buffer is truncated".to_owned());
    }

    let mut records = Vec::with_capacity(section_count);
    for completion_order in 0..section_count {
        let record_start = completion_order * SECTION_RESULT_STRIDE;
        let section_index = output[record_start] as usize;
        let name_length = output[record_start + 1] as usize;
        let codelet_count = output[record_start + 3] as usize;
        if section_index >= section_count
            || name_length == 0
            || name_length > MAX_SECTION_NAME_WORDS
            || codelet_count == 0
        {
            return Err(format!(
                "sectioned programlet: invalid result metadata at completion slot {completion_order}"
            ));
        }
        let name_words = output[record_start + 4..record_start + 4 + name_length].to_vec();
        let result_start = record_start + 4 + MAX_SECTION_NAME_WORDS;
        let result = &output[result_start..result_start + RESULT_STRIDE];
        if result[1] != 0 {
            return Err(format!(
                "sectioned programlet {section_index} ({name_words:04x?}): {}",
                pyac::computerProgram_error(result[1])
            ));
        }
        if result[3] as usize != codelet_count {
            return Err(format!(
                "sectioned programlet {section_index}: invalid result record (kind={}, length={}, consumed={}, expected={codelet_count})",
                result[0], result[2], result[3]
            ));
        }
        let value = if result[0] == pyac_vliw_core::VALUE_STORAGE_REFERENCE {
            let layout = layouts.get(section_index).ok_or_else(|| {
                format!("sectioned programlet {section_index}: working-storage layout missing")
            })?;
            let binding_end = (layout.binding_start as usize)
                .checked_add(layout.binding_count as usize)
                .ok_or("section working-storage binding range overflow")?;
            let names_end = (layout.names_start as usize)
                .checked_add(layout.names_count as usize)
                .ok_or("section working-storage name range overflow")?;
            let payload_end = (layout.payload_start as usize)
                .checked_add(layout.payload_words as usize)
                .ok_or("section working-storage payload range overflow")?;
            let bindings = all_bindings
                .get(layout.binding_start as usize..binding_end)
                .ok_or("section working-storage bindings are outside their table")?;
            let names = all_names
                .get(layout.names_start as usize..names_end)
                .ok_or("section working-storage names are outside their table")?;
            let payload = all_payload
                .get(layout.payload_start as usize..payload_end)
                .ok_or("section working-storage payload is outside its buffer")?;
            decode_working_storage_reference(codelet_count, result, bindings, names, payload)
                .map_err(|error| format!("sectioned programlet {section_index}: {error}"))?
        } else {
            decode_value(result[0], result[2] as usize, &result[4..])
                .map_err(|error| format!("sectioned programlet {section_index}: {error}"))?
        };
        records.push(DecodedSectionResult {
            section_index,
            name_words,
            completion_order,
            value,
        });
    }
    Ok(records)
}

fn decode_working_storage_reference(
    codelet_count: usize,
    output: &[u32],
    bindings: &[pyac_vliw_core::WorkingStorageBinding],
    names: &[u32],
    payload: &[u32],
) -> Result<PyacValue, String> {
    if output.len() < RESULT_STRIDE || output[2] != 1 || output[3] as usize != codelet_count {
        return Err("invalid working-storage result record".to_owned());
    }
    let binding_index = output[4] as usize;
    let length = output[5] as usize;
    let binding = bindings
        .get(binding_index)
        .ok_or("unknown working-storage binding")?;
    if binding.value_kind != pyac_vliw_core::VALUE_VECTOR_FLOAT32
        || binding.length as usize != length
    {
        return Err("malformed working-storage reference".to_owned());
    }
    let name_start = binding.name_offset as usize;
    let name_end = name_start
        .checked_add(binding.name_length as usize)
        .ok_or("working-storage name offset overflow")?;
    if name_end > names.len() {
        return Err("working-storage name is outside its section table".to_owned());
    }
    let payload_start = binding.payload_offset as usize;
    let payload_end = payload_start
        .checked_add(length)
        .ok_or("working-storage payload offset overflow")?;
    let values = payload
        .get(payload_start..payload_end)
        .ok_or("working-storage result is outside its section payload")?;
    Ok(PyacValue::Vector(pyac::VectorElements::Float32(
        values.to_vec(),
    )))
}
