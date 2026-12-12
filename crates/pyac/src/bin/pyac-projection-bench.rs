//! Build canonical storage-backed 768×768 projection and rowwise product packs
//! and compare Housekeeper results with the Rust CPU interpreter. A mathematical
//! **matrix** is Pyac key `zric hwet` (Open English WordNet 2025
//! `n:08284561-n`). Its row operation is the **dot product**, Pyac key
//! `kl6m psas`: the sum of pairwise products of corresponding vector components
//! (the dictionary cites SUMO `MultiplicationFn`).

use std::error::Error;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::Instant;

use pyac::{
    PyacValue, VectorElements, decode_pack, encode_pack, implement_cluster_sequential,
    implement_cluster_with_parallelism,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const WIDTH: usize = 768;
const INPUT_NAME: u16 = 0x4ac6; // `nrup`, input.
const OUTPUT_NAME: u16 = 0x4930; // `hnap`, answer.
/// **weight**, Pyac key `psin` (Open English WordNet 2025 `n:05034009-n`,
/// *"the vertical force exerted by a mass as a result of gravity"*). This is the
/// nearest cited sense: a tensor's weight has no entry of its own, and the
/// physical sense is the one the volume carries for the spelling.
const WEIGHTS_NAME: u16 = 0x6844;
const ROUTINE_NAME: [u32; 2] = [0xeb0b, 0x49b3]; // `lyec djap`, linear algebra.
const NAME_TYPE: u32 = 0x225e;
const TEXT_QUOTE: u32 = 0x0e1d;
const NUMBER_QUOTE: u32 = 0x881d;
const NOMINATIVE: u32 = 0x24de;
const ACCUSATIVE: u32 = 0x245e;
const SOURCE: u32 = 0x313e;
const DESTINATION: u32 = 0x243e;
const LOCATIVE: u32 = 0x615f;
const SEQUENCE_WAY: u32 = 0x6127;
const INSTRUMENTAL: u32 = 0x287e;
const COMITATIVE: u32 = 0x490f;
const ESSIVE: u32 = 0x414f;
const REALIS: u32 = 0x217e;
const DEFINITION_MOOD: u32 = 0x5217;
const RETURN_MOOD: u32 = 0x2d9e;
const PARAGRAPH_MOOD: u32 = 0x4e27;
const CEREMONY: u32 = 0xe8c9;
const FROM_INDEX: u32 = 0x4baf;
const TO_INDEX: u32 = 0x5167;
const GENITIVE_CASE: u32 = 0x215e;
const THIS_WORD: u32 = 0x4a57;
const NUMBER_TYPE: u32 = 0x327e;
const VARIABLE: u32 = 0xc8c4;
const FLOAT_CLASS: u32 = 0x4067; // `fyih`, floating-point grammar class.
const FLOAT32_WIDTH: u32 = 0x289e; // `pu`, 32-bit width.
const VECTOR_GRAMMAR: u32 = 0x2ede; // `ve`, vector grammar marker.
const FLOAT32_VECTOR_TYPE: [u32; 3] = [FLOAT_CLASS, FLOAT32_WIDTH, VECTOR_GRAMMAR];
const STORAGE_PART: u32 = 0x6a84;
const STORAGE_MODULE: u32 = 0xec01;
const DEFINITION: u32 = 0x5217;
const SCALAR_WORD: u32 = 0x0d62;
const PRODUCE_WORD: u32 = 0x8944;
const DEONTIC: u32 = 0x295e;
const IDENTITY_WORD: u16 = 0xc898;
const HANDSHAKE_WORD: u16 = 0x11d0;
const CODELET_WORDS: usize = 16;
const PAYLOAD_WORDS: usize = CODELET_WORDS - 1;

fn main() {
    if let Err(error) = run() {
        eprintln!("projection-bench: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("prepare") => {
            let directory = args.next().ok_or("prepare requires an output directory")?;
            if args.next().is_some() {
                return Err("too many prepare arguments".into());
            }
            preparation(Path::new(&directory))
        }
        Some("prepare-rowwise") => {
            let directory = args.next().ok_or("prepare-rowwise requires an output directory")?;
            if args.next().is_some() {
                return Err("too many prepare-rowwise arguments".into());
            }
            preparation_rowwise(Path::new(&directory))
        }
        Some("prepare-sweep") => {
            let directory = args.next().ok_or("prepare-sweep requires an output directory")?;
            let rows = args
                .next()
                .map(|value| value.parse::<usize>())
                .transpose()?
                .unwrap_or(WIDTH);
            if args.next().is_some() {
                return Err("too many prepare-sweep arguments".into());
            }
            preparation_sweep(Path::new(&directory), rows)
        }
        Some("authenticate") => {
            let pack = args.next().ok_or("authenticate requires the job pack")?;
            let output = args.next().ok_or("authenticate requires an output stream")?;
            let username = args.next().ok_or("authenticate requires a username")?;
            let host_id = args.next().ok_or("authenticate requires a host id")?;
            let handle_id = args.next().ok_or("authenticate requires a handle id")?;
            let secret_path = args.next().ok_or("authenticate requires a secret file")?;
            if args.next().is_some() {
                return Err("too many authenticate arguments".into());
            }
            authenticate(
                Path::new(&pack),
                Path::new(&output),
                &username,
                &host_id,
                &handle_id,
                Path::new(&secret_path),
            )
        }
        Some("verify") => {
            let directory = args.next().ok_or("verify requires the benchmark directory")?;
            let response = args.next().ok_or("verify requires a Housekeeper response file")?;
            let wall_ms = args
                .next()
                .ok_or("verify requires Housekeeper wall time in milliseconds")?
                .parse::<f64>()?;
            if args.next().is_some() {
                return Err("too many verify arguments".into());
            }
            parallelExperimentCheck(Path::new(&directory), Path::new(&response), wall_ms)
        }
        Some("verify-rowwise") => {
            let directory = args.next().ok_or("verify-rowwise requires the benchmark directory")?;
            let response = args.next().ok_or("verify-rowwise requires a Housekeeper response file")?;
            let wall_ms = args
                .next()
                .ok_or("verify-rowwise requires Housekeeper wall time in milliseconds")?
                .parse::<f64>()?;
            if args.next().is_some() {
                return Err("too many verify-rowwise arguments".into());
            }
            parallelExperimentCheck_rowwise(Path::new(&directory), Path::new(&response), wall_ms)
        }
        Some("verify-sweep") => {
            let directory = args.next().ok_or("verify-sweep requires the sweep directory")?;
            let response = args.next().ok_or("verify-sweep requires a Housekeeper response file")?;
            let wall_ms = args
                .next()
                .ok_or("verify-sweep requires Housekeeper wall time in milliseconds")?
                .parse::<f64>()?;
            if args.next().is_some() {
                return Err("too many verify-sweep arguments".into());
            }
            parallelExperimentCheck_sweep(Path::new(&directory), Path::new(&response), wall_ms)
        }
        _ => Err("usage: pyac-projection-bench prepare <directory> | prepare-rowwise <directory> | prepare-sweep <directory> [rows] | authenticate <job.pyac> <upload.pyac> <username> <host-id> <handle-id> <secret.pya> | verify <directory> <response.json> <housekeeper-wall-ms> | verify-rowwise <directory> <response.json> <housekeeper-wall-ms> | verify-sweep <directory> <response.json> <housekeeper-wall-ms>".into()),
    }
}

fn authenticate(
    pack_path: &Path,
    output_path: &Path,
    username: &str,
    host_id: &str,
    handle_id: &str,
    secret_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let pack = fs::read(pack_path)?;
    authenticate_pack(
        &pack,
        output_path,
        username,
        host_id,
        handle_id,
        secret_path,
    )
}

fn authenticate_pack(
    pack: &[u8],
    output_path: &Path,
    username: &str,
    host_id: &str,
    handle_id: &str,
    secret_path: &Path,
) -> Result<(), Box<dyn Error>> {
    validityConfirmation_identifier(username, "username")?;
    validityConfirmation_identifier(host_id, "host id")?;
    validityConfirmation_identifier(handle_id, "handle id")?;
    decode_pack(pack)?;
    let secret = read_shared_secret(secret_path)?;

    let mut nonce = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut nonce)?;
    let job_frame = legacy_wrap_payload(pack)?;
    let digest = Sha256::digest(&job_frame);
    let message = signed_message(username, host_id, &nonce, handle_id, &digest);
    let signature = hmac_sha256(secret.as_bytes(), &message);

    // This field order follows Housekeeper's current `/submit-pyac` decoder.
    // Values are authenticated by their parsed roles, independent of display order.
    let mut tokens = Vec::with_capacity(110);
    let mut boundaries = Vec::with_capacity(12);
    push(&mut tokens, &mut boundaries, 0x225e, false); // name
    push(
        &mut tokens,
        &mut boundaries,
        u32::from(IDENTITY_WORD),
        false,
    );
    push(&mut tokens, &mut boundaries, NOMINATIVE, true); // su: username
    push_textualMatter(&mut tokens, &mut boundaries, username)?;
    push(&mut tokens, &mut boundaries, ACCUSATIVE, true); // ob: host
    push_textualMatter(&mut tokens, &mut boundaries, host_id)?;
    push(&mut tokens, &mut boundaries, SOURCE, true); // from: handle
    push_textualMatter(&mut tokens, &mut boundaries, handle_id)?;
    push(&mut tokens, &mut boundaries, DESTINATION, true); // to: nonce
    push_auth_u16_vector(&mut tokens, &mut boundaries, &nonce_words(&nonce));
    push(&mut tokens, &mut boundaries, LOCATIVE, true); // at: HMAC
    push_auth_u16_vector(&mut tokens, &mut boundaries, &byte_words(&signature));
    push(&mut tokens, &mut boundaries, INSTRUMENTAL, true); // by: pack digest
    push_auth_u16_vector(&mut tokens, &mut boundaries, &byte_words(&digest));
    push(&mut tokens, &mut boundaries, COMITATIVE, true); // with: handshake
    push(
        &mut tokens,
        &mut boundaries,
        u32::from(HANDSHAKE_WORD),
        false,
    );
    push(&mut tokens, &mut boundaries, DEONTIC, true);

    let auth_pack = encode_indexed_sentence(&tokens, &boundaries)?;
    let mut stream = auth_pack;
    stream.extend_from_slice(&job_frame);
    fs::write(output_path, stream)?;
    println!(
        "AUTHENTICATED handle={handle_id} job_bytes={} upload_bytes={}",
        pack.len(),
        fs::metadata(output_path)?.len()
    );
    Ok(())
}

