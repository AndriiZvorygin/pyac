#![allow(non_snake_case)]
//! Comprehensive analysis of entries missing definitions, with categorization and recommendations.

use pyac::dictionary::read_dictionary;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;

#[derive(Serialize, Clone)]
struct EntryAnalysis {
    key: String,
    word_count: usize,
    lexical_forms: Vec<String>,
    has_unique: bool,
    category: String,
    recommendation: String,
    suggested_citation: Option<String>,
}

#[derive(Serialize)]
struct AnalysisReport {
    total_without_definitions: usize,
    by_category: HashMap<String, usize>,
    entries: Vec<EntryAnalysis>,
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Writes a Pyac key (array of u16 word codes)
/// back to its spelling; a word that does not decode becomes `<code>`.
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

fn group_dictionaryEntry(entry: &pyac::dictionary::DictionaryVolumeEntry, spelled_key: &str) -> (String, String, Option<String>) {
    let word_count = entry.identifier.len();
    
    // Check lexical forms for categorization
    let mut categories = Vec::new();
    let mut recommendation = String::new();
    let mut suggested_citation = None;
    
    for form in &entry.translation {
        if form.language == "en" {
            let surface = &form.surface;
            
            // Grammar markers
            if surface.contains("mood") {
                categories.push("mood");
                recommendation = "Add usage explanation citing ISA documentation".to_string();
                suggested_citation = Some("software-documentation/design-specification/27-pyash-vliw-isa.md".to_string());
            } else if surface.contains("case") {
                categories.push("case");
                recommendation = "Add usage explanation citing ISA documentation".to_string();
                suggested_citation = Some("software-documentation/design-specification/27-pyash-vliw-isa.md".to_string());
            } else if surface.contains("marker") || surface.contains("particle") {
                categories.push("marker");
                recommendation = "Add usage explanation citing grammar documentation".to_string();
                suggested_citation = Some("software-documentation/design-specification/pyac-sentence-lowering.md".to_string());
            } else if surface.contains("context") {
                categories.push("context");
                recommendation = "Add usage explanation citing semantic slices documentation".to_string();
                suggested_citation = Some("software-documentation/design-specification/pyac-vliw-semantic-slices.md".to_string());
            } else if surface.contains("affix") {
                categories.push("affix");
                recommendation = "Add usage explanation citing morphology documentation".to_string();
                suggested_citation = Some("software-documentation/design-specification/27-pyash-vliw-isa.md".to_string());
            } else {
                categories.push("lexical");
                recommendation = "Needs external citation (Wiktionary, WordNet, etc.)".to_string();
            }
        }
    }
    
    if entry.translation.is_empty() {
        categories.push("no_lexical_forms");
        recommendation = "Consider purging or investigate if entry is needed".to_string();
    }
    
    let category = categories.join("_");
    (category, recommendation, suggested_citation)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: analyze-missing-definitions <volume.pyac>");
        std::process::exit(1);
    }
    
    let file = fs::File::open(&args[1])?;
    let volume = read_dictionary(&file)?;
    
    let mut entries_without_definitions = Vec::new();
    let mut by_category: HashMap<String, usize> = HashMap::new();
    
    for entry in &volume.entries {
        // Check if entry has a definition
        let has_definition = entry.source_glosses.iter().any(|g| {
            g.language == "en" && !g.text.is_empty()
        });
        
        if !has_definition {
            let spelled_key = key_spelling(&entry.identifier);
            let (category, recommendation, suggested_citation) = group_dictionaryEntry(entry, &spelled_key);
            
            let lexical_forms: Vec<String> = entry.translation.iter()
                .filter(|f| f.language == "en")
                .map(|f| f.surface.clone())
                .collect();
            
            let has_unique = !entry.unique_translation.is_empty();
            
            entries_without_definitions.push(EntryAnalysis {
                key: spelled_key,
                word_count: entry.identifier.len(),
                lexical_forms,
                has_unique,
                category: category.clone(),
                recommendation,
                suggested_citation,
            });
            
            *by_category.entry(category).or_insert(0) += 1;
        }
    }
    
    let report = AnalysisReport {
        total_without_definitions: entries_without_definitions.len(),
        by_category,
        entries: entries_without_definitions,
    };
    
    println!("{}", serde_json::to_string_pretty(&report)?);
    
    Ok(())
}