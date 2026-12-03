use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use pyac::PyacValue;
use pyac::dictionary::{
    DictionaryFileReader, assemble_parts, companion_index_path, encode_dictionary_with_index,
    is_glyph_source, parse_glyph_source, parse_source, read_volume,
};
use serde_json::{Value, json};

#[path = "pyac_dictionary/checks.rs"]
mod checks;
#[path = "pyac_dictionary/query.rs"]
mod query;
#[path = "pyac_dictionary/source.rs"]
mod source;

fn usage() -> &'static str {
    "usage:\n  pyac-dictionary compile <source.pya|parts-directory> <volume.pyac>  # source in, volume out.\n  pyac-dictionary apportion <volume.pyac> <directory>  # volume out to glyph source files.\n  pyac-dictionary examine <volume.pyac>\n  pyac-dictionary surface <volume.pyac> <language> <surface>\n  pyac-dictionary surface-entries <volume.pyac> <language> <surface>\n  pyac-dictionary source <volume.pyac> <dataset> <release> <identifier>\n  pyac-dictionary source-entries <volume.pyac> <dataset> <release> <identifier>\n  pyac-dictionary relation <volume.pyac> <dataset> <release> <identifier> <relation>\n  pyac-dictionary definition-search <volume.pyac> <language> <query>\n  pyac-dictionary key <volume.pyac> <hnuc[,hnuc...]>\n  pyac-dictionary entry <volume.pyac> <hnuc[,hnuc...]>\n  pyac-dictionary decode <volume.pyac> [out.pya] [--glyph]  # the inverse of compile: the volume as source text.\n  pyac-dictionary verify <volume.pyac>  # every canonical key must read back.\n  pyac-dictionary export <volume.pyac>  # every key with its English forms.\n  pyac-dictionary parity-probe  # emit CPU references for scalar, dependency, section, and vector/storage CUDA fixtures.\n  pyac-dictionary criterion <volume.pyac> <iterations> surface <language> <surface>"
}

fn binary_bytes() -> io::Result<u64> {
    Ok(fs::metadata(env::current_exe()?)?.len())
}

