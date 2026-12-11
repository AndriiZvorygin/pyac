//! Assign unique translations to dictionary entries that lack them.
//!
//! This tool uses a safe approach: it reads the dictionary volume to identify
//! entries without unique translations, then carefully adds only the unique
//! translation lines to the source files without modifying existing content.

use std::fs;
use std::path::Path;
use pyac::dictionary::read_dictionary;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Assigning Unique Translations (Safe Mode) ===\n");
    
    // First, read the volume to get accurate entry data
    let volume_path = Path::new("dictionary/reference.pyac");
    let volume_file = fs::File::open(volume_path)?;
    let volume = read_dictionary(volume_file)?;
    
    println!("Total entries in volume: {}", volume.entries.len());
    
    // Find entries without unique translations
    let entries_without_unique: Vec<_> = volume.entries
        .iter()
        .filter(|entry| entry.unique_translation.is_empty())
        .collect();
    
    println!("Entries without unique translations: {}", entries_without_unique.len());
    
    // Categorize them
    let mut proposals = Vec::new();
    
    for entry in &entries_without_unique {
        let key_str = entry.identifier.iter()
            .map(|&w| format!("{:04x}", w))
            .collect::<Vec<_>>()
            .join("-");
        
        // Get English lexical forms
        let english_forms: Vec<String> = entry.translation
            .iter()
            .filter(|f| f.language == "en")
            .map(|f| f.surface.clone())
            .collect();
        
        // Get definition (it's stored as word codes, not text)
        let has_definition = entry.definition.is_some();
        
        let proposal = if english_forms.len() == 1 {
            // Single English form - use it directly
            format!("{}: '{}'", key_str, english_forms[0])
        } else if english_forms.len() > 1 {
            // Multiple English forms - need to select
            format!("{}: [{} forms - need selection]", key_str, english_forms.len())
        } else if has_definition {
            // No lexical forms but has definition
            format!("{}: [has definition - needs decoding]", key_str)
        } else {
            // No lexical forms and no definition - problematic
            format!("{}: [NO SOURCE - needs manual review]", key_str)
        };
        
        proposals.push(proposal);
    }
    
    println!("\n=== Proposals (first 20) ===\n");
    for proposal in proposals.iter().take(20) {
        println!("{}", proposal);
    }
    
    println!("\n... and {} more proposals", proposals.len().saturating_sub(20));
    
    println!("\n=== Analysis ===");
    let single_form_count = proposals.iter()
        .filter(|p| p.contains("': '") && !p.contains("forms - need selection") && !p.contains("use definition"))
        .count();
    let multiple_form_count = proposals.iter()
        .filter(|p| p.contains("forms - need selection"))
        .count();
    let definition_only_count = proposals.iter()
        .filter(|p| p.contains("use definition"))
        .count();
    let no_source_count = proposals.iter()
        .filter(|p| p.contains("NO SOURCE"))
        .count();
    
    println!("Single English form (ready to assign): {}", single_form_count);
    println!("Multiple English forms (need selection): {}", multiple_form_count);
    println!("Definition only (need extraction): {}", definition_only_count);
    println!("No source (need manual review): {}", no_source_count);
    
    println!("\n=== Next Steps ===");
    println!("This tool is in analysis mode. It has NOT modified any files.");
    println!("To proceed with assignment, we need a more robust approach that:");
    println!("1. Uses the dictionary API to read entries correctly");
    println!("2. Only ADDS unique translation lines (never removes existing content)");
    println!("3. Validates that assignments are correct before writing");
    
    Ok(())
}