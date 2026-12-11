//! The reachability gate: a key is findable by its own spelling.
//!
//! A Pyac key's spelling is its identity, and `pyac dict from pyac <spelling>` is how a
//! reader reaches it. Both halves have to agree, and they are separate code: the key's
//! spelling comes from the word codec, the lookup path from the index.
//!
//! They disagreed for the width words. `do` is the 16-bit number opener and `po`, `pu`
//! and `tl6h` are width words, so canonicalizing the *spelling* as a sentence read them
//! as syntax and produced the wrong text — `do` came back as the quote header word. The
//! entries existed, with glosses, and `pyac dict from pyac do` reported "no dictionary
//! entry found".
//!
//! The gate asks the reader itself, so it cannot drift from the lookup a user runs.

use super::fixtures;

/// A key's spelling, as the word codec renders it.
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

#[test]
fn a_single_atom_key_is_reachable_by_its_spelling() {
    let Some(path) = fixtures::reference_volume() else {
        return;
    };
    let Ok(mut reader) = pyac::dictionary::DictionaryFileReader::open_with_index(path) else {
        // No companion index and it could not be rebuilt: this gate needs one.
        return;
    };
    let Ok(keys) = reader.orthodoxConforming_keys() else {
        return;
    };
    assert!(
        keys.iter().filter(|key| key.len() == 1).count() > 7_000,
        "expected thousands of single-atom keys"
    );

    let mut unreachable: Vec<String> = Vec::new();
    for key in &keys {
        if key.len() != 1 {
            continue;
        }
        let surface = spell(key);
        let Ok(offsets) = reader.lookup_surface("pyac", &surface) else {
            unreachable.push(format!("{surface}: lookup failed"));
            continue;
        };
        let mut reached = false;
        for offset in &offsets {
            if let Ok(Some(found)) = reader.orthodoxConforming_key_at_computerAddress(*offset) {
                if &found == key {
                    reached = true;
                    break;
                }
            }
        }
        if !reached {
            unreachable.push(format!(
                "{surface} ({} offset(s), none of them this key)",
                offsets.len()
            ));
        }
    }

    assert!(
        unreachable.is_empty(),
        "{} single-atom key(s) cannot be found by their own spelling. A key that is also \
         grammar at a sentence head canonicalizes to the wrong text, so the entry exists \
         but no lookup reaches it:\n  {}",
        unreachable.len(),
        unreachable.join("\n  ")
    );
}
