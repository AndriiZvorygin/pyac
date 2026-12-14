//! Response verification: compares Housekeeper responses against the prepared CPU references for the projection, rowwise, and sweep commands.

use super::*;

pub(super) fn parallelExperimentCheck(
    directory: &Path,
    response_path: &Path,
    housekeeper_wall_ms: f64,
) -> Result<(), Box<dyn Error>> {
    let expected: Value = serde_json::from_slice(&fs::read(directory.join("expected.json"))?)?;
    let response: Value = serde_json::from_slice(&fs::read(response_path)?)?;
    let result = locateAttempt_execution_result(&response)
        .ok_or_else(|| format!("Housekeeper response has no VLIW result: {response}"))?;
    let backend = result["backend"].as_str().unwrap_or("unknown");
    let device = result["device"].as_str().unwrap_or("unknown");
    let expected_device = std::env::var("PYAC_PROJECTION_EXPECTED_DEVICE").unwrap_or_default();
    if backend != "rust-cuda-cubin" {
        return Err(format!("expected rust-cuda-cubin, received {backend}").into());
    }
    if !expected_device.is_empty() && !device.contains(&expected_device) {
        return Err(format!("expected {expected_device}, received {device}").into());
    }
    let expected_values = expected["values"]
        .as_array()
        .ok_or("CPU expected values missing")?;
    let actual_results = result["values"].as_array().ok_or("GPU values missing")?;
    if actual_results.len() != 1 || actual_results[0]["type"] != "vector" {
        return Err(format!("GPU did not return one projection vector: {actual_results:?}").into());
    }
    let actual_values = actual_results[0]["values"]
        .as_array()
        .ok_or("GPU projection vector has no values")?;
    if actual_values.len() != expected_values.len() {
        return Err(format!(
            "GPU returned {} rows; CPU returned {}",
            actual_values.len(),
            expected_values.len()
        )
        .into());
    }
    for (index, (actual, expected)) in actual_values.iter().zip(expected_values).enumerate() {
        let actual = float32_value(actual)
            .ok_or_else(|| format!("GPU row {index} is not a float32 value"))?;
        let expected = expected
            .as_f64()
            .ok_or_else(|| format!("CPU row {index} is not numeric"))?
            as f32;
        if actual.to_bits() != expected.to_bits() {
            return Err(format!(
                "row {index} differs: CPU {expected:?} ({:#010x}), GPU {actual:?} ({:#010x})",
                expected.to_bits(),
                actual.to_bits()
            )
            .into());
        }
    }
    println!(
        "PASS projection={}x{} device=\"{}\" rows={} cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={} cpu_parallel_speedup={:.2}x housekeeper_wall_ms={:.3}{}",
        expected["width"].as_u64().unwrap_or(0),
        expected["width"].as_u64().unwrap_or(0),
        device,
        actual_values.len(),
        expected["cpuSequentialMedianMs"]
            .as_f64()
            .unwrap_or_else(|| expected["cpuMedianMs"].as_f64().unwrap_or(0.0)),
        expected["cpuParallelMedianMs"].as_f64().unwrap_or(0.0),
        expected["cpuParallelWorkers"].as_u64().unwrap_or(1),
        expected["cpuParallelSpeedup"].as_f64().unwrap_or(0.0),
        housekeeper_wall_ms,
        kernel_timing(result)
            .map(|ms| format!(" cuda_kernel_ms={ms:.3}"))
            .unwrap_or_default(),
    );
    Ok(())
}

