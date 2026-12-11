//! Assign unique translations to dictionary entries that lack them.
//!
//! This tool analyzes entries without unique translations and proposes
//! appropriate unique translations based on:
//! 1. Single lexical forms (use directly)
//! 2. Multiple lexical forms (select best match from definition)
//! 3. No lexical forms (generate from definition and compound structure)

use pyac::dictionary::read_dictionary;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Analyzing Entries Without Unique Translations ===\n");
    
    let dictionary_path = Path::new("dictionary/reference.pyac");
    let file = fs::File::open(dictionary_path)?;
    let volume = read_dictionary(file)?;
    
    println!("Total entries: {}", volume.entries.len());
    
    // Find entries without unique translations
    let entries_without_unique: Vec<_> = volume.entries
        .iter()
        .filter(|entry| entry.unique_translation.is_empty())
        .collect();
    
    println!("Entries without unique translations: {}", entries_without_unique.len());
    
    // Categorize them
    let mut single_lexical = Vec::new();
    let mut multiple_lexical = Vec::new();
    let mut no_lexical = Vec::new();
    
    for entry in &entries_without_unique {
        let lexical_count = entry.translation.len();
        if lexical_count == 0 {
            no_lexical.push(*entry);
        } else if lexical_count == 1 {
            single_lexical.push(*entry);
        } else {
            multiple_lexical.push(*entry);
        }
    }
    
    println!("\nBreakdown:");
    println!("  Single lexical form: {}", single_lexical.len());
    println!("  Multiple lexical forms: {}", multiple_lexical.len());
    println!("  No lexical forms: {}", no_lexical.len());
    
    // Analyze patterns
    println!("\n=== Analysis ===\n");
    
    // Check compound patterns in single lexical entries
    println!("Compound patterns in single lexical entries:");
    let mut compound_patterns = std::collections::HashMap::new();
    for entry in &single_lexical {
        let key_str = entry.identifier.iter()
            .map(|&w| format!("{:04x}", w))
            .collect::<Vec<_>>()
            .join("-");
        let atom_count = key_str.split('-').count();
        *compound_patterns.entry(atom_count).or_insert(0) += 1;
    }
    for (atoms, count) in compound_patterns {
        println!("  {} atom(s): {} entries", atoms, count);
    }
    
    // Show sample proposals
    println!("\n=== Sample Proposals ===\n");
    
    println!("Single lexical form (use directly):");
    for entry in single_lexical.iter().take(5) {
        let key_str = entry.identifier.iter()
            .map(|&w| format!("{:04x}", w))
            .collect::<Vec<_>>()
            .join("-");
        println!("  {}: '{}'", key_str, entry.translation[0].surface);
    }
    
    println!("\nMultiple lexical forms (need selection):");
    for entry in multiple_lexical.iter().take(5) {
        let key_str = entry.identifier.iter()
            .map(|&w| format!("{:04x}", w))
            .collect::<Vec<_>>()
            .join("-");
        let forms: Vec<String> = entry.translation.iter()
            .map(|f| f.surface.clone())
            .collect();
        println!("  {}: {}", key_str, forms.join(", "));
    }
    
    println!("\nNo lexical forms (need generation):");
    for entry in no_lexical.iter().take(5) {
        let key_str = entry.identifier.iter()
            .map(|&w| format!("{:04x}", w))
            .collect::<Vec<_>>()
            .join("-");
        println!("  {}: (no lexical forms)", key_str);
    }
    
    println!("\n=== Next Steps ===");
    println!("To assign unique translations, we need to:");
    println!("1. Modify dictionary source files to add 'ka nwuk ryan li' lines");
    println!("2. For single lexical: use the lexical form directly");
    println!("3. For multiple lexical: analyze definition and select best match");
    println!("4. For no lexical: generate from definition and compound atoms");
    
    Ok(())
}