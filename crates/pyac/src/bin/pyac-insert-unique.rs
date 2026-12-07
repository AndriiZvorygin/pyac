//! Safely assign unique translations to entries that lack them.
//!
//! This tool reads the source files line by line and inserts unique translation
//! lines at the correct position without modifying any existing content.

use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Safely Assigning Unique Translations ===\n");
    
    let dictionary_dir = Path::new("dictionary");
    let mut total_inserted = 0;
    
    // Process each shard file (two-letter prefix .pya files)
    let mut shard_files: Vec<_> = fs::read_dir(&dictionary_dir)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".pya")?;
            if stem.len() == 2 && stem.bytes().all(|b| b.is_ascii_lowercase()) {
                Some(entry.path())
            } else {
                None
            }
        })
        .collect();
    shard_files.sort();
    
    for filename in &shard_files {
        
        println!("Processing {}...", filename.display());
        
        let content = fs::read_to_string(&filename)?;
        let lines: Vec<&str> = content.lines().collect();
        let mut new_lines = Vec::new();
        let mut inserted_in_file = 0;
        
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            new_lines.push(line.to_string());
            
            // Check if this is an entry declaration
            if line.contains(" na tlat kwon ksuh") {
                let entry_key = line.split_whitespace().next().unwrap_or("");
                
                // Look ahead to see if this entry has a unique translation
                let mut has_unique = false;
                let mut lexical_forms = Vec::new();
                let mut entry_end = i + 1;
                
                // Scan ahead until next entry or end of file
                while entry_end < lines.len() {
                    let next_line = lines[entry_end];
                    
                    // Stop if we hit the next entry
                    if next_line.contains(" na tlat kwon ksuh") {
                        break;
                    }
                    
                    // Check for unique translation
                    if next_line.contains("ka nwuk ryan li") {
                        has_unique = true;
                    }
                    
                    // Collect English lexical forms
                    if next_line.contains("ka ryan li") 
                        && !next_line.contains("ka nwuk ryan li")
                        && next_line.contains("zi.kyit.en.kyit.zi") 
                    {
                        // Extract the surface form
                        if let Some(start) = next_line.find("zi.kyit.en.kyit.zi swih zi.kyit.") {
                            if let Some(end) = next_line[start..].find(".kyit.zi ka ryan li") {
                                let surface = &next_line[start + 26..start + end];
                                if !surface.contains('.') && !surface.contains(' ') {
                                    lexical_forms.push(surface.to_string());
                                }
                            }
                        }
                    }
                    
                    entry_end += 1;
                }
                
                // If no unique translation and we have exactly one English form, insert it
                if !has_unique && lexical_forms.len() == 1 {
                    // Find the position to insert: after the last non-reference line
                    let mut insert_pos = i + 1;
                    
                    // Skip references and metadata
                    while insert_pos < entry_end {
                        let check_line = lines[insert_pos];
                        if check_line.contains("rwoc hl6n li") 
                            || check_line.contains("pcat nyif li")
                            || check_line.contains("ve ") 
                        {
                            insert_pos += 1;
                        } else {
                            break;
                        }
                    }
                    
                    // Insert the unique translation line
                    let unique_line = format!(
                        "zi.kyit.en.kyit.zi swih zi.kyit.{}.kyit.zi ka nwuk ryan li",
                        lexical_forms[0]
                    );
                    
                    // Insert after the current position
                    new_lines.push(unique_line);
                    inserted_in_file += 1;
                    total_inserted += 1;
                    
                    if inserted_in_file <= 3 {
                        println!("  Inserted: {} -> '{}'", entry_key, lexical_forms[0]);
                    }
                }
            }
            
            i += 1;
        }
        
        // Write back if changes were made
        if inserted_in_file > 0 {
            fs::write(&filename, new_lines.join("\n") + "\n")?;
            println!("  ✓ Inserted {} unique translations", inserted_in_file);
        }
    }
    
    println!("\n=== Summary ===");
    println!("Total unique translations inserted: {}", total_inserted);
    println!("\nNext steps:");
    println!("1. Recompile: cargo run --release --bin pyac-dictionary -- compile dictionary dictionary/reference.pyac");
    println!("2. Test: cargo test --release --test dictionary_constraints");
    
    Ok(())
}