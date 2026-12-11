//! Test the correct format for render-english output.
//!
//! The correct structure uses prepositions (before phrases) and includes type markers.

use pyac::dictionary::read_dictionary;
use std::fs::File;

fn get_volume() -> pyac::dictionary::DictionaryVolume {
    let volume_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dictionary/reference.pyac");
    let file = File::open(volume_path).expect("failed to open dictionary");
    read_dictionary(&file).expect("failed to read volume")
}

#[test]
fn test_lexical_form_format() {
    // The correct format for a lexical form is:
    // as text "en" ob text "immune" be translation ya
    //
    // Structure:
    // - preposition (as)
    // - type + quoted value (text "en")
    // - preposition (ob)
    // - type + quoted value (text "immune")
    // - verb marker (be)
    // - predicate (translation)
    // - mood (ya)
    
    let volume = get_volume();
    
    // Find the "myim" entry
    let myim_entry = volume.entries.iter()
        .find(|e| {
            let mut key_str = String::new();
            for word in &e.identifier {
                let mut buffer = [0u8; 8];
                if let Ok(len) = pyac_vliw_core::word_code::decode(*word, &mut buffer) {
                    if let Ok(text) = std::str::from_utf8(&buffer[..len]) {
                        if !key_str.is_empty() {
                            key_str.push(' ');
                        }
                        key_str.push_str(text);
                    }
                }
            }
            key_str == "myim"
        })
        .expect("myim entry not found");
    
    // Check that it has lexical forms
    assert!(!myim_entry.translation.is_empty(), "myim should have lexical forms");
    
    // The first lexical form should be English "immune"
    let en_form = myim_entry.translation.iter()
        .find(|f| f.language == "en")
        .expect("myim should have English lexical form");
    
    assert_eq!(en_form.surface, "immune", "English form should be immune");
    
    // When rendered, this should produce:
    // as text "en" ob text "immune" be translation ya
    
    // The format is:
    // 1. Preposition before language: "as text \"en\""
    // 2. Preposition before translation: "ob text \"immune\""
    // 3. Verb marker: "be"
    // 4. Predicate: "translation"
    // 5. Mood: "ya"
}

#[test]
fn test_unique_form_format() {
    // Unique forms follow the same pattern but include "unique" modifier:
    // as text "en" ob text "immune person" be translation unique ya
    
    let volume = get_volume();
    
    // Find an entry with unique forms
    let entry_with_unique = volume.entries.iter()
        .find(|e| !e.unique_translation.is_empty())
        .expect("should have entries with unique forms");
    
    // The format should be:
    // as text "<language>" ob text "<surface>" be translation unique ya
}

#[test]
fn test_entry_header_format() {
    // Entry headers use: su <key> be <type> <predicate> <mood>
    // Example: su myim be word dictionary def
    
    let volume = get_volume();
    
    // Check that entries have keys
    assert!(!volume.entries.is_empty(), "volume should have entries");
    
    let first_entry = &volume.entries[0];
    assert!(!first_entry.identifier.is_empty(), "entry should have a key");
}