fn parse_key(value: &str) -> Result<Vec<u16>, String> {
    let key = value
        .split(',')
        .map(|word| {
            let word = word.trim().trim_start_matches("0x");
            u16::from_str_radix(word, 16).map_err(|_| format!("invalid HNUC word: {word}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if key.is_empty() {
        return Err("Pyac key must contain at least one HNUC word".into());
    }
    Ok(key)
}
/// Read the flat glyph source tree. Non-source files are not inputs; every `.pya`
/// file is source and is classified by filename.
fn assemble_parts_directory(directory: &Path) -> io::Result<String> {
    let mut files = std::collections::BTreeMap::new();
    for item in fs::read_dir(directory)? {
        let item = item?;
        if !item.file_type()?.is_file() {
            continue;
        }
        let Some(name) = item.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.ends_with(".en.pya") {
            return Err(io::Error::other(format!(
                "English-form source is retired from the dictionary directory: {name}"
            )));
        }
        if name.ends_with(".pya") {
            files.insert(name, fs::read_to_string(item.path())?);
        }
    }
    assemble_parts(&files).map_err(|error| io::Error::other(error.to_string()))
}

/// Turn a parsed source directly into a volume.
///
/// `compile` parses source and calls this. There is no intermediate JSON: source
/// is the intermediate form, and it round-trips.
fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = PathBuf::from(path);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("pyac");
    temporary.set_extension(format!("{extension}.tmp-{}", std::process::id()));
    let result = (|| {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// The throughput benchmark measures indexed v8/v9 volumes; prior profiles are
/// refused rather than routed through compatibility scans.
fn benchmark_guard_reason(profile_version: &str) -> Option<&'static str> {
    if matches!(
        profile_version,
        "pyac-vliw-dictionary/8" | "pyac-vliw-dictionary/9"
    ) {
        return None;
    }
    Some("dictionary throughput benchmark requires an indexed v8 or v9 volume")
}

fn open_reader(path: &Path) -> Result<DictionaryFileReader<File>, Box<dyn std::error::Error>> {
    Ok(DictionaryFileReader::open_with_index(path)?)
}

fn parity_probe() -> Result<Value, Box<dyn std::error::Error>> {
    let pack_bytes = pyac::encode_pack(&[pyac::GOLDEN_NUMERIC_PLUS_CODELET])?;
    let pack = pyac::decode_pack(&pack_bytes)?;
    let values = pyac::execute_pack(&pack)?;
    let [pyac::PyacValue::Unsigned(value)] = values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU parity probe returned unexpected values: {values:?}"
        ))
        .into());
    };
    let pack_hex = pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    let dependency_codelets = dependency_scheduler_probe_codelets();
    let dependency_pack_bytes = pyac::encode_pack(&dependency_codelets)?;
    let dependency_pack = pyac::decode_pack(&dependency_pack_bytes)?;
    let dependency_values = pyac::execute_pack(&dependency_pack)?;
    let dependency_parallel_values = pyac::execute_pack_with_parallelism(&dependency_pack, 4)?;
    let dependency_sequential_values = pyac::execute_pack_sequential(&dependency_pack)?;
    if dependency_values != dependency_parallel_values
        || dependency_parallel_values != dependency_sequential_values
    {
        return Err(io::Error::other(
            "CPU dependency-wave execution differs from default or source-order execution",
        )
        .into());
    }
    let [pyac::PyacValue::Unsigned(dependency_value)] = dependency_values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU dependency scheduler probe returned unexpected values: {dependency_values:?}"
        ))
        .into());
    };
    if *dependency_value != 9 {
        return Err(io::Error::other(format!(
            "CPU dependency scheduler probe returned {dependency_value}, expected 9"
        ))
        .into());
    }
    let dependency_pack_hex = dependency_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    let sections_codelets = section_scheduler_probe_codelets();
    let sections_pack_bytes = pyac::encode_pack(&sections_codelets)?;
    let sections_pack = pyac::decode_pack(&sections_pack_bytes)?;
    let section_records = pyac::execute_pack_sections(&sections_pack)?;
    if section_records.len() != 2 {
        return Err(io::Error::other(format!(
            "CPU section parity probe returned {} sections, expected 2",
            section_records.len()
        ))
        .into());
    }
    let mut sections_result = serde_json::Map::new();
    for section in section_records {
        let pyac::PyacValue::Unsigned(value) = section.value else {
            return Err(io::Error::other(format!(
                "CPU section parity probe returned an unexpected value: {:?}",
                section.value
            ))
            .into());
        };
        sections_result.insert(
            section.section_index.to_string(),
            json!({ "type": "unsigned", "value": value }),
        );
    }
    let sections_pack_hex = sections_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let vector_lane_codelets = vector_lane_worker_probe_codelets();
    let vector_lane_pack_bytes = pyac::encode_pack(&vector_lane_codelets)?;
    let vector_lane_pack = pyac::decode_pack(&vector_lane_pack_bytes)?;
    let vector_lane_values = pyac::execute_pack(&vector_lane_pack)?;
    let [pyac::PyacValue::Vector(pyac::literal::VectorElements::Float32(lanes))] =
        vector_lane_values.as_slice()
    else {
        return Err(io::Error::other(format!(
            "CPU vector-lane probe returned unexpected values: {vector_lane_values:?}"
        ))
        .into());
    };
    let vector_lane_result = json!({
        "type": "vector",
        "elementType": "float32",
        "values": lanes.iter().map(|bits| f32::from_bits(*bits)).collect::<Vec<_>>()
    });
    let vector_lane_pack_hex = vector_lane_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let vector_dependency_codelets = vector_dependency_probe_codelets();
    let vector_dependency_pack_bytes = pyac::encode_pack(&vector_dependency_codelets)?;
    let vector_dependency_pack = pyac::decode_pack(&vector_dependency_pack_bytes)?;
    let vector_dependency_values = pyac::execute_pack(&vector_dependency_pack)?;
    let vector_dependency_parallel_values =
        pyac::execute_pack_with_parallelism(&vector_dependency_pack, 4)?;
    let vector_dependency_sequential_values =
        pyac::execute_pack_sequential(&vector_dependency_pack)?;
    if vector_dependency_values != vector_dependency_parallel_values
        || vector_dependency_parallel_values != vector_dependency_sequential_values
    {
        return Err(io::Error::other(
            "CPU vector dependency-wave execution differs from default or source-order execution",
        )
        .into());
    }
    let [pyac::PyacValue::Vector(pyac::literal::VectorElements::Float32(vector_dependency_lanes))] =
        vector_dependency_values.as_slice()
    else {
        return Err(io::Error::other(format!(
            "CPU vector dependency probe returned unexpected values: {vector_dependency_values:?}"
        ))
        .into());
    };
    let expected_vector_dependency = [7.0, 6.0, 0.75, 18.0];
    if vector_dependency_lanes
        .iter()
        .map(|bits| f32::from_bits(*bits))
        .ne(expected_vector_dependency)
    {
        return Err(io::Error::other(format!(
            "CPU vector dependency probe returned {:?}, expected {expected_vector_dependency:?}",
            vector_dependency_lanes
                .iter()
                .map(|bits| f32::from_bits(*bits))
                .collect::<Vec<_>>()
        ))
        .into());
    }
    let vector_dependency_result = json!({
        "type": "vector",
        "elementType": "float32",
        "values": vector_dependency_lanes
            .iter()
            .map(|bits| f32::from_bits(*bits))
            .collect::<Vec<_>>()
    });
    let (vector_dependency_waves, vector_dependency_actions) =
        execute_vector_dependency_probe_scheduled(
            &vector_dependency_pack,
            vector_dependency_lanes,
        )?;
    let vector_dependency_pack_hex = vector_dependency_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let vector_f64_lane_codelets = vector_f64_lane_probe_codelets(2.0);
    let vector_f64_lane_pack_bytes = pyac::encode_pack(&vector_f64_lane_codelets)?;
    let vector_f64_lane_pack = pyac::decode_pack(&vector_f64_lane_pack_bytes)?;
    let vector_f64_lane_values = pyac::execute_pack(&vector_f64_lane_pack)?;
    let [pyac::PyacValue::Vector(pyac::literal::VectorElements::Float64(lanes))] =
        vector_f64_lane_values.as_slice()
    else {
        return Err(io::Error::other(format!(
            "CPU float64 vector-lane probe returned unexpected values: {vector_f64_lane_values:?}"
        ))
        .into());
    };
    let vector_f64_lane_result = json!({
        "type": "vector",
        "elementType": "float64",
        "values": lanes.iter().map(|bits| f64::from_bits(*bits)).collect::<Vec<_>>()
    });
    let vector_f64_lane_pack_hex = vector_f64_lane_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let vector_f64_divide_by_zero_codelets = vector_f64_lane_probe_codelets(0.0);
    let vector_f64_divide_by_zero_pack_bytes =
        pyac::encode_pack(&vector_f64_divide_by_zero_codelets)?;
    let vector_f64_divide_by_zero_pack = pyac::decode_pack(&vector_f64_divide_by_zero_pack_bytes)?;
    let vector_f64_divide_by_zero_message = pyac::execute_pack(&vector_f64_divide_by_zero_pack)
        .expect_err("float64 vector division by zero must fail")
        .to_string();
    if !vector_f64_divide_by_zero_message.contains("dvis zron") {
        return Err(io::Error::other(format!(
            "CPU float64 division-by-zero probe returned an unlabelled cause: {vector_f64_divide_by_zero_message}"
        ))
        .into());
    }
    let vector_f64_divide_by_zero_pack_hex = vector_f64_divide_by_zero_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let excess_return_pack_hex = return_layout_failure_pack_hex(true)?;
    let inadequate_return_pack_hex = return_layout_failure_pack_hex(false)?;
    let maximum_index_codelets = extremum_probe_codelets(0x327e, [0xa9b2, 0xa831]);
    let maximum_index_pack_bytes = pyac::encode_pack(&maximum_index_codelets).map_err(|error| {
        io::Error::other(format!("maximum-index pack encoding failed: {error}"))
    })?;
    let maximum_index_pack = pyac::decode_pack(&maximum_index_pack_bytes).map_err(|error| {
        io::Error::other(format!("maximum-index pack decoding failed: {error}"))
    })?;
    let maximum_index_values = pyac::execute_pack(&maximum_index_pack).map_err(|error| {
        io::Error::other(format!("maximum-index CPU execution failed: {error}"))
    })?;
    let [pyac::PyacValue::Unsigned(maximum_index)] = maximum_index_values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU maximum-index probe returned unexpected values: {maximum_index_values:?}"
        ))
        .into());
    };
    if *maximum_index != 65_533 {
        return Err(io::Error::other(format!(
            "CPU maximum-index probe returned {maximum_index}, expected first tie at 65,533"
        ))
        .into());
    }
    let maximum_index_pack_hex = maximum_index_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let maximum_value_codelets = extremum_probe_codelets(0xaa6c, [0xa9b2, 0xa831]);
    let maximum_value_pack_bytes = pyac::encode_pack(&maximum_value_codelets).map_err(|error| {
        io::Error::other(format!("maximum-value pack encoding failed: {error}"))
    })?;
    let maximum_value_pack = pyac::decode_pack(&maximum_value_pack_bytes).map_err(|error| {
        io::Error::other(format!("maximum-value pack decoding failed: {error}"))
    })?;
    let maximum_value_values = pyac::execute_pack(&maximum_value_pack).map_err(|error| {
        io::Error::other(format!("maximum-value CPU execution failed: {error}"))
    })?;
    let [pyac::PyacValue::Float32(maximum_bits)] = maximum_value_values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU maximum-value probe returned unexpected values: {maximum_value_values:?}"
        ))
        .into());
    };
    if f32::from_bits(*maximum_bits) != 100.0 {
        return Err(io::Error::other(format!(
            "CPU maximum-value probe returned {}, expected 100",
            f32::from_bits(*maximum_bits)
        ))
        .into());
    }
    let maximum_value_pack_hex = maximum_value_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let minimum_index_codelets = extremum_probe_codelets(0x327e, [0xeb44, 0xa831]);
    let minimum_index_pack_bytes = pyac::encode_pack(&minimum_index_codelets).map_err(|error| {
        io::Error::other(format!("minimum-index pack encoding failed: {error}"))
    })?;
    let minimum_index_pack = pyac::decode_pack(&minimum_index_pack_bytes).map_err(|error| {
        io::Error::other(format!("minimum-index pack decoding failed: {error}"))
    })?;
    let minimum_index_values = pyac::execute_pack(&minimum_index_pack).map_err(|error| {
        io::Error::other(format!("minimum-index CPU execution failed: {error}"))
    })?;
    let [pyac::PyacValue::Unsigned(minimum_index)] = minimum_index_values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU minimum-index probe returned unexpected values: {minimum_index_values:?}"
        ))
        .into());
    };
    if *minimum_index != 65_533 {
        return Err(io::Error::other(format!(
            "CPU minimum-index probe returned {minimum_index}, expected first tie at 65,533"
        ))
        .into());
    }
    let minimum_index_pack_hex = minimum_index_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let minimum_value_codelets = extremum_probe_codelets(0xaa6c, [0xeb44, 0xa831]);
    let minimum_value_pack_bytes = pyac::encode_pack(&minimum_value_codelets).map_err(|error| {
        io::Error::other(format!("minimum-value pack encoding failed: {error}"))
    })?;
    let minimum_value_pack = pyac::decode_pack(&minimum_value_pack_bytes).map_err(|error| {
        io::Error::other(format!("minimum-value pack decoding failed: {error}"))
    })?;
    let minimum_value_values = pyac::execute_pack(&minimum_value_pack).map_err(|error| {
        io::Error::other(format!("minimum-value CPU execution failed: {error}"))
    })?;
    let [pyac::PyacValue::Float32(minimum_bits)] = minimum_value_values.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU minimum-value probe returned unexpected values: {minimum_value_values:?}"
        ))
        .into());
    };
    if f32::from_bits(*minimum_bits) != -100.0 {
        return Err(io::Error::other(format!(
            "CPU minimum-value probe returned {}, expected -100",
            f32::from_bits(*minimum_bits)
        ))
        .into());
    }
    let minimum_value_pack_hex = minimum_value_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (storage_maximum_index_pack_bytes, storage_maximum_index_result) =
        extremum_storage_probe(0x327e, [0xa9b2, 0xa831])?;
    let [PyacValue::Unsigned(storage_maximum_index)] = storage_maximum_index_result.as_slice()
    else {
        return Err(io::Error::other(format!(
            "CPU storage maximum-index probe returned unexpected values: {storage_maximum_index_result:?}"
        ))
        .into());
    };
    if *storage_maximum_index != 65_533 {
        return Err(io::Error::other(format!(
            "CPU storage maximum-index probe returned {storage_maximum_index}, expected first tie at 65,533"
        ))
        .into());
    }
    let storage_maximum_index_pack_hex = storage_maximum_index_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (storage_minimum_value_pack_bytes, storage_minimum_value_result) =
        extremum_storage_probe(0xaa6c, [0xeb44, 0xa831])?;
    let [PyacValue::Float32(storage_minimum_bits)] = storage_minimum_value_result.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU storage minimum-value probe returned unexpected values: {storage_minimum_value_result:?}"
        ))
        .into());
    };
    if f32::from_bits(*storage_minimum_bits) != -100.0 {
        return Err(io::Error::other(format!(
            "CPU storage minimum-value probe returned {}, expected -100",
            f32::from_bits(*storage_minimum_bits)
        ))
        .into());
    }
    let storage_minimum_value_pack_hex = storage_minimum_value_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_lane_pack_bytes, wide_lane_result) = wide_elementwise_storage_probe()?;
    let wide_lane_pack_hex = wide_lane_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_sum_pack_bytes, wide_sum_result) = wide_counted_sum_probe()?;
    let wide_sum_pack_hex = wide_sum_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_sum_pack_bytes, wide_f64_sum_result) = wide_float64_sum_probe()?;
    let wide_f64_sum_pack_hex = wide_f64_sum_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_argmax_pack_bytes, wide_f64_argmax_result) = wide_float64_argmax_probe()?;
    let wide_f64_argmax_pack_hex = wide_f64_argmax_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_minimum_pack_bytes, wide_f64_minimum_result) = wide_float64_minimum_probe()?;
    let wide_f64_minimum_pack_hex = wide_f64_minimum_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_argmin_pack_bytes, wide_f64_argmin_result) = wide_float64_argmin_probe()?;
    let wide_f64_argmin_pack_hex = wide_f64_argmin_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_storage_argmin_pack_bytes, wide_f64_storage_argmin_result) =
        wide_float64_storage_argmin_probe()?;
    let wide_f64_storage_argmin_pack_hex = wide_f64_storage_argmin_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let (wide_f64_storage_minimum_pack_bytes, wide_f64_storage_minimum_result) =
        wide_float64_storage_minimum_probe()?;
    let wide_f64_storage_minimum_pack_hex = wide_f64_storage_minimum_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut probe = json!({
        "result": {"type": "unsigned", "value": value},
        "packHex": pack_hex,
        "dependencyResult": {"type": "unsigned", "value": dependency_value},
        "dependencyPackHex": dependency_pack_hex,
        "sectionsResult": sections_result,
        "sectionsPackHex": sections_pack_hex,
        "vectorLaneResult": vector_lane_result,
        "vectorLanePackHex": vector_lane_pack_hex,
        "vectorF64LaneResult": vector_f64_lane_result,
        "vectorF64LanePackHex": vector_f64_lane_pack_hex,
        "vectorF64DivideByZeroMessage": vector_f64_divide_by_zero_message,
        "vectorF64DivideByZeroPackHex": vector_f64_divide_by_zero_pack_hex,
        "excessReturnPackHex": excess_return_pack_hex,
        "inadequateReturnPackHex": inadequate_return_pack_hex,
        "maximumIndexResult": {"type": "unsigned", "value": maximum_index},
        "maximumIndexPackHex": maximum_index_pack_hex,
        "maximumValueResult": {"type": "float32", "value": f32::from_bits(*maximum_bits)},
        "maximumValuePackHex": maximum_value_pack_hex,
        "minimumIndexResult": {"type": "unsigned", "value": minimum_index},
        "minimumIndexPackHex": minimum_index_pack_hex,
        "minimumValueResult": {"type": "float32", "value": f32::from_bits(*minimum_bits)},
        "minimumValuePackHex": minimum_value_pack_hex,
        "storageMaximumIndexResult": {"type": "unsigned", "value": storage_maximum_index},
        "storageMaximumIndexPackHex": storage_maximum_index_pack_hex,
        "storageMinimumValueResult": {"type": "float32", "value": f32::from_bits(*storage_minimum_bits)},
        "storageMinimumValuePackHex": storage_minimum_value_pack_hex,
        "wideLaneResult": wide_lane_result,
        "wideLanePackHex": wide_lane_pack_hex,
        "wideSumResult": wide_sum_result,
        "wideSumPackHex": wide_sum_pack_hex,
        "wideF64SumResult": wide_f64_sum_result,
        "wideF64SumPackHex": wide_f64_sum_pack_hex,
        "wideF64ArgmaxResult": wide_f64_argmax_result,
        "wideF64ArgmaxPackHex": wide_f64_argmax_pack_hex,
        "wideF64MinimumResult": wide_f64_minimum_result,
        "wideF64MinimumPackHex": wide_f64_minimum_pack_hex,
        "wideF64ArgminResult": wide_f64_argmin_result,
        "wideF64ArgminPackHex": wide_f64_argmin_pack_hex
    });
    probe
        .as_object_mut()
        .expect("parity probe is a JSON object")
        .extend(
            json!({
            "vectorDependencyResult": vector_dependency_result,
            "vectorDependencyPackHex": vector_dependency_pack_hex,
            "vectorDependencyWaves": vector_dependency_waves,
            "vectorDependencyActions": vector_dependency_actions,
            "wideF64StorageArgminResult": wide_f64_storage_argmin_result,
            "wideF64StorageArgminPackHex": wide_f64_storage_argmin_pack_hex,
            "wideF64StorageMinimumResult": wide_f64_storage_minimum_result,
            "wideF64StorageMinimumPackHex": wide_f64_storage_minimum_pack_hex
            })
            .as_object()
            .expect("additional parity probe fields are a JSON object")
            .clone(),
        );
    Ok(probe)
}

