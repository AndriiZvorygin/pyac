//! Build canonical storage-backed 768×768 projection and rowwise product packs
//! and compare Housekeeper results with the Rust CPU interpreter. A mathematical
//! **matrix** is Pyac key `zric hwet` (Open English WordNet 2025
//! `n:08284561-n`). Its row operation is the **dot product**, Pyac key
//! `kl6m psas`: the sum of pairwise products of corresponding vector components
//! (the dictionary cites SUMO `MultiplicationFn`).
//!
//! Split by concern: authentication and the legacy upload frame, pack
//! preparation with its CPU timing helpers, Housekeeper response
//! verification, the cluster builders, and the codelet addenda. The entry
//! keeps the shared vocabulary (the imports and the grammar-word constants),
//! the CLI dispatch, and the tests; each concern module reaches the shared
//! vocabulary through `use super::*;`.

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

#[path = "pyac_projection_bench/addenda.rs"]
mod addenda;
#[path = "pyac_projection_bench/authentication.rs"]
mod authentication;
#[path = "pyac_projection_bench/clusters.rs"]
mod clusters;
#[path = "pyac_projection_bench/preparation.rs"]
mod preparation;
#[path = "pyac_projection_bench/verification.rs"]
mod verification;

use authentication::authenticate;
use preparation::{preparation, preparation_horizontalStrip_along, preparation_sweep};
use verification::{
    parallelExperimentCheck, parallelExperimentCheck_horizontalStrip_along, parallelExperimentCheck_sweep,
};

#[cfg(test)]
use addenda::addenda_projection_program;
#[cfg(test)]
use clusters::{
    projection_cluster, horizontalStrip_along_matrix_mathematicalProduct_batch_cluster,
    horizontalStrip_along_matrix_mathematicalProduct_cluster, horizontalStrip_along_matrix_mathematicalProduct_cluster_for_horizontalStrip,
};
#[cfg(test)]
use preparation::{float_results, matrix_result_bits};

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
            preparation_horizontalStrip_along(Path::new(&directory))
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
            parallelExperimentCheck_horizontalStrip_along(Path::new(&directory), Path::new(&response), wall_ms)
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

#[cfg(test)]
mod tests {
    use super::{
        PARAGRAPH_MOOD, WIDTH, addenda_projection_program, decode_pack, projection_cluster,
        horizontalStrip_along_matrix_mathematicalProduct_batch_cluster,
        horizontalStrip_along_matrix_mathematicalProduct_cluster,
    };

    #[test]
    fn host_parallel_projection_identicalEquivalent_the_sequential_reference() {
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
    fn horizontalStrip_along_matrix_mathematicalProduct_identicalEquivalent_sequential_and_parallel_cpu_execution() {
        let pack = decode_pack(
            &horizontalStrip_along_matrix_mathematicalProduct_cluster().expect("rowwise matrix pack"),
        )
        .expect("valid rowwise matrix pack");
        let sequential = pyac::implement_cluster_sequential(&pack).expect("sequential CPU result");
        let parallel =
            pyac::implement_cluster_with_parallelism(&pack, 4).expect("four-worker CPU result");

        assert_eq!(parallel, sequential);
        let values = super::float_results(&sequential).expect("float32 output row");
        assert_eq!(values.len(), WIDTH);
    }

    #[test]
    fn matrix_sweep_packet_supports_more_than_64_horizontalStrip_plural_in_unitOne_cluster() {
        const TEST_ROWS: usize = 72;
        let bytes = horizontalStrip_along_matrix_mathematicalProduct_batch_cluster(0, TEST_ROWS)
            .expect("72-row sweep pack");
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
            &super::horizontalStrip_along_matrix_mathematicalProduct_cluster_for_horizontalStrip(0)
                .expect("row zero matrix pack"),
        )
        .expect("valid row zero matrix pack");
        let single = pyac::implement_cluster_sequential(&single_pack).expect("row zero CPU result");
        assert_eq!(
            super::matrix_result_bits(&single).expect("row zero output"),
            [rows[0].clone()]
        );
    }
}