/// **identifier**, Pyac identifier `hdif tyec` (Open English WordNet 2025
/// `n:07285306-n`): *"a symbol that establishes the identity of the one bearing
/// it"*. Confirms that a value is a valid ASCII identifier of 1-14 characters.
fn validityConfirmation_identifier(value: &str, label: &str) -> Result<(), Box<dyn Error>> {
    if value.is_empty()
        || value.len() > 14
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
    {
        return Err(format!("{label} must be 1-14 ASCII identifier characters").into());
    }
    Ok(())
}

fn read_shared_secret(path: &Path) -> Result<String, Box<dyn Error>> {
    let source = fs::read_to_string(path)?;
    let prefix = "exists su name gpu authentication key ob text ";
    let suffix = " be text ya";
    let mut secrets = Vec::new();
    for line in source.lines().map(str::trim) {
        let Some(encoded) = line
            .strip_prefix(prefix)
            .and_then(|line| line.strip_suffix(suffix))
        else {
            continue;
        };
        let secret: String = serde_json::from_str(encoded.trim())?;
        if secret.is_empty() {
            return Err("Housekeeper authentication key must be non-empty".into());
        }
        secrets.push(secret);
    }
    if secrets.len() != 1 {
        return Err("secret file must declare exactly one GPU authentication key".into());
    }
    Ok(secrets.remove(0))
}

