//! Decode Pyac words into English words, in order.
//!
//! This is a word-level decoder: each Pyac atom is looked up in the dictionary
//! and replaced with its English equivalent. The result is English text that
//! can be read and authored by agents who don't know Pyac syntax.
//!
//! No record-kind labels, no frames, no structure — just the English words.

use super::*;
use std::fmt::Write;
use pyac::dictionary::{DictionaryVolume, DictionaryFileReader};
use pyac::word_category::WordCategory;

/// Render a dictionary entry in readable English.
///
/// **render english**, Pyac key `hkom tyac` (`pyash dict from pyac "hkom tyac"`):
/// *"convert code into ordinary language"*. The volume is the code; this is the
/// ordinary language.
pub(super) fn render_english(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(usage().into());
    }
    let volume_path = Path::new(&args[1]);
    let file = fs::File::open(volume_path)?;
    let volume = read_volume(&file)?;
    
    // Open the binary dictionary for reading raw sentences
    let mut reader = DictionaryFileReader::open_with_index(volume_path)?;

    // Build lookup table: Pyac word -> English unique translation
    // Prefer unique translations over lexical forms for grammar terms
    let mut lookup: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for entry in &volume.entries {
        let key_words = spell_key(&entry.key)?;
        // Prefer unique form (the disambiguated translation)
        if let Some(form) = entry.unique_forms.iter().find(|f| f.language == "en") {
            lookup.insert(key_words, form.surface.clone());
        } else if let Some(form) = entry.lexical_forms.iter().find(|f| f.language == "en") {
            // Fall back to lexical form if no unique form
            lookup.insert(key_words, form.surface.clone());
        }
    }

    let mut output = String::new();
    for entry in &volume.entries {
        render_entry_raw(&mut reader, entry, &lookup, &mut output)?;
    }

    // Write the rendered English to a file.
    let output_path = volume_path.with_extension("en.rendered");
    fs::write(&output_path, &output)?;

    Ok(json!({
        "command": "render-english",
        "volume": args[1],
        "entries": volume.entries.len(),
        "outputPath": output_path.to_string_lossy(),
        "outputBytes": output.len(),
    }))
}

/// Render a single entry by reading raw binary sentences.
///
/// Reads the binary .pyac structure directly and parses (case marker, type, value) tuples.
fn render_entry_raw(
    reader: &mut DictionaryFileReader<fs::File>,
    entry: &pyac::dictionary::DictionaryVolumeEntry,
    lookup: &std::collections::HashMap<String, String>,
    out: &mut String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Use the structured data approach - it's already parsed
    render_entry(entry, lookup, out)
}

/// Decode a single entry into 1:1 English.
///
/// Translates Pyac grammar markers to English by looking them up in the dictionary.
/// No punctuation except quotation marks. No whitespace reliance. Speakable language.
fn render_entry(
    entry: &pyac::dictionary::DictionaryVolumeEntry,
    lookup: &std::collections::HashMap<String, String>,
    out: &mut String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Decode the key.
    let key_words = spell_key(&entry.key)?;
    
    // Look up marker translations from the dictionary
    // su and be are grammar structure markers, rendered as-is
    let su = "su";
    let be = "be";
    let tlat = lookup.get("tlat").map(|s| s.as_str()).unwrap_or("tlat");
    let kwon = lookup.get("kwon").map(|s| s.as_str()).unwrap_or("kwon");
    let ksuh = lookup.get("ksuh").map(|s| s.as_str()).unwrap_or("ksuh");
    let swih = lookup.get("swih").map(|s| s.as_str()).unwrap_or("as");
    let ka = lookup.get("ka").map(|s| s.as_str()).unwrap_or("ob");
    let ryan = lookup.get("ryan").map(|s| s.as_str()).unwrap_or("translation");
    let nwuk = lookup.get("nwuk").map(|s| s.as_str()).unwrap_or("unique");
    let li = lookup.get("li").map(|s| s.as_str()).unwrap_or("ya");
    let so = lookup.get("so").map(|s| s.as_str()).unwrap_or("so");
    let ma = lookup.get("ma").map(|s| s.as_str()).unwrap_or("ma");
    let yu = lookup.get("yu").map(|s| s.as_str()).unwrap_or("yu");
    let rwoc = lookup.get("rwoc").map(|s| s.as_str()).unwrap_or("rwoc");
    let hl6n = lookup.get("hl6n").map(|s| s.as_str()).unwrap_or("hl6n");
    let do_word = lookup.get("do").map(|s| s.as_str()).unwrap_or("do");
    let zron = lookup.get("zron").map(|s| s.as_str()).unwrap_or("zron");
    let pwoh = lookup.get("pwoh").map(|s| s.as_str()).unwrap_or("pwoh");
    let pcat = lookup.get("pcat").map(|s| s.as_str()).unwrap_or("pcat");
    let nyif = lookup.get("nyif").map(|s| s.as_str()).unwrap_or("nyif");
    
    // Entry header: su <key> be <type> <predicate> <mood>
    writeln!(out, "{su} {key_words} {be} {tlat} {kwon} {ksuh}")?;
    
    // Lexical forms: <swih> text "<language>" <ka> text "<translation>" <be> <predicate> <mood>
    for form in &entry.lexical_forms {
        writeln!(out, "{} text \"{}\" {} text \"{}\" {} {} {}", swih, form.language, ka, form.surface, be, ryan, li)?;
    }
    
    // Unique forms: <swih> text "<language>" <ka> text "<translation>" <be> <predicate> <modifier> <mood>
    for form in &entry.unique_forms {
        writeln!(out, "{} text \"{}\" {} text \"{}\" {} {} {} {}", swih, form.language, ka, form.surface, be, ryan, nwuk, li)?;
    }
    
    // Source links: <swih> text "<dataset>" <so> text "<release>" <ma> text "<identifier>" <yu> text "<relation>" <be> <link> <li>
    // Look up "rwoc hl6n" unique translation from the dictionary, fall back to Pyac key
    let link_word = lookup.get("rwoc hl6n").map(|s| s.as_str()).unwrap_or("rwoc hl6n");
    for link in &entry.source_links {
        writeln!(out, "{} text \"{}\" {} text \"{}\" {} text \"{}\" {} text \"{}\" {} {} {}",
            swih, link.dataset, so, link.release, ma, link.identifier, yu, link.relation, be, link_word, li)?;
    }
    
    // Source glosses: <swih> text "<language>" <ka> text "<gloss>" <do> <zron> <pwoh> <be> <definition> <li>
    // Look up "pcat nyif" unique translation from the dictionary, fall back to Pyac key
    let definition_word = lookup.get("pcat nyif").map(|s| s.as_str()).unwrap_or("pcat nyif");
    for gloss in &entry.source_glosses {
        writeln!(out, "{} text \"{}\" {} text \"{}\" {} {} {} {} {} {}",
            swih, gloss.language, ka, gloss.text, do_word, zron, pwoh, be, definition_word, li)?;
    }
    
    Ok(())
}

/// Spell a key as its Pyac spelling.
fn spell_key(key: &[u16]) -> Result<String, String> {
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