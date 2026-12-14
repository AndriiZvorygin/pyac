//! Pack preparation and CPU reference timing: the prepare commands build the projection and rowwise matrix-product packs, time the CPU runs, and write the expected-values files.

use super::*;
use clusters::{
    projection_cluster, horizontalStrip_along_matrix_mathematicalProduct_batch_cluster,
    horizontalStrip_along_matrix_mathematicalProduct_cluster,
};

/// **preparation**, Pyac key `prip` (Open English WordNet 2025
/// `n:01145325-n`): *"the activity of putting or setting in order in advance
/// of some act or purpose"*. Builds the canonical projection pack and writes
/// it, with the CPU reference values and worker-scaling timings, to
/// `directory` for the GPU comparison run.
pub(super) fn preparation(directory: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(directory)?;
    let pack_bytes = projection_cluster()?;
    let pack = decode_pack(&pack_bytes)?;
    let cpu_worker_count = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1);
    let warmup = float_results(&implement_cluster_sequential(&pack)?)?;
    let parallel_warmup = float_results(&implement_cluster_with_parallelism(
        &pack,
        cpu_worker_count,
    )?)?;
    if parallel_warmup != warmup {
        return Err("parallel CPU projection differs from sequential reference".into());
    }

    let mut worker_counts = vec![1];
    let mut next_worker_count = 2usize;
    while next_worker_count < cpu_worker_count {
        worker_counts.push(next_worker_count);
        next_worker_count = next_worker_count.saturating_mul(2);
    }
    worker_counts.push(cpu_worker_count);
    worker_counts.sort_unstable();
    worker_counts.dedup();
    let mut scaling_timings = worker_counts
        .iter()
        .map(|workers| (*workers, Vec::with_capacity(7)))
        .collect::<Vec<_>>();
    for round in 0..7 {
        for offset in 0..scaling_timings.len() {
            let sample_index = (offset + round) % scaling_timings.len();
            let (workers, timings) = &mut scaling_timings[sample_index];
            timings.push(time_projection(&pack, *workers, &warmup)?);
        }
    }
    let cpu_scaling = scaling_timings
        .iter_mut()
        .map(|(workers, timings)| {
            timings.sort_by(f64::total_cmp);
            (*workers, timings[timings.len() / 2])
        })
        .collect::<Vec<_>>();
    let cpu_sequential_median_ms = cpu_scaling
        .iter()
        .find(|(workers, _)| *workers == 1)
        .expect("one-worker CPU timing")
        .1;
    let cpu_parallel_median_ms = cpu_scaling
        .iter()
        .find(|(workers, _)| *workers == cpu_worker_count)
        .expect("maximum-worker CPU timing")
        .1;
    let cpu_parallel_speedup = cpu_sequential_median_ms / cpu_parallel_median_ms;
    let (cpu_best_worker_count, cpu_best_median_ms) = *cpu_scaling
        .iter()
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .expect("at least one CPU worker timing");
    let cpu_best_speedup = cpu_sequential_median_ms / cpu_best_median_ms;

    let mut storage_preparation_timings_ms = Vec::with_capacity(7);
    for _ in 0..7 {
        let started = Instant::now();
        let prepared = pyac::preparation_storage_section(&pack.codelets)?;
        storage_preparation_timings_ms.push(started.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(prepared);
    }
    storage_preparation_timings_ms.sort_by(f64::total_cmp);
    let storage_preparation_median_ms =
        storage_preparation_timings_ms[storage_preparation_timings_ms.len() / 2];

    fs::write(directory.join("projection.pyac"), &pack_bytes)?;
    fs::write(
        directory.join("expected.json"),
        serde_json::to_vec(&json!({
            "width": WIDTH,
            "rows": WIDTH,
            "packBytes": pack_bytes.len(),
            "cpuMedianMs": cpu_sequential_median_ms,
            "cpuSequentialMedianMs": cpu_sequential_median_ms,
            "cpuParallelMedianMs": cpu_parallel_median_ms,
            "cpuParallelWorkers": cpu_worker_count,
            "cpuParallelSpeedup": cpu_parallel_speedup,
            "cpuBestWorkers": cpu_best_worker_count,
            "cpuBestMedianMs": cpu_best_median_ms,
            "cpuBestSpeedup": cpu_best_speedup,
            "cpuStoragePreparationMedianMs": storage_preparation_median_ms,
            "cpuWorkerScaling": cpu_scaling.iter().map(|(workers, median_ms)| json!({
                "workers": workers,
                "medianMs": median_ms,
                "speedup": cpu_sequential_median_ms / median_ms,
            })).collect::<Vec<_>>(),
            "values": warmup,
        }))?,
    )?;
    println!(
        "PREPARED projection={}x{} pack_bytes={} cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={} cpu_parallel_speedup={:.2}x cpu_best_median_ms={:.3} cpu_best_workers={} cpu_best_speedup={:.2}x cpu_storage_prepare_median_ms={:.3} cpu_worker_scaling={}",
        WIDTH,
        WIDTH,
        pack_bytes.len(),
        cpu_sequential_median_ms,
        cpu_parallel_median_ms,
        cpu_worker_count,
        cpu_parallel_speedup,
        cpu_best_median_ms,
        cpu_best_worker_count,
        cpu_best_speedup,
        storage_preparation_median_ms,
        cpu_scaling
            .iter()
            .map(|(workers, median_ms)| format!("{workers}:{median_ms:.3}ms"))
            .collect::<Vec<_>>()
            .join(","),
    );
    Ok(())
}

