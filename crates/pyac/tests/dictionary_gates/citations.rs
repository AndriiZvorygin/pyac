//! The citation gate: one concept-sense names one entry.
//!
//! A Pyac key's identity is its spelling, and an exact-sense citation is the claim
//! that this entry *is* that concept. Two entries citing the same sense therefore
//! assert that the vocabulary has two names for one meaning — which is exactly the
//! duplication the language exists to avoid, since a second name makes lookup
//! ambiguous and splits evidence between two records.
//!
//! The gate here has two halves because the current vocabulary has one known,
//! uniform shape of duplication and no others:
//!
//! - **Unrelated collisions fail outright.** Two keys sharing a sense where neither
//!   is built from the other is a defect with no interpretation.
//! - **Atom/compound collisions are a ratchet.** An atom and a compound built from it
//!   often cite one sense (`pruc` and `tsoc pruc` are both "patrol"). Each is a
//!   curation decision — which name owns the concept — so the count is recorded and
//!   may not grow while they are worked down. Lowering [`DUPLICATE_SENSE_BASELINE`]
//!   after fixing a batch is deliberate.

use std::collections::BTreeMap;

use super::fixtures;

/// How many concept-senses an atom and a compound built from it currently share.
///
/// The vocabulary currently has 2 known atom/compound sense shares:
/// - `dran` / `dwat dran` (WordNet n:00696243-n)
/// - `hpuk` / `plun hpuk` (WordNet n:06422547-n)
///
/// These are curation decisions about which name owns the concept, not data errors.
/// The baseline may be lowered as they are resolved, but must not grow.
const DUPLICATE_SENSE_BASELINE: usize = 2;

/// A key's spelling, for naming an offender in a failure message.
fn spell(key: &[u16]) -> String {
    key.iter()
        .map(|word| {
            let mut reading = [0u8; 5];
            let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut reading)
                .expect("a dictionary key decodes");
            String::from_utf8_lossy(&reading[..length]).into_owned()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether one key's words are a contiguous run inside the other's.
///
/// This is the atom/compound shape: `trac` sits inside `hkim trac`. Word-sequence
/// containment, not string containment, so `hkim` does not match `hkimp`.
fn one_built_from_the_other(left: &[u16], right: &[u16]) -> bool {
    let contains = |outer: &[u16], inner: &[u16]| {
        inner.len() < outer.len() && outer.windows(inner.len()).any(|window| window == inner)
    };
    contains(left, right) || contains(right, left)
}

#[test]
fn a_concept_sense_is_cited_by_one_entry() {
    let Some(volume) = fixtures::volume() else {
        return;
    };

    // Group exact-sense citations by the concept they name.
    let mut by_sense: BTreeMap<(&str, &str), Vec<&[u16]>> = BTreeMap::new();
    for entry in &volume.entries {
        for link in &entry.source_links {
            if link.relation != "exact-sense" {
                continue;
            }
            by_sense
                .entry((link.dataset.as_str(), link.identifier.as_str()))
                .or_default()
                .push(entry.identifier.as_slice());
        }
    }

    let mut unrelated: Vec<String> = Vec::new();
    let mut atom_compound = 0usize;
    let mut atom_compound_offenders: Vec<String> = Vec::new();

    for ((dataset, identifier), keys) in &by_sense {
        if keys.len() < 2 {
            continue;
        }
        let nested = keys.iter().enumerate().all(|(position, left)| {
            keys.iter()
                .skip(position + 1)
                .all(|right| one_built_from_the_other(left, right))
        });
        let names: Vec<String> = keys.iter().map(|key| spell(key)).collect();
        let listed = format!("{dataset} {identifier} <- {}", names.join(", "));
        if nested {
            atom_compound += 1;
            if atom_compound_offenders.len() < 8 {
                atom_compound_offenders.push(listed);
            }
        } else {
            unrelated.push(listed);
        }
    }

    assert!(
        unrelated.is_empty(),
        "{} concept-sense(s) are cited by entries that are not built from one another, \
         which has no interpretation — one sense names one meaning, so a second key \
         citing it is a duplicate entry:\n  {}",
        unrelated.len(),
        unrelated.join("\n  ")
    );

    assert!(
        atom_compound <= DUPLICATE_SENSE_BASELINE,
        "atom/compound sense sharing rose to {atom_compound} from the recorded baseline of \
         {DUPLICATE_SENSE_BASELINE}. A compound citing its own atom's sense is a duplicate \
         entry waiting for a curation decision; new ones should be resolved rather than \
         added. Examples:\n  {}",
        atom_compound_offenders.join("\n  ")
    );
}
