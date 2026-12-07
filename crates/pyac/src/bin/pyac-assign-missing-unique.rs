//! Assign unique translations to dictionary entries that lack them.
//!
//! This tool modifies dictionary source files to add unique translations
//! for entries that don't have them yet.

use std::fs;
use std::path::Path;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Assigning Unique Translations to Dictionary Entries ===\n");
    
    let dictionary_dir = Path::new("dictionary");
    let mut total_assigned = 0;
    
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
        let mut new_content = String::new();
        let mut assigned_in_file = 0;
        
        let mut line_idx = 0;
        while line_idx < lines.len() {
            let line = lines[line_idx];
            new_content.push_str(line);
            new_content.push('\n');
            
            // Check if this is an entry declaration
            if line.contains(" na tlat kwon ksuh") {
                let entry_key = line.split_whitespace().next().unwrap_or("");
                
                // Collect all lines for this entry
                let mut entry_lines = vec![line.to_string()];
                let mut has_unique = false;
                let mut lexical_forms = Vec::new();
                let mut definition = None;
                
                line_idx += 1;
                while line_idx < lines.len() && !lines[line_idx].contains(" na tlat kwon ksuh") {
                    let entry_line = lines[line_idx];
                    entry_lines.push(entry_line.to_string());
                    
                    // Check for unique translation
                    if entry_line.contains("ka nwuk ryan li") {
                        has_unique = true;
                    }
                    
                    // Collect English lexical forms (not Chinese, not pinyin)
                    if entry_line.contains("ka ryan li") 
                        && !entry_line.contains("ka nwuk ryan li")
                        && entry_line.contains("zi.kyit.en.kyit.zi") {
                        if let Some(start) = entry_line.find("zi.kyit.en.kyit.zi swih zi.kyit.") {
                            if let Some(end) = entry_line[start..].find(".kyit.zi ka ryan li") {
                                let surface = &entry_line[start + 26..start + end];
                                if !surface.contains('.') && !surface.contains(' ') {
                                    lexical_forms.push(surface.to_string());
                                }
                            }
                        }
                    }
                    
                    // Extract definition
                    if entry_line.contains("pcat nyif li") && entry_line.contains("zi.kyit.en.kyit.zi") {
                        if let Some(start) = entry_line.find("zi.kyit.en.kyit.zi swih zi.kyit.") {
                            if let Some(end) = entry_line[start..].find(".kyit.zi ka do") {
                                let def = &entry_line[start + 26..start + end];
                                definition = Some(def.to_string());
                            }
                        }
                    }
                    
                    line_idx += 1;
                }
                
                // If no unique translation, assign one
                if !has_unique && !entry_lines.is_empty() {
                    let unique_translation = determine_unique_translation(
                        entry_key,
                        &lexical_forms,
                        definition.as_deref()
                    );
                    
                    if let Some(unique) = unique_translation {
                        // Add the unique translation line before the next entry
                        let unique_line = format!(
                            "zi.kyit.en.kyit.zi swih zi.kyit.{}.kyit.zi ka nwuk ryan li",
                            unique
                        );
                        new_content.push_str(&unique_line);
                        new_content.push('\n');
                        
                        assigned_in_file += 1;
                        total_assigned += 1;
                        
                        if assigned_in_file <= 5 {
                            println!("  Assigned: {} -> '{}'", entry_key, unique);
                        }
                    }
                }
            } else {
                line_idx += 1;
            }
        }
        
        // Write back if changes were made
        if assigned_in_file > 0 {
            fs::write(&filename, new_content)?;
            println!("  ✓ Assigned {} unique translations in this file", assigned_in_file);
        }
    }
    
    println!("\n=== Summary ===");
    println!("Total unique translations assigned: {}", total_assigned);
    println!("\nNext steps:");
    println!("1. Recompile the volume: cargo run --release --bin pyac-dictionary -- compile dictionary dictionary/reference.pyac");
    println!("2. Run tests to verify: cargo test --release --test dictionary_constraints");
    
    Ok(())
}

fn determine_unique_translation(
    key: &str,
    lexical_forms: &[String],
    definition: Option<&str>,
) -> Option<String> {
    // Case 1: Single English lexical form - use it directly
    if lexical_forms.len() == 1 {
        return Some(lexical_forms[0].clone());
    }
    
    // Case 2: Multiple English lexical forms - try to select best match from definition
    if lexical_forms.len() > 1 {
        if let Some(def) = definition {
            let def_lower = def.to_lowercase();
            
            // Find the lexical form that appears in the definition
            for form in lexical_forms {
                if def_lower.contains(&form.to_lowercase()) {
                    return Some(form.clone());
                }
            }
            
            // If no exact match, try partial match (first few characters)
            for form in lexical_forms {
                let form_prefix = form.chars().take(5).collect::<String>().to_lowercase();
                if def_lower.contains(&form_prefix) {
                    return Some(form.clone());
                }
            }
            
            // Fallback: use the first form
            return Some(lexical_forms[0].clone());
        }
    }
    
    // Case 3: No lexical forms - generate from definition
    if let Some(def) = definition {
        // Use the definition as the unique translation (simplified)
        // In practice, we might want to be more sophisticated
        return Some(def.to_string());
    }
    
    // Fallback: use the key itself (not ideal, but better than nothing)
    Some(key.to_string())
}