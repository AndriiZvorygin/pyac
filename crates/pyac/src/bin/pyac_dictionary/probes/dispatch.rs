//! Whole-pack probes: build a pack, implement it, report its values as JSON.

use std::io;

use pyac::PyacValue;
use serde_json::{Value, json};

use super::codelets::*;
use super::float64::*;

/// **comparison-basis**, Pyac key `rwun` (Open English WordNet 2025
/// `n:07275291-n`): *"a basis for comparison; a reference point against which
/// other things can be evaluated"*. The whole-pack entry point: the CPU values
/// and pack hex that `parity.sh` evaluates device output against.
pub(crate) fn comparisonBasis() -> Result<Value, Box<dyn std::error::Error>> {
    comparisonBasis_probe()
}

/// **comparison-basis**, Pyac identifier `rwun` (Open English WordNet 2025
/// `n:07275291-n`): *"a basis for comparison; a reference point against which
/// other things can be evaluated"*. Builds every probe pack, implements it on
/// the CPU, checks the expected results, and reports the values and pack hex
/// that `parity.sh` evaluates device output against.
pub(crate) fn comparisonBasis_probe() -> Result<Value, Box<dyn std::error::Error>> {
    let pack_bytes = pyac::encode_pack(&[pyac::GOLDEN_NUMERIC_PLUS_CODELET])?;
    let pack = pyac::decode_pack(&pack_bytes)?;
    let values = pyac::implement_cluster(&pack)?;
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

    let dependency_codelets = contingentDependency_scheduler_probe_constituentUnit();
    let dependency_pack_bytes = pyac::encode_pack(&dependency_codelets)?;
    let dependency_pack = pyac::decode_pack(&dependency_pack_bytes)?;
    let dependency_values = pyac::implement_cluster(&dependency_pack)?;
    let dependency_parallel_values = pyac::implement_cluster_with_parallelism(&dependency_pack, 4)?;
    let dependency_sequential_values = pyac::implement_cluster_sequential(&dependency_pack)?;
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

    let sections_codelets = section_scheduler_probe_constituentUnit();
    let sections_pack_bytes = pyac::encode_pack(&sections_codelets)?;
    let sections_pack = pyac::decode_pack(&sections_pack_bytes)?;
    let section_records = pyac::implement_cluster_section(&sections_pack)?;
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
    let vector_lane_codelets = vector_lane_worker_probe_constituentUnit();
    let vector_lane_pack_bytes = pyac::encode_pack(&vector_lane_codelets)?;
    let vector_lane_pack = pyac::decode_pack(&vector_lane_pack_bytes)?;
    let vector_lane_values = pyac::implement_cluster(&vector_lane_pack)?;
    let [pyac::PyacValue::Vector(pyac::unembellished_statement::VectorElements::Float32(lanes))] =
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
    let vector_dependency_codelets = vector_contingentDependency_probe_constituentUnit();
    let vector_dependency_pack_bytes = pyac::encode_pack(&vector_dependency_codelets)?;
    let vector_dependency_pack = pyac::decode_pack(&vector_dependency_pack_bytes)?;
    let vector_dependency_values = pyac::implement_cluster(&vector_dependency_pack)?;
    let vector_dependency_parallel_values =
        pyac::implement_cluster_with_parallelism(&vector_dependency_pack, 4)?;
    let vector_dependency_sequential_values =
        pyac::implement_cluster_sequential(&vector_dependency_pack)?;
    if vector_dependency_values != vector_dependency_parallel_values
        || vector_dependency_parallel_values != vector_dependency_sequential_values
    {
        return Err(io::Error::other(
            "CPU vector dependency-wave execution differs from default or source-order execution",
        )
        .into());
    }
    let [pyac::PyacValue::Vector(pyac::unembellished_statement::VectorElements::Float32(vector_dependency_lanes))] =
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
        implement_vector_contingentDependency_probe_scheduled(
            &vector_dependency_pack,
            vector_dependency_lanes,
        )?;
    let vector_dependency_pack_hex = vector_dependency_pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let vector_f64_lane_codelets = vector_f64_lane_probe_constituentUnit(2.0);
    let vector_f64_lane_pack_bytes = pyac::encode_pack(&vector_f64_lane_codelets)?;
    let vector_f64_lane_pack = pyac::decode_pack(&vector_f64_lane_pack_bytes)?;
    let vector_f64_lane_values = pyac::implement_cluster(&vector_f64_lane_pack)?;
    let [pyac::PyacValue::Vector(pyac::unembellished_statement::VectorElements::Float64(lanes))] =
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
    let vector_f64_divide_by_zero_codelets = vector_f64_lane_probe_constituentUnit(0.0);
    let vector_f64_divide_by_zero_pack_bytes =
        pyac::encode_pack(&vector_f64_divide_by_zero_codelets)?;
    let vector_f64_divide_by_zero_pack = pyac::decode_pack(&vector_f64_divide_by_zero_pack_bytes)?;
    let vector_f64_divide_by_zero_message = pyac::implement_cluster(&vector_f64_divide_by_zero_pack)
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
    let maximum_index_codelets = extremePoint_probe_constituentUnit(0x327e, [0xa9b2, 0xa831]);
    let maximum_index_pack_bytes = pyac::encode_pack(&maximum_index_codelets).map_err(|error| {
        io::Error::other(format!("maximum-index pack encoding failed: {error}"))
    })?;
    let maximum_index_pack = pyac::decode_pack(&maximum_index_pack_bytes).map_err(|error| {
        io::Error::other(format!("maximum-index pack decoding failed: {error}"))
    })?;
    let maximum_index_values = pyac::implement_cluster(&maximum_index_pack).map_err(|error| {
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
    let maximum_value_codelets = extremePoint_probe_constituentUnit(0xaa6c, [0xa9b2, 0xa831]);
    let maximum_value_pack_bytes = pyac::encode_pack(&maximum_value_codelets).map_err(|error| {
        io::Error::other(format!("maximum-value pack encoding failed: {error}"))
    })?;
    let maximum_value_pack = pyac::decode_pack(&maximum_value_pack_bytes).map_err(|error| {
        io::Error::other(format!("maximum-value pack decoding failed: {error}"))
    })?;
    let maximum_value_values = pyac::implement_cluster(&maximum_value_pack).map_err(|error| {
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
    let minimum_index_codelets = extremePoint_probe_constituentUnit(0x327e, [0xeb44, 0xa831]);
    let minimum_index_pack_bytes = pyac::encode_pack(&minimum_index_codelets).map_err(|error| {
        io::Error::other(format!("minimum-index pack encoding failed: {error}"))
    })?;
    let minimum_index_pack = pyac::decode_pack(&minimum_index_pack_bytes).map_err(|error| {
        io::Error::other(format!("minimum-index pack decoding failed: {error}"))
    })?;
    let minimum_index_values = pyac::implement_cluster(&minimum_index_pack).map_err(|error| {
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
    let minimum_value_codelets = extremePoint_probe_constituentUnit(0xaa6c, [0xeb44, 0xa831]);
    let minimum_value_pack_bytes = pyac::encode_pack(&minimum_value_codelets).map_err(|error| {
        io::Error::other(format!("minimum-value pack encoding failed: {error}"))
    })?;
    let minimum_value_pack = pyac::decode_pack(&minimum_value_pack_bytes).map_err(|error| {
        io::Error::other(format!("minimum-value pack decoding failed: {error}"))
    })?;
    let minimum_value_values = pyac::implement_cluster(&minimum_value_pack).map_err(|error| {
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
        extremePoint_storage_probe(0x327e, [0xa9b2, 0xa831])?;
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
        extremePoint_storage_probe(0xaa6c, [0xeb44, 0xa831])?;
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

/// **contingent-dependency**, Pyac identifier `drat` (Open English WordNet 2025
/// `v:02670312-v`): *"be contingent upon (something that is elided)"*. Runs the
/// vector probe's programlet through the dependency executor, dispatching each
/// wave's actions once the actions they are contingent on have committed.
pub(crate) fn implement_vector_contingentDependency_probe_scheduled(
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
                return Err(pyac_vliw_core::ERROR_MALFORMED_PROGRAM);
            }
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                if action.kind != pyac_vliw_core::PROGRAMLET_DEPENDENCY_ACTION_VECTOR {
                    return Err(pyac_vliw_core::ERROR_UNSUPPORTED_VECTOR);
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
        .map_err(pyac::computerProgram_error)?;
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
    .map_err(pyac::computerProgram_error)?;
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
            pyac::computerProgram_error(result.error),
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
pub(crate) fn wide_elementwise_storage_probe()
-> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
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

    fn addenda_storage_section(codelets: &mut Vec<[u16; WORDS]>, values: &[f32]) {
        let byte_length = values.len() * 4;
        let mut locator = "wide-exponential-input.bin"
            .encode_utf16()
            .collect::<Vec<_>>();
        let mut metadata = vec![NAME, INPUT, NOMINATIVE, TEXT_QUOTE, locator.len() as u16];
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
            pyac::pack_together::next_generated_ssa_etymon(output_roots[index - 1], 0, &[])
                .ok_or_else(|| io::Error::other("wide vector probe exhausted legal roots"))?;
    }
    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE_FIRST, ROUTINE_SECOND, NOMINATIVE];
    definition.extend(specified_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(&vector_type, output_roots[6]));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    for root in output_roots {
        let mut output_storage = specified_name(&vector_type, root);
        output_storage.extend([
            NOMINATIVE,
            NUMBER_QUOTE,
            LANES as u16,
            INSTRUMENTAL,
            VARIABLE,
            REALIS,
        ]);
        addenda_sentence(&mut codelets, &output_storage);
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
                action.extend(specified_name(&vector_type, INPUT));
                action.push(COMITATIVE);
                &[PLUS]
            }
            1 => {
                action.extend(specified_name(&vector_type, INPUT));
                action.push(COMITATIVE);
                &MAXIMUM
            }
            2 => {
                action.extend(specified_name(&vector_type, INPUT));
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
        action.extend(specified_name(&vector_type, output_root));
        action.push(DESTINATION);
        action.extend_from_slice(verb);
        action.push(DEONTIC);
        addenda_sentence(&mut codelets, &action);
    }
    addenda_sentence(&mut codelets, &[NAME, output_roots[6], NOMINATIVE, RETURN]);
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
    invocation.extend(specified_name(&vector_type, output_roots[6]));
    invocation.extend([DESTINATION, ROUTINE_FIRST, ROUTINE_SECOND, DEONTIC]);
    addenda_sentence(&mut codelets, &invocation);

    let values = (0..LANES)
        .map(|index| (index % 17) as f32 / 4.0 - 2.0)
        .collect::<Vec<_>>();
    addenda_storage_section(&mut codelets, &values);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::implement_cluster(&decoded)?;
    let [PyacValue::Vector(pyac::unembellished_statement::VectorElements::Float32(lanes))] = output.as_slice()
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
pub(crate) fn wide_counted_sum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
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

    let vector_type = [FLOAT_CLASS, FLOAT32_WIDTH, VECTOR];
    let mut codelets = Vec::new();
    let mut definition = vec![NAME, ROUTINE[0], ROUTINE[1], NOMINATIVE];
    definition.extend(specified_name(&vector_type, INPUT));
    definition.push(SOURCE);
    definition.extend(specified_name(&[FLOAT_CLASS], OUTPUT));
    definition.extend([DESTINATION, CEREMONY, DEFINITION]);
    addenda_sentence(&mut codelets, &definition);

    let mut sum = vec![NAME, INPUT, SOURCE];
    sum.extend(specified_name(&[FLOAT_CLASS], OUTPUT));
    sum.extend([DESTINATION, SUM, DEONTIC]);
    addenda_sentence(&mut codelets, &sum);
    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOMINATIVE, RETURN]);
    addenda_sentence(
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
    quote.extend(specified_name(&[FLOAT_CLASS], OUTPUT));
    quote.extend([DESTINATION, ROUTINE[0], ROUTINE[1], DEONTIC]);
    addenda_sentence(&mut codelets, &quote);

    let pack = pyac::encode_pack(&codelets)?;
    let decoded = pyac::decode_pack(&pack)?;
    let output = pyac::implement_cluster(&decoded)?;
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
pub(crate) fn wide_float64_sum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::Sum)
}

pub(crate) fn wide_float64_argmax_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MaximumIndex)
}

pub(crate) fn wide_float64_minimum_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MinimumValue)
}

pub(crate) fn wide_float64_argmin_probe() -> Result<(Vec<u8>, Value), Box<dyn std::error::Error>> {
    wide_float64_reduction_probe(WideFloat64Reduction::MinimumIndex)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WideFloat64Reduction {
    Sum,
    MaximumIndex,
    MinimumIndex,
    MinimumValue,
}