fn execute_vector_dependency_probe_scheduled(
    pack: &pyac::PyacPack,
    sequential_values: &[u32],
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    struct ProbeDependencyExecutor {
        action_count: usize,
        wave_count: usize,
    }
    impl pyac_vliw_core::DependencyActionExecutor for ProbeDependencyExecutor {
        fn execute_wave(
            &mut self,
            actions: &[pyac_vliw_core::ProgramletDependencyAction],
            results: &mut [pyac_vliw_core::ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            if actions.len() != results.len() {
                return Err(pyac_vliw_core::ERROR_MALFORMED);
            }
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                if action.kind != pyac_vliw_core::PROGRAMLET_DEPENDENCY_ACTION_VECTOR {
                    return Err(pyac_vliw_core::ERROR_UNSUPPORTED);
                }
                *result = pyac_vliw_core::evaluate_programlet_dependency_action(*action);
                if result.error != 0 {
                    return Err(result.error);
                }
                self.action_count += 1;
            }
            Ok(())
        }

        fn record_dependency_waves(&mut self, wave_count: usize) {
            self.wave_count = wave_count;
        }
    }

    let words = pack.codelets.as_flattened();
    let codelet_count = pack.codelets.len();
    let mut symbols = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = pyac_vliw_core::ProgramletStack::EMPTY;
    let mut scratch = pyac_vliw_core::DependencyExecutionScratch::EMPTY;
    let mut bindings = [pyac_vliw_core::WorkingStorageBinding::EMPTY;
        pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS];
    let mut names = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_count) =
        pyac_vliw_core::discover_programlet_working_storage(
            words,
            0,
            codelet_count,
            &mut bindings,
            &mut names,
        )
        .map_err(pyac::programlet_error)?;
    let mut payload = vec![0; payload_count];
    let mut working_storage = pyac_vliw_core::WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut payload,
    );
    let mut routine_directory = [0; pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    pyac_vliw_core::build_programlet_routine_directory_words(
        words,
        0,
        codelet_count,
        &mut routine_directory,
    )
    .map_err(pyac::programlet_error)?;
    let mut executor = ProbeDependencyExecutor {
        action_count: 0,
        wave_count: 0,
    };
    let result = pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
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
        &mut scratch,
        &mut executor,
    );
    if result.error != 0 {
        let prepared = scratch
            .actions
            .iter()
            .filter(|action| action.kind != 0)
            .map(|action| (action.operator, action.target_slot))
            .collect::<Vec<_>>();
        return Err(io::Error::other(format!(
            "CPU vector dependency scheduler failed after {} actions in {} waves; prepared {:?}: {}",
            executor.action_count,
            executor.wave_count,
            prepared,
            pyac::programlet_error(result.error),
        ))
        .into());
    }
    if result.value_kind != pyac_vliw_core::VALUE_VECTOR_FLOAT32
        || result.length as usize != sequential_values.len()
        || result.values[..sequential_values.len()] != *sequential_values
    {
        return Err(io::Error::other(format!(
            "scheduled CPU vector result {:?} does not match source order {:?}",
            &result.values[..result.length as usize],
            sequential_values
        ))
        .into());
    }
    if executor.wave_count != 2 || executor.action_count != 8 {
        return Err(io::Error::other(format!(
            "CPU vector scheduler dispatched {} actions in {} waves, expected 8 in 2",
            executor.action_count, executor.wave_count
        ))
        .into());
    }
    Ok((executor.wave_count, executor.action_count))
}

