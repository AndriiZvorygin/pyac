//! Sequential data structure: a named ordered collection of elements.
//!
//! Maps to `rwoc rwuc` ("logical sequence", SUMO: List) in the dictionary.
//! The base identifier is `rwoc` (sequential-order). Each element carries an
//! ordinal index (`kfuh`, sequence-context) and a typed payload.

mod computer_memory;
#[cfg(test)]
mod quiz;
mod serialise;

pub use serialise::{SequentialParseError, sequential_parser, render_sequential};
pub use computer_memory::Sequential;

/// One entry in a sequential collection.
#[derive(Debug, Clone, PartialEq)]
pub struct SequentialElement {
    /// Ordinal position within the sequential (`rwuc` / ordinal).
    pub ordinal: u32,
    /// Typed payload value.
    pub payload: SequentialPayload,
}

/// Typed payloads for sequential elements.
/// Mirrors `VectorElements` variants plus text/name/filename/map extensions
/// used by pyash series entries.
#[derive(Debug, Clone, PartialEq)]
pub enum SequentialPayload {
    /// Text content (`ob text "..."`).
    Text(String),
    /// Unsigned 16-bit integer (`ob number N`).
    Number(u16),
    /// Unsigned 32-bit integer.
    Number32(u32),
    /// Boolean flag.
    Boolean(bool),
    /// Filename reference.
    Filename(String),
    /// Named reference.
    Name(String),
    /// Ordered map of string keys to payloads.
    Map(Vec<(String, SequentialPayload)>),
}

impl SequentialPayload {
    /// Return the glyph source type tag for this payload variant.
    pub fn type_tag(&self) -> &'static str {
        match self {
            Self::Text(_) => "text",
            Self::Number(_) => "number",
            Self::Number32(_) => "number32",
            Self::Boolean(_) => "boolean",
            Self::Filename(_) => "filename",
            Self::Name(_) => "name",
            Self::Map(_) => "map",
        }
    }

    /// **linear-sequence**, Pyac key `hkom jrac` (Open English WordNet 2025
    /// `n:07026665-n`): *"a linear sequence (as of characters, words, proteins,
    /// etc.)"*. Returns the payload value as its string representation.
    pub fn value_linearSequence(&self) -> String {
        match self {
            Self::Text(s) | Self::Filename(s) | Self::Name(s) => s.clone(),
            Self::Number(n) => n.to_string(),
            Self::Number32(n) => n.to_string(),
            Self::Boolean(b) => b.to_string(),
            Self::Map(_) => "{...}".to_string(),
        }
    }
}