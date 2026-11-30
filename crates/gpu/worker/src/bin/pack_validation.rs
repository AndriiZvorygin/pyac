use axum::http::StatusCode;

use super::ApiError;

pub(super) const MAX_PACK_BYTES: usize = u32::MAX as usize;
const HOUSEKEEPER_MAGIC: &[u8; 8] = b"PYACVLIW";
const HOUSEKEEPER_HEADER_BYTES: usize = 32;

pub(super) fn validate_pack(job_id: String, pack: Vec<u8>) -> Result<(String, Vec<u8>), ApiError> {
    if job_id.trim().is_empty() {
        return Err(ApiError {
            status: StatusCode::BAD_REQUEST,
            message: "jobId is required".to_owned(),
            timings_ms: None,
        });
    }
    if pack.len() > MAX_PACK_BYTES {
        return Err(ApiError {
            status: StatusCode::PAYLOAD_TOO_LARGE,
            message: "PyAC pack exceeds the VLIW protocol's 32-bit byte-length limit".to_owned(),
            timings_ms: None,
        });
    }
    let decoded = pyac::decode_pack(&pack).map_err(|error| ApiError {
        status: StatusCode::BAD_REQUEST,
        message: format!("PyAC pack is invalid: {error}"),
        timings_ms: None,
    })?;
    let mut storage_sections = [pyac_vliw_core::StorageSectionRange::default(); 64];
    pyac_vliw_core::scan_storage_sections(
        decoded.codelets.as_flattened(),
        decoded.codelets.len(),
        &mut storage_sections,
    )
    .map_err(|error| ApiError {
        status: StatusCode::BAD_REQUEST,
        message: format!("PyAC storage section is malformed (core error {error})"),
        timings_ms: None,
    })?;
    Ok((job_id, pack))
}

/// Housekeeper still wraps raw jobs in its older PYACVLIW transport header. Keep
/// that transport concern at the HTTP boundary and pass the canonical `.pyac`
/// document unchanged to the Rust executor.
pub(super) fn validate_housekeeper_pack(
    job_id: String,
    pack: Vec<u8>,
) -> Result<(String, Vec<u8>), ApiError> {
    if pack.starts_with(HOUSEKEEPER_MAGIC) {
        let canonical_pack = unwrap_housekeeper_frame(&pack)?;
        validate_pack(job_id, canonical_pack)
    } else {
        validate_pack(job_id, pack)
    }
}

fn unwrap_housekeeper_frame(pack: &[u8]) -> Result<Vec<u8>, ApiError> {
    let bad_frame = |message: String| ApiError {
        status: StatusCode::BAD_REQUEST,
        message,
        timings_ms: None,
    };
    if pack.len() < HOUSEKEEPER_HEADER_BYTES {
        return Err(bad_frame(
            "Housekeeper PyAC frame header is truncated".to_owned(),
        ));
    }
    let version = read_u16(pack, 8);
    let word_bits = read_u16(pack, 10);
    let words_per_codelet = read_u16(pack, 12);
    let header_bytes = read_u16(pack, 14);
    let codelet_count = read_u32(pack, 16);
    let codelet_bytes = read_u32(pack, 20);
    let total_bytes = read_u32(pack, 24);
    let reserved = read_u32(pack, 28);
    if (
        version,
        word_bits,
        words_per_codelet,
        header_bytes,
        codelet_bytes,
        reserved,
    ) != (1, 16, 16, 32, 32, 0)
    {
        return Err(bad_frame(
            "Housekeeper PyAC frame declares an unsupported layout".to_owned(),
        ));
    }
    let expected_bytes = HOUSEKEEPER_HEADER_BYTES as u64 + u64::from(codelet_count) * 32;
    if codelet_count == 0
        || u64::from(total_bytes) != expected_bytes
        || expected_bytes != pack.len() as u64
    {
        return Err(bad_frame(
            "Housekeeper PyAC frame length does not match its codelet payload".to_owned(),
        ));
    }
    let canonical_pack = pack[HOUSEKEEPER_HEADER_BYTES..].to_vec();
    pyac::decode_pack(&canonical_pack).map_err(|error| {
        bad_frame(format!(
            "Housekeeper PyAC frame payload is not a canonical .pyac pack: {error}"
        ))
    })?;
    Ok(canonical_pack)
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn housekeeper_frame(payload: &[u8]) -> Vec<u8> {
        assert!(!payload.is_empty() && payload.len() % 32 == 0);
        let count = u32::try_from(payload.len() / 32).unwrap();
        let total = u32::try_from(HOUSEKEEPER_HEADER_BYTES + payload.len()).unwrap();
        let mut frame = vec![0u8; HOUSEKEEPER_HEADER_BYTES];
        frame[..8].copy_from_slice(HOUSEKEEPER_MAGIC);
        frame[8..10].copy_from_slice(&1u16.to_le_bytes());
        frame[10..12].copy_from_slice(&16u16.to_le_bytes());
        frame[12..14].copy_from_slice(&16u16.to_le_bytes());
        frame[14..16].copy_from_slice(&32u16.to_le_bytes());
        frame[16..20].copy_from_slice(&count.to_le_bytes());
        frame[20..24].copy_from_slice(&32u32.to_le_bytes());
        frame[24..28].copy_from_slice(&total.to_le_bytes());
        frame.extend_from_slice(payload);
        frame
    }

    #[test]
    fn unwraps_housekeeper_transport_to_the_canonical_pack() {
        let canonical = pyac::encode_pack(&[[0; pyac::WORDS_PER_CODELET]]).unwrap();
        let wrapped = housekeeper_frame(&canonical);
        let (job_id, actual) = validate_housekeeper_pack("projection".to_owned(), wrapped).unwrap();
        assert_eq!(job_id, "projection");
        assert_eq!(actual, canonical);
    }

    #[test]
    fn rejects_housekeeper_frames_with_inconsistent_lengths() {
        let canonical = pyac::encode_pack(&[[0; pyac::WORDS_PER_CODELET]]).unwrap();
        let mut wrapped = housekeeper_frame(&canonical);
        wrapped[24..28].copy_from_slice(&32u32.to_le_bytes());
        let error = validate_housekeeper_pack("projection".to_owned(), wrapped).unwrap_err();
        assert!(error.message.contains("length does not match"));
    }
}
