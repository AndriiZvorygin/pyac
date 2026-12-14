//! Legacy lookup paths: v4's in-band indexes and v2/v3 compatibility scans.
//!
//! V5 lookup rows live in a digest-bound companion and are handled by the reader.

//! Named after `htef nyein` ("index adjustment", unique translation).
//! Pyac key: `htef nyein`. Dictionary lookup: *the act of adjusting an index*.

mod hereditary_succession;
mod type_classification;
mod fourth_musical_interval;

pub(super) use hereditary_succession::{lookup_bequest_ruleSpecifiedDataProcessing, lookup_bequest_informationSource, lookup_bequest_surface};
pub(super) use type_classification::DirectIndexLookup;
pub(super) use fourth_musical_interval::{
    orthodoxConforming_horizontalStrip, lookup_v4, next_orthodoxConforming_computerAddress_after,
};
