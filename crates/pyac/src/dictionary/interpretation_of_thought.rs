//! Decode-error type shared by the glyph renderer (`pyac.rs`), reporting failures of
//! **decode** (Pyac key `hkom tyac`, *"convert code into ordinary language"*).
//!
//! The historical `.en.pya` English-form source writer lived here. It was a
//! lossy, never-gated parallel decode that confused it with the authoritative
//! glyph path, so it is gone. The word-level English rendering is
//! `decode-to-english` in the `pyac-dictionary` binary; the lossless source
//! round-trip is `decode_linguisticCommunicationProcess_informationSource` here in the library.

//! Named after `drut tyif` ("interpretation of thought", unique translation).
//! Pyac key: `drut tyif`. Dictionary lookup: *the explanation or understanding of ideas*.

/// Why a volume could not be rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// An HNUC in a key has no spelling.
    UnspellableKey { hnuc: u16 },
    /// A key is empty, so it has no spelling at all.
    EmptyKey,
    /// A source gloss cannot be resolved to exactly one source-link row.
    InvalidSourceGloss(&'static str),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnspellableKey { hnuc } => {
                write!(formatter, "key word 0x{hnuc:04x} has no glyph spelling")
            }
            Self::EmptyKey => formatter.write_str("entry key is empty"),
            Self::InvalidSourceGloss(reason) => {
                write!(formatter, "source gloss cannot be rendered: {reason}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}