pub(super) fn parallelExperimentCheck_horizontalStrip_along(
    directory: &Path,
    response_path: &Path,
    housekeeper_wall_ms: f64,
) -> Result<(), Box<dyn Error>> {
    let expected: Value =
        serde_json::from_slice(&fs::read(directory.join("matrix-row.expected.json"))?)?;
    let response: Value = serde_json::from_slice(&fs::read(response_path)?)?;
    let result = locateAttempt_execution_result(&response)
        .ok_or_else(|| format!("Housekeeper response has no VLIW result: {response}"))?;
    let backend = result["backend"].as_str().unwrap_or("unknown");
    let device = result["device"].as_str().unwrap_or("unknown");
    let expected_device = std::env::var("PYAC_PROJECTION_EXPECTED_DEVICE").unwrap_or_default();
    if backend != "rust-cuda-cubin" {
        return Err(format!("expected rust-cuda-cubin, received {backend}").into());
    }
    if !expected_device.is_empty() && !device.contains(&expected_device) {
        return Err(format!("expected {expected_device}, received {device}").into());
    }
    let expected_values = expected["values"]
        .as_array()
        .ok_or("CPU expected row values missing")?;
    let actual_results = result["values"].as_array().ok_or("GPU values missing")?;
    if actual_results.len() != 1 || actual_results[0]["type"] != "vector" {
        return Err(format!("GPU did not return one matrix row: {actual_results:?}").into());
    }
    let actual_values = actual_results[0]["values"]
        .as_array()
        .ok_or("GPU matrix row has no values")?;
    if actual_values.len() != expected_values.len() {
        return Err(format!(
            "GPU returned {} lanes; CPU returned {}",
            actual_values.len(),
            expected_values.len()
        )
        .into());
    }
    for (index, (actual, expected)) in actual_values.iter().zip(expected_values).enumerate() {
        let actual = float32_value(actual)
            .ok_or_else(|| format!("GPU output lane {index} is not float32"))?;
        let expected = expected
            .as_f64()
            .ok_or_else(|| format!("CPU output lane {index} is not numeric"))?
            as f32;
        if actual.to_bits() != expected.to_bits() {
            return Err(format!(
                "output lane {index} differs: CPU {expected:?} ({:#010x}), GPU {actual:?} ({:#010x})",
                expected.to_bits(),
                actual.to_bits()
            )
            .into());
        }
    }
    println!(
        "PASS rowwise_matrix_product={}x{}x{} selected_row={} device=\"{}\" cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={} housekeeper_wall_ms={:.3}{}",
        expected["width"].as_u64().unwrap_or(0),
        expected["width"].as_u64().unwrap_or(0),
        expected["width"].as_u64().unwrap_or(0),
        expected["selectedRow"].as_u64().unwrap_or(0),
        device,
        expected["cpuSequentialMedianMs"].as_f64().unwrap_or(0.0),
        expected["cpuParallelMedianMs"].as_f64().unwrap_or(0.0),
        expected["cpuParallelWorkers"].as_u64().unwrap_or(1),
        housekeeper_wall_ms,
        kernel_timing(result)
            .map(|ms| format!(" cuda_kernel_ms={ms:.3}"))
            .unwrap_or_default(),
    );
    Ok(())
}

