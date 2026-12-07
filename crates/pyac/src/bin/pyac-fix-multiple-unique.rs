//! Fix entries with multiple unique translations and investigate reporting bug.
//!
//! This tool:
//! 1. Finds all entries with more than one unique translation in source files
//! 2. Fixes them by keeping only the first unique translation
//! 3. Investigates why the violations report shows incorrect keys

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Fixing Entries with Multiple Unique Translations ===\n");
    
    // Step 1: Get the violations report
    let output = Command::new("./target/release/pyac-dictionary")
        .args(&["fix-unique-violations", "dictionary/"])
        .output()?;
    
    if !output.status.success() {
        eprintln!("Failed to run fix-unique-violations");
        return Err("violations report failed".into());
    }
    
    let stdout = String::from_utf8(output.stdout)?;
    let report: serde_json::Value = serde_json::from_str(&stdout)?;
    
    let entries_with_multiple = report["report"]["entriesWithMultipleUnique"]
        .as_array()
        .ok_or("No entries with multiple unique translations found")?;
    
    println!("Found {} entries with multiple unique translations", entries_with_multiple.len());
    println!("\nNote: The violations report may show incorrect keys. We'll search by unique translation content.\n");
    
    // Step 2: Search source files for entries with multiple unique translations
    let dictionary_dir = Path::new("dictionary");
    let mut fixed_count = 0;
    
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
        let mut i = 0;
        let mut entry_fixed = false;
        
        while i < lines.len() {
            let line = lines[i];
            
            // Check if this is an entry declaration
            if line.contains(" na tlat kwon ksuh") {
                // Collect all lines for this entry
                i += 1;
                let mut entry_lines = vec![line];
                
                while i < lines.len() && !lines[i].contains(" na tlat kwon ksuh") {
                    entry_lines.push(lines[i]);
                    i += 1;
                }
                
                // Count unique translations (nwuk ryan) lines
                let unique_count = entry_lines.iter()
                    .filter(|l| l.contains("ka nwuk ryan li"))
                    .count();
                
                if unique_count > 1 {
                    // This entry has multiple unique translations
                    entry_fixed = true;
                    fixed_count += 1;
                    
                    // Extract the entry key
                    let key = entry_lines[0]
                        .split_whitespace()
                        .next()
                        .unwrap_or("?");
                    
                    println!("  Found entry '{}' with {} unique translations:", key, unique_count);
                    for (idx, line) in entry_lines.iter().enumerate() {
                        if line.contains("ka nwuk ryan li") {
                            println!("    {}. {}", idx + 1, line.trim());
                        }
                    }
                    
                    // Keep only the first unique translation
                    let mut kept_first = false;
                    
                    for entry_line in &entry_lines {
                        if entry_line.contains("ka nwuk ryan li") {
                            if !kept_first {
                                new_lines.push(*entry_line);
                                kept_first = true;
                            }
                            // Skip additional unique translations
                        } else {
                            new_lines.push(*entry_line);
                        }
                    }
                    
                    println!("  → Kept first unique translation, removed {}\n", unique_count - 1);
                } else {
                    // Only one or zero unique translations, keep as is
                    for line in &entry_lines {
                        new_lines.push(*line);
                    }
                }
            } else {
                new_lines.push(line);
                i += 1;
            }
        }
        
        // Write back if changes were made
        if entry_fixed {
            let content = new_lines.join("\n") + "\n";
            fs::write(&filename, content)?;
            println!("  ✓ Fixed {}\n", filename.display());
        }
    }
    
    println!("\n=== Summary ===");
    println!("Fixed {} entries with multiple unique translations", fixed_count);
    
    if fixed_count > 0 {
        println!("\nNext steps:");
        println!("1. Recompile the volume: cargo run --release --bin pyac-dictionary -- compile dictionary dictionary/reference.pyac");
        println!("2. Run tests: cargo test --release --test dictionary_constraints");
    }
    
    Ok(())
}