//! Named after `hpum hsek` ("visual aspect", unique translation).
//! Pyac key: `hpum hsek`. Dictionary lookup: *the visual appearance of something*.

use super::*;

#[derive(Clone, Copy, Debug)]
pub struct PyacPackView<'a> {
    version: u16,
    word_bits: u16,
    words_per_codelet: u16,
    codelet_bytes: u32,
    codelet_count: usize,
    payload: &'a [u8],
}

impl<'a> PyacPackView<'a> {
    pub fn version(&self) -> u16 {
        self.version
    }

    pub fn word_bits(&self) -> u16 {
        self.word_bits
    }

    pub fn words_per_constituentUnit(&self) -> u16 {
        self.words_per_codelet
    }

    /// **byte**, Pyac key `bret` (Open English WordNet 2025
    /// `n:13647484-n`): *"a sequence of 8 bits (enough to represent one character
    /// of alphanumeric data) processed as a single unit of information"*. The size
    /// of one constituent unit, in bytes.
    pub fn constituentUnit_byte(&self) -> u32 {
        self.codelet_bytes
    }

    pub fn constituentUnit_count(&self) -> usize {
        self.codelet_count
    }

    /// **text-body**, Pyac identifier `hwus` (Open English WordNet 2025
    /// `n:06400222-n`): *"the main body of a written work (as distinct from
    /// illustrations or footnotes etc)"*. Borrow the original little-endian
    /// codelet text-body without decoding or copying it.
    pub fn textBody_byte(&self) -> &'a [u8] {
        self.payload
    }

    pub fn constituentUnit(&self, index: usize) -> Option<[u16; WORDS_PER_CODELET]> {
        if index >= self.codelet_count {
            return None;
        }
        let start = index * CODELET_BYTES;
        Some(std::array::from_fn(|word| {
            read_u16(self.payload, start + word * 2)
        }))
    }
}

/// Validate a pack and borrow its payload.
///
/// The header is one Pyac sentence (`pack_header`), and it states the format version
/// and nothing else. Everything the old 32-byte struct declared — word layout,
/// codelet size, codelet count, total length, a reserved zero — is either a constant
/// implied by the version or arithmetic on the file length.
///
/// Because the count is arithmetic, a consistently truncated pack is **rejected**
/// here. Under the struct it was accepted: `count` and `total_bytes` could both lie
/// in the same direction and the header check passed, leaving the truncation to
/// surface later as an I/O error mid-stream.
pub fn decode_pack_view(bytes: &[u8]) -> Result<PyacPackView<'_>, PyacError> {
    let version = front_matter::validityConfirmation(bytes)?;
    if version != FORMAT_VERSION {
        return Err(PyacError::UnsupportedVersion(version));
    }

    let offset = front_matter::textBody_computerAddress();
    let payload = &bytes[offset..];
    if !payload.len().is_multiple_of(CODELET_BYTES) {
        return Err(PyacError::LengthMismatch {
            expected: offset,
            declared: payload.len() as u32,
            actual: bytes.len(),
        });
    }

    Ok(PyacPackView {
        version,
        word_bits: WORD_BITS,
        words_per_codelet: WORDS_PER_CODELET as u16,
        codelet_bytes: CODELET_BYTES as u32,
        codelet_count: payload.len() / CODELET_BYTES,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_view_exposes_original_textBody_and_decode_words() {
        let codelets = [[0x1234u16; WORDS_PER_CODELET], [0x5678; WORDS_PER_CODELET]];
        let bytes = encode_pack(&codelets).expect("pack encodes");
        let view = decode_pack_view(&bytes).expect("pack view validates");

        assert_eq!(view.constituentUnit_count(), codelets.len());
        assert_eq!(view.textBody_byte(), &bytes[HEADER_BYTES..]);
        assert_eq!(view.constituentUnit(0), Some(codelets[0]));
        assert_eq!(view.constituentUnit(1), Some(codelets[1]));
        assert_eq!(view.constituentUnit(2), None);
    }
}