/// Builds the rowwise matrix-product pack and writes it, with the CPU
/// sequential and parallel medians and the selected row's reference values,
/// to `directory` for the GPU comparison run.
pub(super) fn preparation_horizontalStrip_along(directory: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(directory)?;
    let pack_bytes = horizontalStrip_along_matrix_mathematicalProduct_cluster()?;
    let pack = decode_pack(&pack_bytes)?;
    let cpu_worker_count = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1);
    let expected = float_results(&implement_cluster_sequential(&pack)?)?;
    let parallel = float_results(&implement_cluster_with_parallelism(
        &pack,
        cpu_worker_count,
    )?)?;
    if parallel != expected {
        return Err("parallel CPU row product differs from sequential reference".into());
    }

    let mut sequential_samples = Vec::with_capacity(7);
    let mut parallel_samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let started = Instant::now();
        let actual = float_results(&implement_cluster_sequential(&pack)?)?;
        sequential_samples.push(started.elapsed().as_secs_f64() * 1000.0);
        if actual != expected {
            return Err("sequential CPU row product changed between samples".into());
        }

        let started = Instant::now();
        let actual = float_results(&implement_cluster_with_parallelism(
            &pack,
            cpu_worker_count,
        )?)?;
        parallel_samples.push(started.elapsed().as_secs_f64() * 1000.0);
        if actual != expected {
            return Err("parallel CPU row product differs from sequential reference".into());
        }
    }
    sequential_samples.sort_by(f64::total_cmp);
    parallel_samples.sort_by(f64::total_cmp);
    let cpu_sequential_median_ms = sequential_samples[sequential_samples.len() / 2];
    let cpu_parallel_median_ms = parallel_samples[parallel_samples.len() / 2];

    fs::write(directory.join("matrix-row.pyac"), &pack_bytes)?;
    fs::write(
        directory.join("matrix-row.expected.json"),
        serde_json::to_vec(&json!({
            "width": WIDTH,
            "selectedRow": WIDTH / 2,
            "packBytes": pack_bytes.len(),
            "cpuSequentialMedianMs": cpu_sequential_median_ms,
            "cpuParallelMedianMs": cpu_parallel_median_ms,
            "cpuParallelWorkers": cpu_worker_count,
            "values": expected,
        }))?,
    )?;
    println!(
        "PREPARED rowwise_matrix_product={}x{}x{} selected_row={} pack_bytes={} cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={}",
        WIDTH,
        WIDTH,
        WIDTH,
        WIDTH / 2,
        pack_bytes.len(),
        cpu_sequential_median_ms,
        cpu_parallel_median_ms,
        cpu_worker_count,
    );
    Ok(())
}

