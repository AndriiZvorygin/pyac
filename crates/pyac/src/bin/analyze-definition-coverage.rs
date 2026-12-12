//! Analyze dictionary definition coverage and identify entries missing definitions.

use pyac::dictionary::read_dictionary;
use serde::Serialize;
use std::fs;

#[derive(Serialize)]
struct DefinitionCoverage {
    total_entries: usize,
    entries_with_definitions: usize,
    entries_without_definitions: usize,
    coverage_percent: f64,
    atoms_without_definitions: usize,
    compounds_without_definitions: usize,
}

/// **examine**, Pyac identifier `hzi7n` (`pyash dict from pyac hzi7n`):
/// *"consider in detail and subject to analysis"*; **coverage-extent**, Pyac
/// identifier `tyun kwak` (Open English WordNet 2025 `n:05131025-n`): *"the extent
/// to which something is covered"*. Reports how thoroughly the volume's entries
/// carry English definitions, counting the atoms and compounds that carry none.
pub fn examine_definition_coverageExtent(
    volume_path: &str,
) -> Result<DefinitionCoverage, Box<dyn std::error::Error>> {
    let file = fs::File::open(volume_path)?;
    let volume = read_dictionary(&file)?;
    
    let mut total_entries = 0;
    let mut entries_with_definitions = 0;
    let mut entries_without_definitions = 0;
    let mut atoms_without_definitions = 0;
    let mut compounds_without_definitions = 0;
    
    for entry in &volume.entries {
        total_entries += 1;
        let word_count = entry.identifier.len();
        
        // Check if entry has a definition
        let has_definition = entry.source_glosses.iter().any(|gloss| {
            gloss.language == "en" && !gloss.text.is_empty()
        });
        
        if has_definition {
            entries_with_definitions += 1;
        } else {
            entries_without_definitions += 1;
            if word_count == 1 {
                atoms_without_definitions += 1;
            } else {
                compounds_without_definitions += 1;
            }
        }
    }
    
    let coverage_percent = if total_entries > 0 {
        (entries_with_definitions as f64 / total_entries as f64) * 100.0
    } else {
        0.0
    };
    
    Ok(DefinitionCoverage {
        total_entries,
        entries_with_definitions,
        entries_without_definitions,
        coverage_percent,
        atoms_without_definitions,
        compounds_without_definitions,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: analyze-definition-coverage <volume.pyac>");
        std::process::exit(1);
    }
    
    let coverage = examine_definition_coverageExtent(&args[1])?;
    println!("{}", serde_json::to_string_pretty(&coverage)?);
    
    Ok(())
}