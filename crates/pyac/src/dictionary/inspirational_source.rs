//! Parse English-form dictionary records into a build request.
//!
//! The checked-in dictionary uses glyph `.pya` source, parsed by `glyph.rs`.
//! This parser remains available for English-form inputs and focused record tests.
//!
//! # The source is records, not programs
//!
//! A line in this source form is one of:
//!
//! ```text
//! su name lyin kwon ob text "…" be text ya                       profile marker
//! su name lyin kwon ob text "…" as num 1 from text "…" …         profile metadata
//! su name tlat kwon ob text "<key>" at text "entry" be text ya   entry block
//! su name tlat kwon ob text "<key>" as text "en" from … at text "lexical-form" be text ya
//! ```
//!
//! Definition sentences are not part of this source form. The accepted records
//! are metadata, entry declarations, and the explicit record kinds shown below.
//!
//! A sentence without an `at` clause is rejected rather than dropped, so the day
//! a definition sentence appears the build says so instead of quietly producing a
//! thinner volume.
//!
//! # Clause order
//!
//! The source writes **case then value**: `ob text "b6" at text "entry"`. This is
//! the opposite of the encoded volume, which writes value then case word. Reading
//! the source as if it were the volume silently parses nothing.
//!
//! # Records are positional within an entry block
//!
//! `at text "entry"` opens an entry; every later record attaches to the most
//! recently opened one, until the next `entry`. A record before any entry block
//! is an error, not a defaulted empty entry.

//! Named after `srik nren` ("inspirational source", unique translation).
//! Pyac key: `srik nren`. Dictionary lookup: *the origin of inspiration*.

mod document;
mod errors;
mod glyph;
mod keys;
mod lexing;
mod records;
mod signatures;
mod values;

pub use document::parse_source;
pub use errors::SourceError;
pub(crate) use glyph::encode_line;
pub use glyph::{GlyphError, is_glyph_source, parse_glyph_source};
pub use records::{
    ArgumentRecord, DictionarySource, EntryRecord, LexicalFormRecord, ResultRecord,
    SignatureRecord, SourceGlossRecord, SourceLinkRecord, VolumeMetadataRecord,
};
