use super::*;

pub(super) struct PreparedPack<'a> {
    pub(super) executable_codelets: &'a [[u16; pyac::WORDS_PER_CODELET]],
    pub(super) input_words: &'a [u16],
    pub(super) section_words: Vec<u32>,
    pub(super) dispatch_words: Vec<u32>,
    pub(super) storage_descriptors: Vec<u32>,
    pub(super) storage_names: Vec<u32>,
    pub(super) storage_payload: Vec<u32>,
    pub(super) working_storage_bindings: Vec<pyac_vliw_core::WorkingStorageBinding>,
    pub(super) working_storage_binding_count: usize,
    pub(super) working_storage_names: Vec<u32>,
    pub(super) working_storage_name_count: usize,
    pub(super) working_storage_payload: Vec<u32>,
    pub(super) section_working_storage: Vec<SectionWorkingStorageLayout>,
    pub(super) section_count: usize,
    pub(super) programlet: bool,
    pub(super) parallel_loop: Option<pyac_vliw_core::ProgramletLoopPlan>,
    pub(super) section_parallel_loop: Option<pyac_vliw_core::ProgramletLoopPlan>,
    pub(super) result_records: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SectionWorkingStorageLayout {
    pub(super) binding_start: u32,
    pub(super) binding_count: u32,
    pub(super) names_start: u32,
    pub(super) names_count: u32,
    pub(super) payload_start: u32,
    pub(super) payload_words: u32,
}