/// Run all seven elementwise vector sentences over 65,535 external-storage
/// lanes and return the final working-storage vector for exact CUDA comparison.
fn wide_elementwise_storage_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    const WORDS: usize = pyac::WORDS_PER_CODELET;
    const PAYLOAD_WORDS: usize = WORDS - 1;
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const SOURCE: u16 = 0x313e;
    const DESTINATION: u16 = 0x243e;
    const INSTRUMENTAL: u16 = 0x287e;
    const ESSIVE: u16 = 0x414f;
    const REALIS: u16 = 0x217e;
    const DEONTIC: u16 = 0x295e;
    const DEFINITION: u16 = 0x5217;
    const RETURN: u16 = 0x2d9e;
    const CEREMONY: u16 = 0xe8c9;
    const PARAGRAPH: u16 = 0x4e27;
    const VECTOR: u16 = 0x2ede;
    const FLOAT_CLASS: u16 = 0x4067;
    const FLOAT32_WIDTH: u16 = 0x289e;
    const NAME_MARKER: u16 = 0x225e;
    const NUMBER_QUOTE: u16 = 0x881d;
    const VARIABLE: u16 = 0xc8c4;
    const TEXT_QUOTE: u16 = 0x0e1d;
    const COMITATIVE: u16 = 0x490f;
    const STORAGE_PART: u16 = 0x6a84;
    const STORAGE_MODULE: u16 = 0xec01;
    const ROUTINE_FIRST: u16 = 0xeb0b;
    const ROUTINE_SECOND: u16 = 0x49b3;
    const INPUT: u16 = 0xa8a0;
    const PLUS: u16 = 0x8a64;
    const MULTIPLY: u16 = 0xec90;
    const SUBTRACT: u16 = 0xabd2;
    const DIVIDE: u16 = 0x8893;
    const EXPONENTIAL: u16 = 0x8c29;
    const MAXIMUM: [u16; 2] = [0xa9b2, 0xa831];
    const MINIMUM: [u16; 2] = [0xeb44, 0xa831];
    const LANES: usize = 65_535;

    fn append_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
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
                        | REALIS
                )
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
            let mut codelet = [0; WORDS];
            codelet[0] = u16::from(final_codelet);
            let offset = chunk_index * PAYLOAD_WORDS;
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (index, _) in chunk.iter().enumerate() {
                if boundaries.contains(&(offset + index)) == final_codelet {
                    codelet[0] |= 1 << (index + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut field = kind.to_vec();
        field.extend([NAME_MARKER, root]);
        field
    }

    fn append_u16_vector(tokens: &mut Vec<u16>, values: &[u16]) {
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

    fn append_storage_section(codelets: &mut Vec<[u16; WORDS]>, values: &[f32]) {
        let byte_length = values.len() * 4;
        let mut locator = "wide-exponential-input.bin"
            .encode_utf16()
            .collect::<Vec<_>>();
        let mut metadata = vec![NAME, INPUT, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
        metadata.append(&mut locator);
        metadata.push(SOURCE);
        append_u16_vector(
            &mut metadata,
            &[byte_length as u16, (byte_length >> 16) as u16],
        );
        metadata.extend([INSTRUMENTAL, FLOAT_CLASS, FLOAT32_WIDTH, ESSIVE]);
        append_u16_vector(&mut metadata, &[values.len() as u16]);
        metadata.extend([COMITATIVE, STORAGE_PART, STORAGE_MODULE, DEFINITION]);
        append_sentence(codelets, &metadata);

        let mut bytes = Vec::with_capacity(byte_length);
        for value in values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for chunk in bytes.chunks(PAYLOAD_WORDS * 2) {
            let mut codelet = [0; WORDS];
            for (index, byte) in chunk.iter().enumerate() {
                codelet[1 + index / 2] |= u16::from(*byte) << ((index % 2) * 8);
            }
            codelets.push(codelet);
        }
    }

    let vector_type = [FLOAT_CLASS, FLOAT32_WIDTH, VECTOR];
    let mut output_roots = [0u16; 7];
    output_roots[0] = 0x2b73;
    for index in 1..output_roots.len() {
        output_roots[index] =
            pyac::ssa_name_compaction::next_generated_ssa_root(output_roots[index - 1], 0, &[])
                .ok_or_else(|| io::Error::other("wide vector probe exhausted legal roots"))?;
    }
    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(typed_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(&vector_type, output_roots[6]));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    for root in output_roots {
        let mut output_storage = typed_name(&vector_type, root);
        output_storage.extend([
            NOMINATIVE,
            NUMBER_QUOTE,
            LANES as u16,
            INSTRUMENTAL,
            VARIABLE,
            REALIS,
        ]);
        append_sentence(&mut codelets, &output_storage);
    }
    for (index, output_root) in output_roots.iter().copied().enumerate() {
        let source_root = if index == 0 {
            INPUT
        } else {
            output_roots[index - 1]
        };
        let mut action = vec![NAME, source_root, SOURCE];
        let verb: &[u16] = match index {
            0 => {
                action.extend(typed_name(&vector_type, INPUT));
                action.push(COMITATIVE);
                &[PLUS]
            }
            1 => {
                action.extend(typed_name(&vector_type, INPUT));
                action.push(COMITATIVE);
                &MAXIMUM
            }
            2 => {
                action.extend(typed_name(&vector_type, INPUT));
                action.push(COMITATIVE);
                &MINIMUM
            }
            3..=5 => {
                let scalar = match index {
                    3 => 0.5f32,
                    4 => 0.25f32,
                    _ => 2.0f32,
                };
                let bits = scalar.to_bits();
                action.extend([0xd01d, bits as u16, (bits >> 16) as u16, COMITATIVE]);
                match index {
                    3 => &[MULTIPLY],
                    4 => &[SUBTRACT],
                    _ => &[DIVIDE],
                }
            }
            _ => &[EXPONENTIAL],
        };
        action.extend(typed_name(&vector_type, output_root));
        action.push(DESTINATION);
        action.extend_from_slice(verb);
        action.push(DEONTIC);
        append_sentence(&mut codelets, &action);
    }
    append_sentence(&mut codelets, &[NAME, output_roots[6], NOMINATIVE, RETURN]);
    append_sentence(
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

    let mut invocation = typed_name(&vector_type, INPUT);
    invocation.push(SOURCE);
    invocation.extend(typed_name(&vector_type, output_roots[6]));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &invocation);

    let values = (0..LANES)
        .map(|index| (index % 17) as f32 / 4.0 - 2.0)
        .collect::<Vec<_>>();
    append_storage_section(&mut codelets, &values);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::execute_pack(&decoded)?;
    let [PyacValue::Vector(pyac::literal::VectorElements::Float32(lanes))] = output.as_slice()
    else {
        return Err(io::Error::other(format!(
            "CPU wide elementwise probe returned unexpected values: {output:?}"
        ))
        .into());
    };
    if lanes.len() != LANES {
        return Err(io::Error::other(format!(
            "CPU wide elementwise probe returned {} lanes, expected {LANES}",
            lanes.len()
        ))
        .into());
    }
    let expected = json!({
        "type": "vector",
        "elementType": "float32",
        "values": lanes.iter().map(|bits| f32::from_bits(*bits)).collect::<Vec<_>>()
    });
    Ok((pack, expected))
}

/// Run the sequential float32 sum over a full-width counted quote.
fn wide_counted_sum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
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
    const SUM: u16 = 0xbc8a;
    const ROUTINE: [u16; 2] = [0xeb0b, 0x49b3];
    const INPUT: u16 = 0xa8a0;
    const OUTPUT: u16 = 0x4930;
    const LANES: usize = 65_535;

    fn append_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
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

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut field = kind.to_vec();
        field.extend([NAME_MARKER, root]);
        field
    }

    let vector_type = [FLOAT_CLASS, FLOAT32_WIDTH, VECTOR];
    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE];
    definition.extend(typed_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(&[FLOAT_CLASS], OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut sum = vec![NAME, INPUT, SOURCE];
    sum.extend(typed_name(&[FLOAT_CLASS], OUTPUT));
    sum.extend([DESTINATION, SUM, DEONTIC]);
    append_sentence(&mut codelets, &sum);
    append_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    append_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE, CEREMONY, PARAGRAPH,
        ],
    );

    let mut quote = vec![0xd61d, LANES as u16];
    for lane in 0..LANES {
        let value = (lane % 4) as f32 / 4.0 - 0.25;
        let bits = value.to_bits();
        quote.extend([bits as u16, (bits >> 16) as u16]);
    }
    quote.push(SOURCE);
    quote.extend(typed_name(&[FLOAT_CLASS], OUTPUT));
    quote.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    append_sentence(&mut codelets, &quote);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::execute_pack(&decoded)?;
    let [PyacValue::Float32(value)] = output.as_slice() else {
        return Err(io::Error::other(format!(
            "CPU wide sum probe returned unexpected values: {output:?}"
        ))
        .into());
    };
    if f32::from_bits(*value) != 8191.5 {
        return Err(io::Error::other(format!(
            "CPU wide sum probe returned {}, expected 8191.5",
            f32::from_bits(*value)
        ))
        .into());
    }
    Ok((
        pack,
        json!({"type": "float32", "value": f32::from_bits(*value)}),
    ))
}

