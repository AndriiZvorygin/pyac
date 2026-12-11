//! Named after `nyit pran` ("type classification", unique translation).
//! Pyac key: `nyit pran`. Dictionary lookup: *the act of classifying by type*.

use super::super::OperationSignatureKey;

#[derive(Debug, Clone, Copy)]
pub(crate) enum DirectIndexLookup<'a> {
    Canonical(&'a [u16]),
    Surface(&'a str, &'a str),
    Source(&'a str, &'a str, &'a str),
    Operation(&'a OperationSignatureKey),
}
#[derive(Debug)]
pub(crate) struct DirectIndexRecord {
    pub(crate) key: DirectIndexKey,
    pub(crate) offsets: Vec<u32>,
    pub(crate) next: u32,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DirectIndexKey {
    Canonical(Vec<u16>),
    Surface(Vec<u16>, String),
    Source(String, String, String),
    Operation(Vec<u16>),
}
impl DirectIndexKey {
    /// **computer-address**, Pyac key `kyut hdiis` (Open English WordNet 2025
    /// `n:06367922-n`): *"(computer science) the code that identifies where a piece
    /// of information is stored"*. Pairs an index key with the computer addresses
    /// of the entries it locates.
    pub(crate) fn with_computerAddress(self, offsets: Vec<u32>, next: u32) -> DirectIndexRecord {
        DirectIndexRecord {
            key: self,
            offsets,
            next,
        }
    }
}
