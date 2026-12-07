//! Legacy lookup paths: v4's in-band indexes and v2/v3 compatibility scans.
//!
//! V5 lookup rows live in a digest-bound companion and are handled by the reader.

//! Named after `htef nyein` ("index adjustment", unique translation).
//! Pyac key: `htef nyein`. Dictionary lookup: *the act of adjusting an index*.

mod legacy;
mod types;
mod v4;

pub(super) use legacy::{lookup_legacy_operation, lookup_legacy_source, lookup_legacy_surface};
pub(super) use types::DirectIndexLookup;
pub(super) use v4::{canonical_row, lookup_v4, next_canonical_offset_after};