pub(super) fn prepare_pack(
    codelets: &[[u16; pyac::WORDS_PER_CODELET]],
) -> Result<PreparedPack<'_>, String> {
    let storage = pyac::preparation_storage_section(codelets).map_err(|error| error.to_string())?;
    let executable_count = storage.executable_codelet_count;
    let executable_codelets = &codelets[..executable_count];
    let input_words = executable_codelets.as_flattened();
    let sectioned = pyac_vliw_core::has_programlet_section_header(input_words, executable_count);
    let mut section_descriptors = if sectioned {
        vec![pyac_vliw_core::ProgramletSection::EMPTY; executable_count]
    } else {
        Vec::new()
    };
    let mut section_name_slots = vec![
        0;
        section_descriptors.len().checked_mul(2).ok_or_else(|| {
            "programlet section-name index exceeds addressable memory".to_owned()
        })?
    ];
    let section_count = if sectioned {
        match pyac_vliw_core::scan_numeric_programlet_sections(
            input_words,
            executable_count,
            &mut section_descriptors,
            &mut section_name_slots,
        ) {
            Ok(count) => count,
            Err(error) => {
                return Err(format!(
                    "malformed VLIW section packet (core error {error})"
                ));
            }
        }
    } else {
        0
    };
    let programlet =
        !sectioned && pyac_vliw_core::is_numeric_programlet(input_words, executable_count);
    let mut working_storage_bindings = Vec::new();
    let mut working_storage_names = Vec::new();
    let mut working_storage_payload = Vec::new();
    let mut section_working_storage = Vec::with_capacity(section_count);
    if programlet {
        let mut bindings = vec![
            pyac_vliw_core::WorkingStorageBinding::EMPTY;
            pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS
        ];
        let mut names = vec![0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
        let (binding_count, name_count, payload_words) =
            pyac_vliw_core::discover_programlet_working_storage(
                input_words,
                0,
                executable_count,
                &mut bindings,
                &mut names,
            )
            .map_err(|error| {
                format!("malformed programlet working storage (core error {error})")
            })?;
        working_storage_bindings.extend_from_slice(&bindings[..binding_count]);
        working_storage_names.extend_from_slice(&names[..name_count]);
        working_storage_payload.resize(payload_words, 0);
    } else if sectioned {
        for section in &section_descriptors[..section_count] {
            let mut bindings = [pyac_vliw_core::WorkingStorageBinding::EMPTY;
                pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS];
            let mut names = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
            let (binding_count, name_count, payload_words) =
                pyac_vliw_core::discover_programlet_working_storage(
                    input_words,
                    section.codelet_start as usize,
                    section.codelet_count as usize,
                    &mut bindings,
                    &mut names,
                )
                .map_err(|error| {
                    format!(
                        "malformed section {} working storage (core error {error})",
                        section_working_storage.len()
                    )
                })?;
            let binding_start = working_storage_bindings.len();
            let names_start = working_storage_names.len();
            let payload_start = working_storage_payload.len();
            working_storage_bindings.extend_from_slice(&bindings[..binding_count]);
            working_storage_names.extend_from_slice(&names[..name_count]);
            working_storage_payload.resize(payload_start + payload_words, 0);
            section_working_storage.push(SectionWorkingStorageLayout {
                binding_start: u32::try_from(binding_start)
                    .map_err(|_| "section working-storage binding offset overflow")?,
                binding_count: u32::try_from(binding_count)
                    .map_err(|_| "section working-storage binding count overflow")?,
                names_start: u32::try_from(names_start)
                    .map_err(|_| "section working-storage name offset overflow")?,
                names_count: u32::try_from(name_count)
                    .map_err(|_| "section working-storage name count overflow")?,
                payload_start: u32::try_from(payload_start)
                    .map_err(|_| "section working-storage payload offset overflow")?,
                payload_words: u32::try_from(payload_words)
                    .map_err(|_| "section working-storage payload length overflow")?,
            });
        }
    }
    let working_storage_binding_count = working_storage_bindings.len();
    let working_storage_name_count = working_storage_names.len();
    working_storage_bindings.resize(
        working_storage_binding_count.max(1),
        pyac_vliw_core::WorkingStorageBinding::EMPTY,
    );
    working_storage_names.resize(working_storage_name_count.max(1), 0);
    working_storage_payload.resize(working_storage_payload.len().max(1), 0);
    let result_records = if sectioned {
        section_count
            .checked_mul(SECTION_RESULT_STRIDE)
            .ok_or_else(|| "section result size overflows address space".to_owned())?
    } else if programlet {
        RESULT_STRIDE
    } else {
        executable_count * RESULT_STRIDE
    };
    let dispatch_words = prepare_dispatch_words(
        input_words,
        programlet,
        &section_descriptors[..section_count],
    )?;
    #[cfg(feature = "cuda")]
    let parallel_loop = if programlet {
        let storage_view = pyac_vliw_core::StorageView::new(
            &storage.descriptors,
            &storage.names,
            &storage.payload,
        );
        let working_view = pyac_vliw_core::WorkingStorageView::new(
            &working_storage_bindings[..working_storage_binding_count],
            &working_storage_names[..working_storage_name_count],
            &mut working_storage_payload,
        );
        pyac_vliw_core::plan_parallel_programlet_loop(
            input_words,
            0,
            executable_count,
            &dispatch_words,
            0,
            &storage_view,
            &working_view,
        )
        .map_err(|error| {
            format!("could not analyze programlet loop effects (core error {error})")
        })?
    } else {
        None
    };
    #[cfg(not(feature = "cuda"))]
    let parallel_loop = None;
    #[cfg(feature = "cuda")]
    let section_parallel_loop = if sectioned {
        let storage_view = pyac_vliw_core::StorageView::new(
            &storage.descriptors,
            &storage.names,
            &storage.payload,
        );
        plan_shared_section_loop(
            input_words,
            &section_descriptors[..section_count],
            &dispatch_words,
            &storage_view,
            &section_working_storage,
            &working_storage_bindings[..working_storage_binding_count],
            &working_storage_names[..working_storage_name_count],
            &mut working_storage_payload,
        )?
    } else {
        None
    };
    #[cfg(not(feature = "cuda"))]
    let section_parallel_loop = None;
    let section_descriptor_words = section_count
        .max(1)
        .checked_mul(SECTION_DESCRIPTOR_STRIDE)
        .ok_or_else(|| "section descriptor size overflows address space".to_owned())?;
    let mut section_words = Vec::with_capacity(section_descriptor_words);
    for (section_index, section) in section_descriptors[..section_count].iter().enumerate() {
        section_words.push(section.codelet_start);
        section_words.push(section.codelet_count);
        section_words.push(section.name_length);
        section_words.extend_from_slice(&section.name_words);
        let layout = section_working_storage
            .get(section_index)
            .copied()
            .unwrap_or_default();
        section_words.extend([
            layout.binding_start,
            layout.binding_count,
            layout.names_start,
            layout.names_count,
            layout.payload_start,
            layout.payload_words,
        ]);
    }
    if section_words.is_empty() {
        section_words.push(0);
    }

    Ok(PreparedPack {
        executable_codelets,
        input_words,
        section_words,
        dispatch_words,
        storage_descriptors: storage.descriptors,
        storage_names: storage.names,
        storage_payload: storage.payload,
        working_storage_bindings,
        working_storage_binding_count,
        working_storage_names,
        working_storage_name_count,
        working_storage_payload,
        section_working_storage,
        section_count,
        programlet,
        parallel_loop,
        section_parallel_loop,
        result_records,
    })
}