/// Use the existing float64 reduction surface over a counted full-width quote.
fn wide_float64_sum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::Sum)
}

fn wide_float64_argmax_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MaximumIndex)
}

fn wide_float64_minimum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MinimumValue)
}

fn wide_float64_argmin_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MinimumIndex)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WideFloat64Reduction {
    Sum,
    MaximumIndex,
    MinimumIndex,
    MinimumValue,
}

fn wide_float64_reduction_probe(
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

    fn append_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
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

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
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
    definition.extend(typed_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(output_type, OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut sum = vec![NAME, INPUT, SOURCE];
    sum.extend(typed_name(output_type, OUTPUT));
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
    append_sentence(&mut codelets, &sum);
    append_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    append_sentence(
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
    quote.extend(typed_name(output_type, OUTPUT));
    quote.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    append_sentence(&mut codelets, &quote);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::execute_pack(&decoded)?;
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

fn wide_float64_storage_argmin_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_storage_extremum_probe(true)
}

fn wide_float64_storage_minimum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_storage_extremum_probe(false)
}

fn wide_float64_storage_extremum_probe(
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

    fn append_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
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

    fn append_u16_vector(tokens: &mut Vec<u16>, values: &[u16]) {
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

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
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
    definition.extend(typed_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(output_type, OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut reduce = vec![NAME, INPUT, SOURCE];
    reduce.extend(typed_name(output_type, OUTPUT));
    reduce.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &reduce);
    append_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    append_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE, CEREMONY, PARAGRAPH,
        ],
    );

    let mut invocation = typed_name(&vector_type, INPUT);
    invocation.push(SOURCE);
    invocation.extend(typed_name(output_type, OUTPUT));
    invocation.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    append_sentence(&mut codelets, &invocation);

    let byte_length = values.len() * 8;
    let mut locator = "float64-extremum.bin".encode_utf16().collect::<Vec<_>>();
    let mut metadata = vec![NAME, INPUT, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
    metadata.append(&mut locator);
    metadata.push(SOURCE);
    append_u16_vector(
        &mut metadata,
        &[byte_length as u16, (byte_length >> 16) as u16],
    );
    metadata.extend([INSTRUMENTAL, FLOAT_CLASS, FLOAT64_WIDTH, ESSIVE]);
    append_u16_vector(&mut metadata, &[LANES as u16]);
    metadata.extend([COMITATIVE, STORAGE_PART, STORAGE_MODULE, DEFINITION]);
    append_sentence(&mut codelets, &metadata);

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
    let output = pyac::execute_pack(&decoded)?;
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

/// A `.pyac` program that runs the seven elementwise vector operations in one
/// independent wave, then combines two results in a dependent wave.
fn vector_dependency_probe_codelets() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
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

    fn append_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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

    fn typed_vector(name: u16) -> [u16; 4] {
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
    definition.extend(typed_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(typed_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(typed_vector(ANSWER));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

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
        append_sentence(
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
    add.extend(typed_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(typed_vector(SUM));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    append_sentence(&mut codelets, &add);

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
    multiply.extend(typed_vector(PRODUCT));
    multiply.extend([DESTINATION, MULTIPLY, DEONTIC]);
    append_sentence(&mut codelets, &multiply);

    for (output, verb) in [(MAXIMUM, MAXIMUM_FIRST), (MINIMUM, MINIMUM_FIRST)] {
        let mut action = vec![NAME, LEFT, SOURCE];
        action.extend(typed_vector(RIGHT));
        action.push(COMITATIVE);
        action.extend(typed_vector(output));
        action.extend([DESTINATION, verb, BOUNDARY, DEONTIC]);
        append_sentence(&mut codelets, &action);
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
        action.extend(typed_vector(output));
        action.extend([DESTINATION, verb, DEONTIC]);
        append_sentence(&mut codelets, &action);
    }

    let mut exponential = vec![NAME, LEFT, SOURCE];
    exponential.extend(typed_vector(EXPONENTIALS));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_sentence(&mut codelets, &exponential);

    let mut combine = vec![NAME, SUM, SOURCE];
    combine.extend(typed_vector(MAXIMUM));
    combine.push(COMITATIVE);
    combine.extend(typed_vector(ANSWER));
    combine.extend([DESTINATION, PLUS, DEONTIC]);
    append_sentence(&mut codelets, &combine);

    append_sentence(&mut codelets, &[NAME, ANSWER, NOMINATIVE, RETURN]);
    append_sentence(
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
    invocation.extend(typed_vector(ANSWER));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &invocation);
    codelets
}

fn vector_lane_worker_probe_codelets() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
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

    fn append_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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

    fn typed_vector(name: u16) -> [u16; 4] {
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
    definition.extend(typed_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(typed_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(typed_vector(OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut add = vec![NAME, LEFT, SOURCE];
    add.extend(typed_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(typed_vector(OUTPUT));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    append_sentence(&mut codelets, &add);

    let mut maximum = vec![NAME, OUTPUT, SOURCE];
    maximum.extend(typed_vector(RIGHT));
    maximum.push(COMITATIVE);
    maximum.extend(typed_vector(OUTPUT));
    maximum.extend([DESTINATION, MAXIMUM_FIRST, MAXIMUM_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &maximum);

    let mut minimum = vec![NAME, LEFT, SOURCE];
    minimum.extend(typed_vector(RIGHT));
    minimum.push(COMITATIVE);
    minimum.extend(typed_vector(OUTPUT));
    minimum.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &minimum);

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
    multiply.extend(typed_vector(OUTPUT));
    multiply.extend([DESTINATION, MULTIPLY, DEONTIC]);
    append_sentence(&mut codelets, &multiply);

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
    subtract.extend(typed_vector(OUTPUT));
    subtract.extend([DESTINATION, SUBTRACT, DEONTIC]);
    append_sentence(&mut codelets, &subtract);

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
    divide.extend(typed_vector(OUTPUT));
    divide.extend([DESTINATION, DIVIDE, DEONTIC]);
    append_sentence(&mut codelets, &divide);

    let mut exponential = vec![NAME, OUTPUT, SOURCE];
    exponential.extend(typed_vector(OUTPUT));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_sentence(&mut codelets, &exponential);

    append_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    append_sentence(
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
    invocation.extend(typed_vector(OUTPUT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &invocation);
    codelets
}

fn vector_f64_lane_probe_codelets(divisor: f64) -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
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

    fn append_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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

    fn typed_vector(name: u16) -> [u16; 4] {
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
    definition.extend(typed_vector(LEFT));
    definition.push(SOURCE);
    definition.extend(typed_vector(RIGHT));
    definition.push(COMITATIVE);
    definition.extend(typed_vector(OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut add = vec![NAME, LEFT, SOURCE];
    add.extend(typed_vector(RIGHT));
    add.push(COMITATIVE);
    add.extend(typed_vector(OUTPUT));
    add.extend([DESTINATION, PLUS, DEONTIC]);
    append_sentence(&mut codelets, &add);

    let mut maximum = vec![NAME, OUTPUT, SOURCE];
    maximum.extend(typed_vector(RIGHT));
    maximum.push(COMITATIVE);
    maximum.extend(typed_vector(OUTPUT));
    maximum.extend([DESTINATION, MAXIMUM_FIRST, MAXIMUM_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &maximum);

    let mut minimum = vec![NAME, LEFT, SOURCE];
    minimum.extend(typed_vector(RIGHT));
    minimum.push(COMITATIVE);
    minimum.extend(typed_vector(OUTPUT));
    minimum.extend([DESTINATION, MINIMUM_FIRST, MINIMUM_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &minimum);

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
        action.extend(typed_vector(OUTPUT));
        action.extend([DESTINATION, verb, DEONTIC]);
        append_sentence(&mut codelets, &action);
    }

    let mut exponential = vec![NAME, OUTPUT, SOURCE];
    exponential.extend(typed_vector(OUTPUT));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_sentence(&mut codelets, &exponential);

    append_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    append_sentence(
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
    invocation.extend(typed_vector(OUTPUT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &invocation);
    codelets
}

fn extremum_storage_probe(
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

    fn append_sentence(codelets: &mut Vec<[u16; WORDS]>, tokens: &[u16]) {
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

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut field = kind.to_vec();
        field.extend([NAME_MARKER, root]);
        field
    }

    fn append_u16_vector(tokens: &mut Vec<u16>, values: &[u16]) {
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

    fn append_storage_section(codelets: &mut Vec<[u16; WORDS]>, name: u16, values: &[f32]) {
        let byte_length = values.len() * 4;
        let mut locator = "extremum-input.bin".encode_utf16().collect::<Vec<_>>();
        let mut metadata = vec![NAME, name, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
        metadata.append(&mut locator);
        metadata.push(SOURCE);
        append_u16_vector(
            &mut metadata,
            &[byte_length as u16, (byte_length >> 16) as u16],
        );
        metadata.extend([INSTRUMENTAL, FLOAT_CLASS, FLOAT32_WIDTH, ESSIVE]);
        append_u16_vector(&mut metadata, &[values.len() as u16]);
        metadata.extend([COMITATIVE, STORAGE_PART, STORAGE_MODULE, DEFINITION]);
        append_sentence(codelets, &metadata);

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
    definition.extend(typed_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(&[output_type], RESULT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut extremum = vec![NAME, INPUT, SOURCE];
    extremum.extend(typed_name(&[output_type], RESULT));
    extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
    append_sentence(&mut codelets, &extremum);
    append_sentence(&mut codelets, &[NAME, RESULT, NOMINATIVE, RETURN]);
    append_sentence(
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

    let mut invocation = typed_name(&vector_type, INPUT);
    invocation.push(SOURCE);
    invocation.extend(typed_name(&[output_type], RESULT));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &invocation);

    let mut values = (0..LANES)
        .map(|index| (index % 13) as f32)
        .collect::<Vec<_>>();
    let selected_extremum = if verb[0] == 0xeb44 { -100.0 } else { 100.0 };
    values[65_533] = selected_extremum;
    values[65_534] = selected_extremum;
    append_storage_section(&mut codelets, INPUT, &values);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let expected = pyac::execute_pack(&decoded)?;
    Ok((pack, expected))
}

/// **minimum**, Pyac compound `psec bwit` (*"the smallest possible quantity"*),
/// and maximum fixtures exercise first-tie behavior at full counted width.
fn extremum_probe_codelets(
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

    fn append_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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

    fn typed_name(kind: &[u16], root: u16) -> Vec<u16> {
        let mut result = kind.to_vec();
        result.extend([NAME_MARKER, root]);
        result
    }

    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(typed_name(&[VECTOR, FLOAT], INPUT));
    definition.push(SOURCE);
    definition.extend(typed_name(&[output_type], RESULT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    append_sentence(&mut codelets, &definition);

    let mut extremum = vec![NAME, INPUT, SOURCE];
    extremum.extend(typed_name(&[output_type], RESULT));
    extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
    append_sentence(&mut codelets, &extremum);
    append_sentence(&mut codelets, &[NAME, RESULT, NOMINATIVE, RETURN]);
    append_sentence(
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
    quote.extend(typed_name(&[output_type], RESULT));
    quote.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    append_sentence(&mut codelets, &quote);
    codelets
}

/// Two independently named programlets return `1` and `2`; CUDA reports
/// section completion order, so the parity script associates values by section
/// index before comparing with this CPU reference.
fn section_scheduler_probe_codelets() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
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

    fn marker(name: u16, mood: u16) -> [u16; WORDS_PER_CODELET] {
        let mut codelet = [0; WORDS_PER_CODELET];
        codelet[0] = 0x0049;
        codelet[1..7].copy_from_slice(&[0x225e, name, 0x24de, 0xec01, 0x6a84, mood]);
        codelet
    }

    let mut codelets = Vec::with_capacity(16);
    for (name, value) in [(0xaa90, 1), (0xa86a, 2)] {
        let mut programlet = LOCAL_NUMBER_PROGRAMLET;
        programlet[2][2] = value;
        codelets.push(marker(name, 0x5217));
        codelets.extend(programlet);
        codelets.push(marker(name, 0x4e27));
    }
    codelets
}

/// A real programlet with a `MULTIPLY` action reading `SOURCE` (`so`, `0x313e`)
/// and `COMITATIVE` (`mwah`, `0x490f`), an independent numeric write, a boolean
/// copy, and a same-destination conditional join followed by a dependent sum.
/// The multiply and right accumulator share a named effect **channel**, Pyac
/// `dwac hl6n` (OEWN `n:06271913-n`), through Perlative `lwah`. CUDA runs the
/// resulting four waves; the CPU result remains the source-order baseline.
fn dependency_scheduler_probe_codelets() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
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

    fn append_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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

    fn append_long_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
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
    append_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE, NOM, NUMBER, NAME, INPUT, SOURCE, NUMBER, NAME, OUTPUT, DEST, CEREMONY,
            DEFINITION,
        ],
    );
    for (name, initial) in [(LEFT, 0), (RIGHT, 0)] {
        append_sentence(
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
    append_sentence(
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
    append_sentence(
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
    append_sentence(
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
    append_sentence(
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
    append_sentence(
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
    append_long_sentence(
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
    append_sentence(
        &mut codelets,
        &[
            NUMBER, NAME, LEFT, ACC, NUMBER, NAME, RIGHT, SOURCE, NUMBER, NAME, OUTPUT, DEST, PLUS,
            DEONTIC,
        ],
    );
    append_sentence(&mut codelets, &[NAME, OUTPUT, NOM, RETURN]);
    append_sentence(&mut codelets, &[NAME, ROUTINE, NOM, CEREMONY, PARAGRAPH]);
    append_sentence(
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

fn return_layout_failure_pack_hex(
    excess_return: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const RETURN: u16 = 0x2d9e;
    const OUTPUT: u16 = 0x4ac6;
    let mut codelets = dependency_scheduler_probe_codelets();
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
    let message = execute_scheduled_probe(&pack)?;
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

fn execute_scheduled_probe(pack: &pyac::PyacPack) -> Result<String, Box<dyn std::error::Error>> {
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

fn execute(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    let binary_size = binary_bytes()?;
    let whole_start = Instant::now();
    let command = args.first().map(String::as_str).unwrap_or("");
    let output = match command {
        "compile" => source::compile(args)?,
        "apportion" => source::apportion(args)?,
        "decode" => source::decode(args)?,
        "examine" => query::examine(args)?,
        "surface" => query::surface(args)?,
        "surface-entries" => query::surface_entries(args)?,
        "source" => query::source(args)?,
        "source-entries" => query::source_entries(args)?,
        "relation" => query::relation(args)?,
        "definition-search" => query::definition_search(args)?,
        "key" | "entry" => query::key(args)?,
        "parity-probe" => parity_probe()?,
        "export" => query::export(args)?,
        "verify" => checks::verify(args)?,
        "criterion" => checks::criterion(args)?,
        _ => return Err(usage().into()),
    };
    let mut result = output;
    if let Some(object) = result.as_object_mut() {
        object.insert("executableBytes".into(), json!(binary_size));
        object.insert(
            "totalMs".into(),
            json!(whole_start.elapsed().as_secs_f64() * 1000.0),
        );
    }
    Ok(result)
}

fn main() {
    match execute(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(result) => {
            // `verify` reports its verdict in the body, so its exit status has to
            // carry the same answer for a shell or CI step to act on it.
            let failed_verify = result.get("ok").and_then(|value| value.as_bool()) == Some(false);
            println!("{result}");
            if failed_verify {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("pyac-dictionary: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::benchmark_guard_reason;

    #[test]
    fn the_benchmark_guard_accepts_v8_and_v9() {
        for profile in [
            "pyac-vliw-dictionary/2",
            "pyac-vliw-dictionary/3",
            "pyac-vliw-dictionary/1",
        ] {
            let reason = benchmark_guard_reason(profile).expect("legacy profiles are refused");
            assert!(reason.contains("requires an indexed v8 or v9 volume"));
        }
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/4").is_some());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/5").is_some());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/8").is_none());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/9").is_none());
    }
}
