//! List entries that are missing definitions, grouped by atoms and compounds.

use pyac::dictionary::read_dictionary;
use std::fs;

fn key_spelling(key: &[u16]) -> String {
    let mut result = String::new();
    for (i, &word) in key.iter().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        let mut buffer = [0u8; 8];
        match pyac_vliw_core::word_code::decode(word, &mut buffer) {
            Ok(len) => {
                if let Ok(text) = std::str::from_utf8(&buffer[..len]) {
                    result.push_str(text);
                } else {
                    result.push_str(&format!("<{}>", word));
                }
            }
            Err(_) => {
                result.push_str(&format!("<{}>", word));
            }
        }
    }
    result
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: list-missing-definitions <volume.pyac>");
        std::process::exit(1);
    }
    
    let file = fs::File::open(&args[1])?;
    let volume = read_dictionary(&file)?;
    
    let mut atoms_without_definitions = Vec::new();
    let mut compounds_without_definitions = Vec::new();
    
    for entry in &volume.entries {
        let word_count = entry.identifier.len();
        
        // Check if entry has a definition
        let has_definition = entry.source_glosses.iter().any(|gloss| {
            gloss.language == "en" && !gloss.text.is_empty()
        });
        
        if !has_definition {
            if word_count == 1 {
                atoms_without_definitions.push(entry.identifier.clone());
            } else {
                compounds_without_definitions.push(entry.identifier.clone());
            }
        }
    }
    
    println!("=== ATOMS WITHOUT DEFINITIONS ({}) ===", atoms_without_definitions.len());
    for (i, key) in atoms_without_definitions.iter().enumerate().take(100) {
        println!("{}. {}", i + 1, key_spelling(key));
    }
    if atoms_without_definitions.len() > 100 {
        println!("... and {} more atoms", atoms_without_definitions.len() - 100);
    }
    
    println!("\n=== COMPOUNDS WITHOUT DEFINITIONS ({}) ===", compounds_without_definitions.len());
    for (i, key) in compounds_without_definitions.iter().enumerate().take(50) {
        println!("{}. {}", i + 1, key_spelling(key));
    }
    if compounds_without_definitions.len() > 50 {
        println!("... and {} more compounds", compounds_without_definitions.len() - 50);
    }
    
    Ok(())
}