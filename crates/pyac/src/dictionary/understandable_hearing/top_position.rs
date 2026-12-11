//! The container header and the codelet reader.

//! Named after `hsem pfun` ("top position", unique translation).
//! Pyac key: `hsem pfun`. Dictionary lookup: *the highest or leading position*.

use super::super::lector::DictionaryReadError;
use crate::{CODELET_BYTES, FORMAT_VERSION, HEADER_BYTES, PyacError, WORDS_PER_CODELET};
use std::io::{Read, Seek, SeekFrom};

/// Validate the one-codelet Pyac header and return the codelet count.
///
/// The header states the format version and nothing else. The count is arithmetic on
/// the file length, which is what makes a truncated pack detectable: under the old
/// struct, `count` and `total_bytes` could both lie in the same direction and the
/// header check passed.
pub(crate) fn validityConfirmation_frontMatter(
    header: &[u8; HEADER_BYTES],
    file_bytes: u64,
) -> Result<u32, DictionaryReadError> {
    let version = crate::front_matter::validityConfirmation(header)?;
    if version != FORMAT_VERSION {
        return Err(PyacError::UnsupportedVersion(version).into());
    }
    let payload_bytes = file_bytes
        .checked_sub(HEADER_BYTES as u64)
        .ok_or(PyacError::TruncatedPack)?;
    if !payload_bytes.is_multiple_of(CODELET_BYTES as u64) {
        return Err(PyacError::LengthMismatch {
            expected: HEADER_BYTES,
            declared: payload_bytes as u32,
            actual: file_bytes as usize,
        }
        .into());
    }
    u32::try_from(payload_bytes / CODELET_BYTES as u64)
        .map_err(|_| PyacError::TooManyCodelets.into())
}
pub(crate) fn read_constituentUnit<R: Read + Seek>(
    source: &mut R,
    ordinal: u32,
) -> Result<[u16; WORDS_PER_CODELET], DictionaryReadError> {
    let offset = HEADER_BYTES as u64 + ordinal as u64 * CODELET_BYTES as u64;
    source.seek(SeekFrom::Start(offset))?;
    let mut bytes = [0; CODELET_BYTES];
    source.read_exact(&mut bytes)?;
    let mut words = [0; WORDS_PER_CODELET];
    for (index, word) in words.iter_mut().enumerate() {
        *word = u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
    }
    Ok(words)
}