#[cfg(feature = "cuda")]
fn plan_shared_section_loop(
    input_words: &[u16],
    sections: &[pyac_vliw_core::ProgramletSection],
    directories: &[u32],
    storage: &pyac_vliw_core::StorageView<'_>,
    layouts: &[SectionWorkingStorageLayout],
    all_bindings: &[pyac_vliw_core::WorkingStorageBinding],
    all_names: &[u32],
    all_payload: &mut [u32],
) -> Result<Option<pyac_vliw_core::ProgramletLoopPlan>, String> {
    let mut common: Option<pyac_vliw_core::ProgramletLoopPlan> = None;
    for (index, section) in sections.iter().enumerate() {
        let Some(layout) = layouts.get(index) else {
            return Err(format!("section {index} has no working-storage layout"));
        };
        let range = |start: u32, length: u32, limit: usize, label: &str| {
            let start = start as usize;
            let end = start
                .checked_add(length as usize)
                .ok_or_else(|| format!("section {index} {label} range overflows"))?;
            if end > limit {
                return Err(format!("section {index} {label} range exceeds its table"));
            }
            Ok::<_, String>(start..end)
        };
        let bindings = range(
            layout.binding_start,
            layout.binding_count,
            all_bindings.len(),
            "binding",
        )?;
        let names = range(
            layout.names_start,
            layout.names_count,
            all_names.len(),
            "name",
        )?;
        let payload = range(
            layout.payload_start,
            layout.payload_words,
            all_payload.len(),
            "payload",
        )?;
        let directory_offset = index
            .checked_mul(pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS)
            .ok_or_else(|| "section dispatch offset overflows address space".to_owned())?;
        let working = pyac_vliw_core::WorkingStorageView::new(
            &all_bindings[bindings],
            &all_names[names],
            &mut all_payload[payload],
        );
        let plan = pyac_vliw_core::plan_parallel_programlet_loop(
            input_words,
            section.codelet_start as usize,
            section.codelet_count as usize,
            directories,
            directory_offset,
            storage,
            &working,
        )
        .map_err(|error| {
            format!("could not analyze section {index} loop effects (core error {error})")
        })?;
        let Some(plan) = plan else {
            return Ok(None);
        };
        if common.is_some_and(|prior| prior != plan) {
            return Ok(None);
        }
        common = Some(plan);
    }
    Ok(common)
}

pub(super) fn decode_pack_result(
    codelets: &[[u16; pyac::WORDS_PER_CODELET]],
    output: &[u32],
    section_count: usize,
    programlet: bool,
    backend: &str,
    device: &str,
    timings: &mut GpuExecutionTiming,
    working_storage: Option<(&[pyac_vliw_core::WorkingStorageBinding], &[u32], &[u32])>,
    section_working_storage: Option<&[SectionWorkingStorageLayout]>,
) -> Result<Value, String> {
    let sectioned = section_count > 0;
    let result_decode_started = Instant::now();
    let decode_result = (|| {
        let section_records = if sectioned {
            let records = match (section_working_storage, working_storage) {
                (Some(layouts), Some((bindings, names, payload))) => {
                    decode_section_records_with_storage(
                        section_count,
                        output,
                        layouts,
                        bindings,
                        names,
                        payload,
                    )?
                }
                _ => decode_section_records(section_count, output)?,
            };
            Some(records)
        } else {
            None
        };
        let values = if let Some(records) = &section_records {
            records.iter().map(|record| record.value.clone()).collect()
        } else if programlet {
            if output[0] == pyac_vliw_core::VALUE_STORAGE_REFERENCE {
                let (bindings, names, payload) = working_storage
                    .ok_or("programlet returned working storage without a host payload")?;
                decode_programlet_storage_reference(
                    codelets.len(),
                    output,
                    bindings,
                    names,
                    payload,
                )?
            } else {
                decode_programlet_result(codelets.len(), output)?
            }
        } else {
            decode_results(codelets, output)?
        };
        Ok::<_, String>((section_records, values))
    })();
    timings.result_decode_ms = result_decode_started.elapsed().as_secs_f64() * 1000.0;
    let (section_records, values) = decode_result?;
    let section_json = section_records.as_ref().map(|records| {
        records
            .iter()
            .map(|record| {
                json!({
                    "sectionIndex": record.section_index,
                    "nameWords": record.name_words,
                    "completionOrder": record.completion_order,
                    "value": value_json(&record.value),
                })
            })
            .collect::<Vec<_>>()
    });

    let mut response = json!({
        "ok": true,
        "backend": backend,
        "device": device,
        "values": values.iter().map(value_json).collect::<Vec<_>>(),
    });
    if let Some(section_json) = section_json {
        response["sections"] = Value::Array(section_json);
        response["completionOrder"] = Value::Array(
            section_records
                .as_ref()
                .expect("section records exist for section packets")
                .iter()
                .map(|record| Value::from(record.section_index as u64))
                .collect(),
        );
    }
    Ok(response)
}

