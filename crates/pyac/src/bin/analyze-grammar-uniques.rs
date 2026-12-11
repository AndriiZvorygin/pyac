//! Analyze grammar words (by glyph shape) whose unique translation is too long.
//!
//! Grammar words should have short unique translations per the vocabulary rubric.
//! This tool identifies candidates and shows their definition for review.

use pyac::dictionary::read_dictionary;
use pyac_vliw_core::word_code::{classify, WordClass};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
struct GrammarAnalysis {
    key: String,
    glyph_count: usize,
    lexical: String,
    unique: String,
    definition: String,
    needs_shortening: bool,
}

#[derive(Serialize)]
struct Report {
    command: &'static str,
    total_grammar: usize,
    needs_shortening: usize,
    already_short: usize,
    entries: Vec<GrammarAnalysis>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: analyze-grammar-uniques <volume.pyac>");
        std::process::exit(1);
    }

    let volume_path = Path::new(&args[1]);
    let file = fs::File::open(volume_path)?;
    let volume = read_dictionary(&file)?;

    let mut entries = Vec::new();
    let mut needs_shortening = 0;
    let mut already_short = 0;

    for entry in &volume.entries {
        let key = key_spelling(&entry.identifier)?;
        
        // Classify by glyph shape.
        let class = classify(key.as_bytes()).ok();
        let is_grammar = matches!(class, Some(WordClass::ShortGrammar | WordClass::LongGrammar));
        if !is_grammar {
            continue;
        }
        let glyph_count = key.chars().count();

        let lexical = entry
            .translation
            .iter()
            .find(|f| f.language == "en")
            .map(|f| f.surface.clone())
            .unwrap_or_default();

        let unique = entry
            .unique_translation
            .iter()
            .find(|f| f.language == "en")
            .map(|f| f.surface.clone())
            .unwrap_or_default();

        let definition = entry
            .source_glosses
            .iter()
            .find(|g| g.language == "en" && !g.text.is_empty())
            .map(|g| g.text.clone())
            .unwrap_or_default();

        // A unique needs shortening if it is more than one word or longer than 8 chars.
        let word_count = unique.split_whitespace().count();
        let needs = word_count > 1 || unique.len() > 8;

        if needs {
            needs_shortening += 1;
        } else {
            already_short += 1;
        }

        entries.push(GrammarAnalysis {
            key,
            glyph_count,
            lexical,
            unique,
            definition,
            needs_shortening: needs,
        });
    }

    let report = Report {
        command: "analyze-grammar-uniques",
        total_grammar: entries.len(),
        needs_shortening,
        already_short,
        entries,
    };

    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Writes a Pyac key (array of u16 word codes)
/// back to its spelling; a word that does not decode is an error.
fn key_spelling(key: &[u16]) -> Result<String, String> {
    let mut result = String::new();
    for (i, &word) in key.iter().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        let mut buffer = [0u8; 8];
        let len = pyac_vliw_core::word_code::decode(word, &mut buffer)
            .map_err(|e| format!("failed to decode word 0x{word:04x}: {e:?}"))?;
        let text = std::str::from_utf8(&buffer[..len])
            .map_err(|e| format!("failed to decode word 0x{word:04x} as UTF-8: {e}"))?;
        result.push_str(text);
    }
    Ok(result)
}