fn signed_message(
    username: &str,
    host_id: &str,
    nonce: &[u8; 16],
    handle_id: &str,
    digest: &[u8],
) -> Vec<u8> {
    [
        "pyac-vliw-upload-v1".to_owned(),
        username.to_owned(),
        host_id.to_owned(),
        hexadecimal(nonce),
        handle_id.to_owned(),
        hexadecimal(digest),
    ]
    .join("\0")
    .into_bytes()
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut normalized_key = [0u8; 64];
    if key.len() > normalized_key.len() {
        normalized_key[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        normalized_key[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + message.len());
    let mut outer = Vec::with_capacity(96);
    for byte in normalized_key {
        inner.push(byte ^ 0x36);
        outer.push(byte ^ 0x5c);
    }
    inner.extend_from_slice(message);
    outer.extend_from_slice(&Sha256::digest(inner));
    Sha256::digest(outer).into()
}

/// **hexadecimal**, Pyac identifier `hse2m` (Open English WordNet 2025
/// `a:02752412-a`): *"of or pertaining to a number system having 16 as its
/// base"*. Renders each byte of `bytes` as two lowercase base-16 digits.
fn hexadecimal(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(DIGITS[usize::from(byte >> 4)]));
        result.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    result
}

fn push(tokens: &mut Vec<u16>, boundaries: &mut Vec<bool>, word: u32, boundary: bool) {
    tokens.push(word as u16);
    boundaries.push(boundary);
}

fn push_textualMatter(
    tokens: &mut Vec<u16>,
    boundaries: &mut Vec<bool>,
    text: &str,
) -> Result<(), Box<dyn Error>> {
    if !text.is_ascii() || text.is_empty() || text.len() >= 15 {
        return Err("Housekeeper identity text must be 1-14 ASCII characters".into());
    }
    push(tokens, boundaries, TEXT_QUOTE, false);
    push(tokens, boundaries, text.len() as u32, false);
    for byte in text.bytes() {
        push(tokens, boundaries, u32::from(byte), false);
    }
    Ok(())
}

fn push_auth_u16_vector(tokens: &mut Vec<u16>, boundaries: &mut Vec<bool>, values: &[u16]) {
    let thickness = match values.len() {
        8 => 3,
        16 => 4,
        _ => unreachable!("Housekeeper only authenticates 8- and 16-word vectors"),
    };
    push(
        tokens,
        boundaries,
        (4 << 13) | (1 << 11) | (thickness << 8) | 0x1d,
        false,
    );
    for value in values {
        push(tokens, boundaries, u32::from(*value), false);
    }
}

fn byte_words(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect()
}

fn nonce_words(nonce: &[u8; 16]) -> Vec<u16> {
    byte_words(nonce)
}

fn encode_indexed_sentence(tokens: &[u16], boundaries: &[bool]) -> Result<Vec<u8>, Box<dyn Error>> {
    if tokens.is_empty() || tokens.len() != boundaries.len() {
        return Err("invalid authentication sentence token layout".into());
    }
    let mut codelets = Vec::with_capacity(tokens.len().div_ceil(PAYLOAD_WORDS));
    for (codelet_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
        let is_final = codelet_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(is_final);
        let start = codelet_index * PAYLOAD_WORDS;
        for (offset, word) in chunk.iter().copied().enumerate() {
            let boundary = boundaries[start + offset];
            if boundary == is_final {
                codelet[0] |= 1 << (offset + 1);
            }
            codelet[offset + 1] = word;
        }
        codelets.push(codelet);
    }
    legacy_frame(&codelets)
}

fn legacy_frame(codelets: &[[u16; CODELET_WORDS]]) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut payload = Vec::with_capacity(codelets.len() * 32);
    for codelet in codelets {
        for word in codelet {
            payload.extend_from_slice(&word.to_le_bytes());
        }
    }
    legacy_wrap_payload(&payload)
}