fn decode_programlet_storage_reference(
    codelet_count: usize,
    output: &[u32],
    bindings: &[pyac_vliw_core::WorkingStorageBinding],
    names: &[u32],
    payload: &[u32],
) -> Result<Vec<pyac::PyacValue>, String> {
    use pyac::{PyacValue, VectorElements};

    if output.len() < RESULT_STRIDE {
        return Err("programlet: GPU result is truncated".to_owned());
    }
    if output[1] != 0 {
        return Err(format!(
            "programlet: shared VLIW runtime error {}",
            output[1]
        ));
    }
    if output[2] != 1 || output[3] as usize != codelet_count {
        return Err(format!(
            "programlet: invalid working-storage result record (length={}, consumed={}, expected={codelet_count})",
            output[2], output[3]
        ));
    }
    let binding_index = output[4] as usize;
    let length = output[5] as usize;
    let binding = bindings
        .get(binding_index)
        .ok_or("programlet returned an unknown working-storage binding")?;
    if binding.value_kind != pyac_vliw_core::VALUE_VECTOR_FLOAT32
        || binding.length as usize != length
    {
        return Err("programlet returned a malformed working-storage reference".to_owned());
    }
    let name_start = binding.name_offset as usize;
    let name_end = name_start
        .checked_add(binding.name_length as usize)
        .ok_or("working-storage name offset overflow")?;
    if name_end > names.len() {
        return Err("working-storage name is outside its name table".to_owned());
    }
    let payload_start = binding.payload_offset as usize;
    let payload_end = payload_start
        .checked_add(length)
        .ok_or("working-storage payload offset overflow")?;
    let values = payload
        .get(payload_start..payload_end)
        .ok_or("working-storage result is outside its payload")?;
    Ok(vec![PyacValue::Vector(VectorElements::Float32(
        values.to_vec(),
    ))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_cuda_input_borrows_packed_words_without_widening() {
        let codelets = [[0x1234u16; pyac::WORDS_PER_CODELET]; 2];
        let prepared = prepare_pack(&codelets).expect("valid packet shape");
        let source = codelets.as_flattened();

        assert_eq!(prepared.input_words.len(), source.len());
        assert_eq!(
            std::mem::size_of_val(prepared.input_words),
            source.len() * 2
        );
        assert_eq!(prepared.input_words.as_ptr(), source.as_ptr());
        assert_eq!(prepared.input_words, source);
    }

    #[test]
    fn storage_reference_result_reads_the_named_working_payload() {
        let bindings = [pyac_vliw_core::WorkingStorageBinding {
            name_offset: 0,
            name_length: 1,
            value_kind: pyac_vliw_core::VALUE_VECTOR_FLOAT32,
            length: 3,
            payload_offset: 1,
        }];
        let names = [0x4930];
        let payload = [0, 1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits()];
        let mut output = vec![0; RESULT_STRIDE];
        output[0] = pyac_vliw_core::VALUE_STORAGE_REFERENCE;
        output[2] = 1;
        output[3] = 6;
        output[4] = 0;
        output[5] = 3;

        let values =
            decode_programlet_storage_reference(6, &output, &bindings, &names, &payload).unwrap();

        assert_eq!(
            values,
            [pyac::PyacValue::Vector(pyac::VectorElements::Float32(
                vec![1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits()]
            ))]
        );
    }
}