/// Builds a rowwise matrix-product sweep of `rows` rows and writes the sweep
/// pack, its CPU medians, and one expected-values file per row to `directory`.
pub(super) fn preparation_sweep(directory: &Path, rows: usize) -> Result<(), Box<dyn Error>> {
    if rows == 0 || rows > WIDTH {
        return Err(format!("sweep rows must be in 1..={WIDTH}").into());
    }
    fs::create_dir_all(directory)?;
    let pack_bytes = horizontalStrip_along_matrix_mathematicalProduct_batch_cluster(0, rows)?;
    let pack = decode_pack(&pack_bytes)?;
    let expected = matrix_result_bits(&implement_cluster_sequential(&pack)?)?;
    let cpu_worker_count = std::thread::available_parallelism()
        .map(|count| count.get().min(rows))
        .unwrap_or(1);
    let parallel = implement_cluster_with_parallelism(&pack, cpu_worker_count)?;
    if matrix_result_bits(&parallel)? != expected {
        return Err("parallel CPU matrix sweep differs from sequential output".into());
    }

    let mut sequential_samples = Vec::with_capacity(3);
    let mut parallel_samples = Vec::with_capacity(3);
    for _ in 0..3 {
        sequential_samples.push(time_sweep(&pack, &expected, 1)?);
        parallel_samples.push(time_sweep(&pack, &expected, cpu_worker_count)?);
    }
    sequential_samples.sort_by(f64::total_cmp);
    parallel_samples.sort_by(f64::total_cmp);
    let cpu_sequential_median_ms = sequential_samples[sequential_samples.len() / 2];
    let cpu_parallel_median_ms = parallel_samples[parallel_samples.len() / 2];

    let row_directory = directory.join("rows");
    fs::create_dir_all(&row_directory)?;
    for (row_index, row) in expected.iter().enumerate() {
        let values = row
            .iter()
            .map(|bits| f64::from(f32::from_bits(*bits)))
            .collect::<Vec<_>>();
        fs::write(
            row_directory.join(format!("matrix-row-{row_index:03}.expected.json")),
            serde_json::to_vec(&json!({ "row": row_index, "values": values }))?,
        )?;
    }

    fs::write(directory.join("matrix-sweep.pyac"), &pack_bytes)?;
    fs::write(
        directory.join("matrix-sweep.json"),
        serde_json::to_vec(&json!({
            "rows": rows,
            "width": WIDTH,
            "packBytes": pack_bytes.len(),
            "cpuSequentialMedianMs": cpu_sequential_median_ms,
            "cpuParallelMedianMs": cpu_parallel_median_ms,
            "cpuParallelWorkers": cpu_worker_count,
        }))?,
    )?;
    println!(
        "PREPARED matrix_product_sweep={}x{}x{} rows={} one_pack_bytes={} cpu_sequential_median_ms={:.3} cpu_parallel_median_ms={:.3} cpu_parallel_workers={}",
        rows,
        WIDTH,
        WIDTH,
        rows,
        pack_bytes.len(),
        cpu_sequential_median_ms,
        cpu_parallel_median_ms,
        cpu_worker_count,
    );
    Ok(())
}

fn time_sweep(
    pack: &pyac::PyacPack,
    expected: &[Vec<u32>],
    worker_count: usize,
) -> Result<f64, Box<dyn Error>> {
    let started = Instant::now();
    let values = if worker_count == 1 {
        implement_cluster_sequential(pack)?
    } else {
        implement_cluster_with_parallelism(pack, worker_count)?
    };
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    if matrix_result_bits(&values)? != expected {
        return Err(format!(
            "{} CPU matrix sweep differs from sequential reference",
            if worker_count == 1 {
                "sequential"
            } else {
                "parallel"
            }
        )
        .into());
    }
    std::hint::black_box(values);
    Ok(elapsed_ms)
}

pub(super) fn matrix_result_bits(values: &[PyacValue]) -> Result<Vec<Vec<u32>>, Box<dyn Error>> {
    values
        .iter()
        .enumerate()
        .map(|(row, value)| {
            let PyacValue::Vector(VectorElements::Float32(lanes)) = value else {
                return Err(format!(
                    "sweep row {row} returned {value:?}, expected a float32 vector"
                )
                .into());
            };
            if lanes.len() != WIDTH {
                return Err(format!(
                    "sweep row {row} returned {} lanes, expected {WIDTH}",
                    lanes.len()
                )
                .into());
            }
            Ok(lanes.clone())
        })
        .collect()
}

fn time_projection(
    pack: &pyac::PyacPack,
    worker_count: usize,
    expected: &[f64],
) -> Result<f64, Box<dyn Error>> {
    let started = Instant::now();
    let result = if worker_count == 1 {
        implement_cluster_sequential(pack)?
    } else {
        implement_cluster_with_parallelism(pack, worker_count)?
    };
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let actual = float_results(&result)?;
    if actual != expected {
        return Err(format!(
            "{} CPU projection result differs from sequential reference",
            if worker_count == 1 {
                "sequential"
            } else {
                "parallel"
            }
        )
        .into());
    }
    std::hint::black_box(actual);
    Ok(elapsed_ms)
}
pub(super) fn float_results(values: &[PyacValue]) -> Result<Vec<f64>, Box<dyn Error>> {
    let [PyacValue::Vector(VectorElements::Float32(values))] = values else {
        return Err(format!("programlet returned {values:?}, expected one float32 vector").into());
    };
    if values.len() != WIDTH {
        return Err(format!(
            "programlet returned {} lanes, expected {WIDTH}",
            values.len()
        )
        .into());
    }
    Ok(values
        .iter()
        .map(|bits| f64::from(f32::from_bits(*bits)))
        .collect())
}