fn legacy_wrap_payload(payload: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    if payload.is_empty() || payload.len() % 32 != 0 {
        return Err("Housekeeper VLIW frame payload must contain complete codelets".into());
    }
    let codelet_count = u32::try_from(payload.len() / 32)?;
    let total_bytes = u32::try_from(
        32usize
            .checked_add(payload.len())
            .ok_or("frame too large")?,
    )?;
    let mut frame = vec![0u8; 32];
    frame[..8].copy_from_slice(b"PYACVLIW");
    frame[8..10].copy_from_slice(&1u16.to_le_bytes());
    frame[10..12].copy_from_slice(&16u16.to_le_bytes());
    frame[12..14].copy_from_slice(&16u16.to_le_bytes());
    frame[14..16].copy_from_slice(&32u16.to_le_bytes());
    frame[16..20].copy_from_slice(&codelet_count.to_le_bytes());
    frame[20..24].copy_from_slice(&32u32.to_le_bytes());
    frame[24..28].copy_from_slice(&total_bytes.to_le_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

/// **preparation**, Pyac key `prip` (Open English WordNet 2025
/// `n:01145325-n`): *"the activity of putting or setting in order in advance
/// of some act or purpose"*. Builds the canonical projection pack and writes
/// it, with the CPU reference values and worker-scaling timings, to
/// `directory` for the GPU comparison run.
fn preparation(directory: &Path) -> Result<(), Box<dyn Error>> {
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
fn preparation_rowwise(directory: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(directory)?;
    let pack_bytes = rowwise_matrix_product_cluster()?;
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
fn preparation_sweep(directory: &Path, rows: usize) -> Result<(), Box<dyn Error>> {
    if rows == 0 || rows > WIDTH {
        return Err(format!("sweep rows must be in 1..={WIDTH}").into());
    }
    fs::create_dir_all(directory)?;
    let pack_bytes = rowwise_matrix_product_batch_cluster(0, rows)?;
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

fn matrix_result_bits(values: &[PyacValue]) -> Result<Vec<Vec<u32>>, Box<dyn Error>> {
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

fn parallelExperimentCheck(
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

fn parallelExperimentCheck_rowwise(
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

fn parallelExperimentCheck_sweep(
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

fn float_results(values: &[PyacValue]) -> Result<Vec<f64>, Box<dyn Error>> {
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

fn projection_cluster() -> Result<Vec<u8>, Box<dyn Error>> {
    let input = (0..WIDTH)
        .map(|lane| (lane % 11) as f32 / 13.0 - 0.25)
        .collect::<Vec<_>>();
    let matrix = (0..WIDTH * WIDTH)
        .map(|index| ((index * 7 + index / WIDTH * 3) % 17) as f32 / 19.0 - 0.4)
        .collect::<Vec<_>>();

    let mut codelets = Vec::with_capacity(81_000);
    addenda_projection_program(&mut codelets);
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &input,
        &[WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &matrix,
        &[WIDTH as u16, WIDTH as u16],
        "weights.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

fn rowwise_matrix_product_cluster() -> Result<Vec<u8>, Box<dyn Error>> {
    rowwise_matrix_product_cluster_for_row(WIDTH / 2)
}

fn rowwise_matrix_product_cluster_for_row(selected_row: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    if selected_row >= WIDTH {
        return Err(format!("row {selected_row} is outside the {WIDTH}-row matrix").into());
    }
    let (left, right_transposed) = rowwise_matrix_product_inputs();

    let mut codelets = Vec::with_capacity(160_000);
    addenda_rowwise_matrix_product_program(&mut codelets, selected_row);
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &left,
        &[WIDTH as u16, WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &right_transposed,
        &[WIDTH as u16, WIDTH as u16],
        // Longer than 14 UTF-16 units on purpose: a wide locator seals its
        // indexed codelet and continues in raw codelets, and shortening this
        // name silently drops that path from the test.
        "weight-transposed.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

fn rowwise_matrix_product_batch_cluster(
    row_start: usize,
    row_count: usize,
) -> Result<Vec<u8>, Box<dyn Error>> {
    if row_count == 0 || row_count > WIDTH || row_start + row_count > WIDTH {
        return Err("matrix sweep batch has an invalid row range".into());
    }
    let (left, right_transposed) = rowwise_matrix_product_inputs();
    let mut codelets = Vec::with_capacity(160_000 + row_count * 96);
    let mut section_label = OUTPUT_NAME;
    for row_offset in 0..row_count {
        let row = row_start + row_offset;
        // Give every row section a legal, unique root label. The section index
        // carries ordering; these labels are internal identifiers only.
        section_label = pyac_vliw_core::word_code::next_legal_root(section_label)
            .ok_or("matrix sweep section labels exhausted the root sequence")?;
        addenda_auto_sentence(
            &mut codelets,
            &[
                NAME_TYPE,
                u32::from(section_label),
                NOMINATIVE,
                STORAGE_MODULE,
                STORAGE_PART,
                DEFINITION_MOOD,
            ],
        );
        addenda_rowwise_matrix_product_program(&mut codelets, row);
        addenda_auto_sentence(
            &mut codelets,
            &[
                NAME_TYPE,
                u32::from(section_label),
                NOMINATIVE,
                STORAGE_MODULE,
                STORAGE_PART,
                PARAGRAPH_MOOD,
            ],
        );
    }
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &left,
        &[WIDTH as u16, WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &right_transposed,
        &[WIDTH as u16, WIDTH as u16],
        // Longer than 14 UTF-16 units on purpose: a wide locator seals its
        // indexed codelet and continues in raw codelets, and shortening this
        // name silently drops that path from the test.
        "weight-transposed.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

fn rowwise_matrix_product_inputs() -> (Vec<f32>, Vec<f32>) {
    let left = (0..WIDTH * WIDTH)
        .map(|index| ((index * 3 + index / WIDTH) % 13) as f32 / 17.0 - 0.2)
        .collect();
    let right_transposed = (0..WIDTH * WIDTH)
        .map(|index| ((index * 7 + index / WIDTH * 3) % 17) as f32 / 19.0 - 0.4)
        .collect();
    (left, right_transposed)
}

fn addenda_projection_program(codelets: &mut Vec<[u16; CODELET_WORDS]>) {
    let mut definition = vec![NAME_TYPE];
    definition.extend(ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(INPUT_NAME)],
    ));
    definition.push(SOURCE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(WEIGHTS_NAME)],
    ));
    definition.push(INSTRUMENTAL);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    definition.extend([DESTINATION, CEREMONY, DEFINITION_MOOD]);
    addenda_auto_sentence(codelets, &definition);

    addenda_mutable_output_vector(codelets, u32::from(OUTPUT_NAME), WIDTH as u32);
    addenda_sentence(
        codelets,
        &[
            NAME_TYPE,
            u32::from(INPUT_NAME),
            ACCUSATIVE,
            NAME_TYPE,
            u32::from(OUTPUT_NAME),
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            u32::from(WEIGHTS_NAME),
            INSTRUMENTAL,
            SCALAR_WORD,
            PRODUCE_WORD,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 17],
    );
    addenda_auto_sentence(
        codelets,
        &[NAME_TYPE, u32::from(OUTPUT_NAME), NOMINATIVE, RETURN_MOOD],
    );
    addenda_auto_sentence(codelets, &[PARAGRAPH_MOOD]);
    let mut invocation = vec![
        NAME_TYPE,
        u32::from(INPUT_NAME),
        SOURCE,
        NAME_TYPE,
        u32::from(WEIGHTS_NAME),
        INSTRUMENTAL,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        WIDTH as u32,
        TO_INDEX,
    ];
    invocation.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    invocation.push(DESTINATION);
    invocation.extend(ROUTINE_NAME);
    invocation.push(DEONTIC);
    addenda_auto_sentence(codelets, &invocation);
}

fn addenda_rowwise_matrix_product_program(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    selected_row: usize,
) {
    let mut definition = vec![NAME_TYPE];
    definition.extend(ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(INPUT_NAME)],
    ));
    definition.push(SOURCE);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(WEIGHTS_NAME)],
    ));
    definition.extend([INSTRUMENTAL, NUMBER_QUOTE, 0, SEQUENCE_WAY]);
    definition.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    definition.extend([DESTINATION, CEREMONY, DEFINITION_MOOD]);
    addenda_auto_sentence(codelets, &definition);

    addenda_mutable_output_vector(codelets, u32::from(OUTPUT_NAME), WIDTH as u32);
    addenda_sentence(
        codelets,
        &[
            NAME_TYPE,
            u32::from(INPUT_NAME),
            ACCUSATIVE,
            NAME_TYPE,
            u32::from(OUTPUT_NAME),
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            u32::from(WEIGHTS_NAME),
            INSTRUMENTAL,
            THIS_WORD,
            GENITIVE_CASE,
            SEQUENCE_WAY,
            GENITIVE_CASE,
            NUMBER_TYPE,
            SEQUENCE_WAY,
            SCALAR_WORD,
            PRODUCE_WORD,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 20, 23],
    );
    addenda_auto_sentence(
        codelets,
        &[NAME_TYPE, u32::from(OUTPUT_NAME), NOMINATIVE, RETURN_MOOD],
    );
    addenda_auto_sentence(codelets, &[PARAGRAPH_MOOD]);

    let mut invocation = vec![
        NAME_TYPE,
        u32::from(INPUT_NAME),
        SOURCE,
        NAME_TYPE,
        u32::from(WEIGHTS_NAME),
        INSTRUMENTAL,
        NUMBER_QUOTE,
        selected_row as u32,
        SEQUENCE_WAY,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        WIDTH as u32,
        TO_INDEX,
    ];
    invocation.extend(specified_name(
        &FLOAT32_VECTOR_TYPE,
        &[u32::from(OUTPUT_NAME)],
    ));
    invocation.push(DESTINATION);
    invocation.extend(ROUTINE_NAME);
    invocation.push(DEONTIC);
    addenda_auto_sentence(codelets, &invocation);
}

fn specified_name(kind: &[u32], name: &[u32]) -> Vec<u32> {
    let mut field = kind.to_vec();
    field.push(NAME_TYPE);
    field.extend_from_slice(name);
    field
}

fn addenda_mutable_output_vector(codelets: &mut Vec<[u16; CODELET_WORDS]>, name: u32, length: u32) {
    let mut tokens = specified_name(&FLOAT32_VECTOR_TYPE, &[name]);
    tokens.push(NOMINATIVE);
    tokens.extend([NUMBER_QUOTE, length]);
    tokens.extend([INSTRUMENTAL, VARIABLE, REALIS]);
    addenda_auto_sentence(codelets, &tokens);
}

fn addenda_auto_sentence(codelets: &mut Vec<[u16; CODELET_WORDS]>, tokens: &[u32]) {
    let boundaries = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| {
            matches!(
                **token,
                NOMINATIVE
                    | ACCUSATIVE
                    | ESSIVE
                    | DESTINATION
                    | SOURCE
                    | INSTRUMENTAL
                    | FROM_INDEX
                    | TO_INDEX
                    | LOCATIVE
                    | SEQUENCE_WAY
                    | GENITIVE_CASE
                    | REALIS
                    | DEONTIC
                    | DEFINITION_MOOD
                    | RETURN_MOOD
                    | PARAGRAPH_MOOD
            )
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    addenda_sentence(codelets, tokens, &boundaries);
}

fn addenda_sentence(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    tokens: &[u32],
    boundaries: &[usize],
) {
    for (chunk_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
        let final_codelet = (chunk_index + 1) * PAYLOAD_WORDS >= tokens.len();
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(final_codelet);
        let offset = chunk_index * PAYLOAD_WORDS;
        for (slot, token) in chunk.iter().enumerate() {
            codelet[slot + 1] = *token as u16;
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        codelets.push(codelet);
    }
}

/// Append one immutable storage section.
///
/// `locator` is the compile-time source filename carried in the `source` field
/// as a text quote. A text quote of more than 14 units must seal its indexed
/// codelet and continue in raw codelets — that is the layout `text_encode`
/// writes and `collect_sentence` requires — so this cannot be a plain 15-token
/// chunk once the locator is long.
fn addenda_storage_section(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    name: u16,
    values: &[f32],
    dimensions: &[u16],
    locator: &str,
) -> Result<(), Box<dyn Error>> {
    let byte_length = u32::try_from(values.len() * 4)?;
    let units: Vec<u16> = locator.encode_utf16().collect();
    let count = units.len();

    let head = [
        NAME_TYPE,
        u32::from(name),
        NOMINATIVE,
        TEXT_QUOTE,
        count as u32,
    ];
    let mut tail: Vec<u32> = vec![SOURCE];
    push_u16_vector(&mut tail, &[byte_length as u16, (byte_length >> 16) as u16]);
    tail.push(INSTRUMENTAL);
    tail.extend([FLOAT_CLASS, FLOAT32_WIDTH]);
    tail.push(ESSIVE);
    push_u16_vector(&mut tail, dimensions);
    tail.extend([
        COMITATIVE,
        u32::from(STORAGE_PART),
        u32::from(STORAGE_MODULE),
        DEFINITION,
    ]);

    if count <= 14 {
        // Short locator: one logical stream, chunked 15 tokens per codelet.
        let mut tokens = head.to_vec();
        tokens.extend(units.iter().map(|unit| u32::from(*unit)));
        tokens.extend(tail.iter().copied());
        let mut boundaries = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            if matches!(
                *token,
                NOMINATIVE | SOURCE | INSTRUMENTAL | ESSIVE | COMITATIVE | DEFINITION
            ) {
                boundaries.push(index);
            }
        }
        push_indexed_tokens(codelets, &tokens, &boundaries);
    } else {
        // Wide locator: seal the indexed codelet after the unit count, write the
        // units as raw codelets, then continue the sentence in a new codelet.
        let mut sealed = [0u16; CODELET_WORDS];
        sealed[0] = 0; // not the final codelet
        for (offset, token) in head.iter().enumerate() {
            sealed[offset + 1] = *token as u16;
            // A boundary is a cleared bit in a non-final codelet.
            if *token != NOMINATIVE {
                sealed[0] |= 1 << (offset + 1);
            }
        }
        codelets.push(sealed);

        for chunk in units.chunks(CODELET_WORDS) {
            let mut codelet = [0u16; CODELET_WORDS];
            for (slot, unit) in chunk.iter().enumerate() {
                codelet[slot] = *unit;
            }
            codelets.push(codelet);
        }

        let mut boundaries = Vec::new();
        for (index, token) in tail.iter().enumerate() {
            if matches!(
                *token,
                NOMINATIVE | SOURCE | INSTRUMENTAL | ESSIVE | COMITATIVE | DEFINITION
            ) {
                boundaries.push(index);
            }
        }
        push_indexed_tokens(codelets, &tail, &boundaries);
    }

    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for chunk in bytes.chunks(PAYLOAD_WORDS * 2) {
        let mut codelet = [0u16; CODELET_WORDS];
        for (index, byte) in chunk.iter().enumerate() {
            codelet[1 + index / 2] |= u16::from(*byte) << ((index % 2) * 8);
        }
        codelets.push(codelet);
    }
    Ok(())
}

/// Pack logical tokens 15 per codelet, marking each listed boundary.
fn push_indexed_tokens(
    codelets: &mut Vec<[u16; CODELET_WORDS]>,
    tokens: &[u32],
    boundaries: &[usize],
) {
    let codelet_count = tokens.len().div_ceil(PAYLOAD_WORDS);
    for chunk_index in 0..codelet_count {
        let start = chunk_index * PAYLOAD_WORDS;
        let chunk = &tokens[start..(start + PAYLOAD_WORDS).min(tokens.len())];
        let final_chunk = chunk_index + 1 == codelet_count;
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(final_chunk);
        for (offset, token) in chunk.iter().enumerate() {
            codelet[offset + 1] = *token as u16;
            if boundaries.contains(&(start + offset)) == final_chunk {
                codelet[0] |= 1 << (offset + 1);
            }
        }
        codelets.push(codelet);
    }
}

fn push_u16_vector(tokens: &mut Vec<u32>, values: &[u16]) {
    let thickness = match values.len() {
        2 => 1,
        4 => 2,
        8 => 3,
        16 => 4,
        3 => 7,
        _ => 6,
    };
    tokens.push((4 << 13) | (1 << 11) | (thickness << 8) | 0x1d);
    if thickness == 6 {
        tokens.push(values.len() as u32);
    }
    tokens.extend(values.iter().map(|value| u32::from(*value)));
}

#[cfg(test)]
mod tests {
    use super::{
        PARAGRAPH_MOOD, WIDTH, addenda_projection_program, decode_pack, projection_cluster,
        rowwise_matrix_product_batch_cluster, rowwise_matrix_product_cluster,
    };

    #[test]
    fn host_parallel_projection_matches_the_sequential_reference() {
        let pack = decode_pack(&projection_cluster().expect("projection pack"))
            .expect("valid projection pack");
        let sequential = pyac::implement_cluster_sequential(&pack).expect("sequential CPU result");
        let parallel =
            pyac::implement_cluster_with_parallelism(&pack, 4).expect("four-worker CPU result");
        let default = pyac::implement_cluster(&pack).expect("default CPU result");

        assert_eq!(parallel, sequential);
        assert_eq!(default, sequential);
    }

    #[test]
    fn projection_routine_uses_bare_paragraph_close() {
        let mut codelets = Vec::new();
        addenda_projection_program(&mut codelets);
        let close = codelets
            .iter()
            .find(|codelet| codelet[1..].contains(&(PARAGRAPH_MOOD as u16)))
            .expect("paragraph close codelet");

        assert_eq!(close[1], PARAGRAPH_MOOD as u16);
        assert!(close[2..].iter().all(|word| *word == 0));
    }

    #[test]
    fn rowwise_matrix_product_matches_sequential_and_parallel_cpu_execution() {
        let pack = decode_pack(&rowwise_matrix_product_cluster().expect("rowwise matrix pack"))
            .expect("valid rowwise matrix pack");
        let sequential = pyac::implement_cluster_sequential(&pack).expect("sequential CPU result");
        let parallel =
            pyac::implement_cluster_with_parallelism(&pack, 4).expect("four-worker CPU result");

        assert_eq!(parallel, sequential);
        let values = super::float_results(&sequential).expect("float32 output row");
        assert_eq!(values.len(), WIDTH);
    }

    #[test]
    fn matrix_sweep_packet_supports_more_than_64_rows_in_one_cluster() {
        const TEST_ROWS: usize = 72;
        let bytes = rowwise_matrix_product_batch_cluster(0, TEST_ROWS).expect("72-row sweep pack");
        let pack = decode_pack(&bytes).expect("valid sectioned matrix sweep batch");
        let executable_codelet_count = pyac::preparation_storage_section(&pack.codelets)
            .expect("matrix sweep storage sections")
            .executable_codelet_count;
        let mut scanned_sections =
            std::vec![pyac_vliw_core::ProgramletSection::EMPTY; executable_codelet_count];
        let mut section_name_slots = std::vec![0; executable_codelet_count * 2];
        let scan_count = pyac_vliw_core::scan_numeric_programlet_sections(
            pack.codelets.as_flattened(),
            executable_codelet_count,
            &mut scanned_sections,
            &mut section_name_slots,
        )
        .expect("scan all section headers");
        assert_eq!(scan_count, TEST_ROWS);
        let sequential = pyac::implement_cluster_sequential(&pack).expect("sequential CPU result");
        let parallel =
            pyac::implement_cluster_with_parallelism(&pack, 2).expect("two-worker CPU result");

        assert_eq!(parallel, sequential);
        let rows = super::matrix_result_bits(&sequential).expect("float32 result rows");
        assert_eq!(rows.len(), TEST_ROWS);
        assert_eq!(rows[0].len(), WIDTH);
        assert_eq!(rows[1].len(), WIDTH);
        assert_ne!(rows[0], rows[1]);

        let single_pack = decode_pack(
            &super::rowwise_matrix_product_cluster_for_row(0).expect("row zero matrix pack"),
        )
        .expect("valid row zero matrix pack");
        let single = pyac::implement_cluster_sequential(&single_pack).expect("row zero CPU result");
        assert_eq!(
            super::matrix_result_bits(&single).expect("row zero output"),
            [rows[0].clone()]
        );
    }
}
