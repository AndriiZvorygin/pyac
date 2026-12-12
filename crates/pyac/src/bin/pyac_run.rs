//! Implement Pyash source files.
//!
//! This module provides the `pyac run` command for implementing Pyash sentences,
//! including ceremony definitions and invocations.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

/// Run a Pyash source file.
///
/// **run**: parse and implement a Pyash source file containing sentences and
/// ceremony definitions. Outputs execution results as JSON.
pub fn run(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err("usage: pyac run <file.pya>".into());
    }
    
    let source_path = Path::new(&args[1]);
    let source = fs::read_to_string(source_path)
        .map_err(|e| format!("cannot read {}: {e}", source_path.display()))?;
    
    // For now, just parse and report what we found.
    // Full execution will be added in subsequent iterations.
    let lines: Vec<&str> = source.lines().collect();
    
    let mut ceremonies = Vec::new();
    let mut invocations = Vec::new();
    let mut other_sentences = Vec::new();
    
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        
        if trimmed.contains("be ceremony def") {
            ceremonies.push(json!({
                "line": i + 1,
                "text": trimmed,
            }));
        } else if trimmed.contains("be ceremony do") || trimmed.starts_with("from ") {
            invocations.push(json!({
                "line": i + 1,
                "text": trimmed,
            }));
        } else {
            other_sentences.push(json!({
                "line": i + 1,
                "text": trimmed,
            }));
        }
    }
    
    Ok(json!({
        "command": "run",
        "source": args[1],
        "status": "parsed_only",
        "message": "Full execution not yet implemented. This is a parse-only preview.",
        "ceremonies": ceremonies,
        "invocations": invocations,
        "otherSentences": other_sentences,
    }))
}
/// Test the mind call module against local Ollama.
pub fn test_mind(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    use pyac::mind_call::{MindConfig, interpret_word};
    
    let word = args.get(1).map(String::as_str).unwrap_or("subarctic");
    let language = args.get(2).map(String::as_str).unwrap_or("Hindi");
    
    let config = MindConfig::default();
    match interpret_word(&config, word, language) {
        Ok(result) => Ok(json!({
            "command": "test-mind",
            "word": word,
            "language": language,
            "translation": result,
        })),
        Err(e) => Ok(json!({
            "command": "test-mind",
            "word": word,
            "language": language,
            "error": e.to_string(),
        })),
    }
}
