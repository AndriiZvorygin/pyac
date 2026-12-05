//! Decode Pyac words into English words, in order.
//!
//! This is a word-level decoder: each Pyac atom is looked up in the dictionary
//! and replaced with its English equivalent. The result is English text that
//! can be read and authored by agents who don't know Pyac syntax.
//!
//! No record-kind labels, no frames, no structure — just the English words.

use super::*;
use std::fmt::Write;
use pyac::dictionary::DictionaryVolume;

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

    let mut output = String::new();
    for entry in &volume.entries {
        render_entry(entry, &mut output)?;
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

/// Decode a single entry into su...ob format.
fn render_entry(entry: &pyac::dictionary::DictionaryVolumeEntry, out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    // Decode the key.
    let key_words = spell_key(&entry.key)?;
    
    // Entry declaration: su name <key> ob immune be text ya
    writeln!(out, "su name {key_words} ob immune be text ya")?;
    
    // English lexical forms: su name <key> as en from <surface> to <normalized> be text ya
    for form in &entry.lexical_forms {
        if form.language == "en" {
            writeln!(out, "su name {key_words} as en from {} to {} be text ya", form.surface, form.normalized)?;
        }
    }
    
    // Unique forms: su name <key> as en from <surface> to <normalized> be text ya
    for form in &entry.unique_forms {
        if form.language == "en" {
            writeln!(out, "su name {key_words} as en from {} to {} be text ya", form.surface, form.normalized)?;
        }
    }
    
    // Source links: su name <key> as <dataset> from <release> to <identifier> by <relation> be text ya
    for link in &entry.source_links {
        writeln!(out, "su name {key_words} as {} from {} to {} by {} be text ya", link.dataset, link.release, link.identifier, link.relation)?;
    }
    
    // Source glosses: su name <key> as <language> from <dataset> to <identifier> with <text> be text ya
    for gloss in &entry.source_glosses {
        writeln!(out, "su name {key_words} as {} from {} to {} with {} be text ya", gloss.language, gloss.dataset, gloss.identifier, gloss.text)?;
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