pub(super) fn parallelExperimentCheck_sweep(
    directory: &Path,
    response_path: &Path,
    housekeeper_wall_ms: f64,
) -> Result<(), Box<dyn Error>> {
    let expected: Value = serde_json::from_slice(&fs::read(directory.join("matrix-sweep.json"))?)?;
    let rows = expected["rows"]
        .as_u64()
        .ok_or("CPU reference row count is missing")? as usize;
    if rows == 0 || rows > WIDTH || expected["width"].as_u64() != Some(WIDTH as u64) {
        return Err("CPU reference metadata has an invalid matrix sweep shape".into());
    }
    let response: Value = serde_json::from_slice(&fs::read(response_path)?)?;
    let result = locateAttempt_execution_result(&response)
        .ok_or("Housekeeper response has no VLIW result")?;
    let backend = result["backend"].as_str().unwrap_or("unknown");
    let device = result["device"].as_str().unwrap_or("unknown");
    let expected_device = std::env::var("PYAC_PROJECTION_EXPECTED_DEVICE").unwrap_or_default();
    if backend != "rust-cuda-cubin" {
        return Err(format!("expected rust-cuda-cubin, received {backend}").into());
    }
    if !expected_device.is_empty() && !device.contains(&expected_device) {
        return Err(format!("expected {expected_device}, received {device}").into());
    }

    let records = result["sections"]
        .as_array()
        .ok_or("GPU response has no section result records")?;
    let values = result["values"]
        .as_array()
        .ok_or("GPU response has no values array")?;
    if records.len() != rows || values.len() != rows {
        return Err(format!(
            "one request returned {} section records and {} values; expected {rows} of each",
            records.len(),
            values.len()
        )
        .into());
    }
    let mut seen = vec![false; rows];
    for record in records {
        let row = record["sectionIndex"]
            .as_u64()
            .ok_or("GPU section result has no numeric sectionIndex")? as usize;
        if row >= rows || std::mem::replace(&mut seen[row], true) {
            return Err(format!("GPU returned an invalid or duplicate row index {row}").into());
        }
        let cpu: Value = serde_json::from_slice(&fs::read(
            directory
                .join("rows")
                .join(format!("matrix-row-{row:03}.expected.json")),
        )?)?;
        let expected_lanes = cpu["values"]
            .as_array()
            .ok_or_else(|| format!("CPU reference for row {row} is missing"))?;
        let actual_lanes = record["value"]["values"]
            .as_array()
            .ok_or_else(|| format!("GPU output vector for row {row} is missing"))?;
        if record["value"]["type"] != "vector"
            || record["value"]["elementType"] != "float32"
            || actual_lanes.len() != WIDTH
            || expected_lanes.len() != WIDTH
        {
            return Err(format!("row {row} is not a {WIDTH}-lane float32 vector").into());
        }
        for (lane, (actual, expected)) in actual_lanes.iter().zip(expected_lanes).enumerate() {
            let actual = float32_value(actual)
                .ok_or_else(|| format!("GPU row {row}, lane {lane} is not float32"))?;
            let expected = expected
                .as_f64()
                .ok_or_else(|| format!("CPU row {row}, lane {lane} is not numeric"))?
                as f32;
            if actual.to_bits() != expected.to_bits() {
                return Err(format!(
                    "row {row}, lane {lane} differs: CPU {expected:?} ({:#010x}), GPU {actual:?} ({:#010x})",
                    expected.to_bits(), actual.to_bits()
                )
                .into());
            }
        }
    }
    if let Some(row) = seen.iter().position(|was_seen| !was_seen) {
        return Err(format!("GPU response omitted row {row}").into());
    }
    println!(
        "PASS one_request_matrix_sweep={}x{}x{} rows_verified={rows} device=\"{device}\" cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={} housekeeper_wall_ms={housekeeper_wall_ms:.3}{}",
        rows,
        WIDTH,
        WIDTH,
        expected["cpuSequentialMedianMs"].as_f64().unwrap_or(0.0),
        expected["cpuParallelMedianMs"].as_f64().unwrap_or(0.0),
        expected["cpuParallelWorkers"].as_u64().unwrap_or(1),
        kernel_timing(result)
            .map(|ms| format!(" cuda_kernel_ms={ms:.3}"))
            .unwrap_or_default(),
    );
    Ok(())
}

fn float32_value(value: &Value) -> Option<f32> {
    if value["type"].as_str() == Some("float32") {
        return value["value"].as_f64().map(|value| value as f32);
    }
    value.as_f64().map(|value| value as f32)
}

fn kernel_timing(result: &Value) -> Option<f64> {
    result.get("runtimeTimingMs")?.get("kernelGpuMs")?.as_f64()
}

fn locateAttempt_execution_result(value: &Value) -> Option<&Value> {
    if value.get("values").is_some_and(Value::is_array)
        && value.get("backend").is_some_and(Value::is_string)
    {
        return Some(value);
    }
    match value {
        Value::Object(object) => object.values().find_map(locateAttempt_execution_result),
        Value::Array(array) => array.iter().find_map(locateAttempt_execution_result),
        _ => None,
    }
}
