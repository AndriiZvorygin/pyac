//! Identify grammar markers among entries without definitions.

use pyac::dictionary::read_dictionary;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: identify-grammar-markers <volume.pyac>");
        std::process::exit(1);
    }
    
    let file = fs::File::open(&args[1])?;
    let volume = read_dictionary(&file)?;
    
    let mut grammar_markers = Vec::new();
    let mut lexical_entries = Vec::new();
    
    for entry in &volume.entries {
        // Check if entry has no definition
        let has_definition = entry.source_glosses.iter().any(|g| 
            g.language == "en" && !g.text.is_empty()
        );
        
        if has_definition {
            continue;
        }
        
        // Check if entry has lexical forms
        if entry.translation.is_empty() {
            continue;
        }
        
        // Look for grammar-related patterns in lexical forms
        let mut is_grammar = false;
        for form in &entry.translation {
            if form.language == "en" {
                let surface = &form.surface;
                // Check for grammar-related keywords
                if surface.contains("mood") || 
                   surface.contains("marker") ||
                   surface.contains("particle") ||
                   surface.contains("case") ||
                   surface.contains("affix") ||
                   surface.contains("context") ||
                   surface.contains("evidential") {
                    is_grammar = true;
                    break;
                }
            }
        }
        
        if is_grammar {
            grammar_markers.push(entry);
        } else {
            lexical_entries.push(entry);
        }
    }
    
    println!("=== GRAMMAR MARKERS WITHOUT DEFINITIONS ({}) ===", grammar_markers.len());
    for entry in grammar_markers.iter().take(50) {
        let key = entry.identifier.iter().map(|&w| format!("{}", w)).collect::<Vec<_>>().join(" ");
        let forms: Vec<&str> = entry.translation.iter()
            .filter(|f| f.language == "en")
            .map(|f| f.surface.as_str())
            .collect();
        println!("{}: {}", key, forms.join(", "));
    }
    if grammar_markers.len() > 50 {
        println!("... and {} more", grammar_markers.len() - 50);
    }
    
    println!("\n=== LEXICAL ENTRIES WITHOUT DEFINITIONS ({}) ===", lexical_entries.len());
    for entry in lexical_entries.iter().take(30) {
        let key = entry.identifier.iter().map(|&w| format!("{}", w)).collect::<Vec<_>>().join(" ");
        let forms: Vec<&str> = entry.translation.iter()
            .filter(|f| f.language == "en")
            .map(|f| f.surface.as_str())
            .collect();
        println!("{}: {}", key, forms.join(", "));
    }
    if lexical_entries.len() > 30 {
        println!("... and {} more", lexical_entries.len() - 30);
    }
    
    Ok(())
}