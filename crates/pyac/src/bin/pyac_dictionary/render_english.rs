//! Render dictionary entries in readable English.
//!
//! This is a human-readable rendering of dictionary entries, designed to be
//! lossless (every record present) and machine-reconstructable while using
//! English word order and unique English forms where available.
//!
//! Unlike the `.en.pya` format, this renderer produces text that agents can
//! read and author directly, without the verbose frame notation.

use super::*;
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

/// Render a single entry in readable English.
fn render_entry(entry: &pyac::dictionary::DictionaryVolumeEntry, out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    // Start with the key spelling.
    let key_spelling = spell_key(&entry.key)?;
    out.push_str(&key_spelling);
    out.push('\n');

    // English lexical forms.
    let english_forms: Vec<String> = entry
        .lexical_forms
        .iter()
        .filter(|form| form.language == "en")
        .map(|form| form.surface.clone())
        .collect();

    if !english_forms.is_empty() {
        out.push_str("  english: ");
        out.push_str(&english_forms.join(", "));
        out.push('\n');
    }

    // Unique English forms (nwuk ryan).
    let unique_forms: Vec<String> = entry
        .unique_forms
        .iter()
        .filter(|form| form.language == "en")
        .map(|form| form.surface.clone())
        .collect();

    if !unique_forms.is_empty() {
        out.push_str("  unique: ");
        out.push_str(&unique_forms.join(", "));
        out.push('\n');
    }

    // Other lexical forms.
    let other_forms: Vec<&pyac::dictionary::LexicalForm> = entry
        .lexical_forms
        .iter()
        .filter(|form| form.language != "en")
        .collect();

    for form in other_forms {
        out.push_str(&format!("  {}: {}\n", form.language, form.surface));
    }

    // Source links.
    for link in &entry.source_links {
        out.push_str(&format!(
            "  source: {} {} {} ({})\n",
            link.dataset, link.release, link.identifier, link.relation
        ));
    }

    // Source glosses.
    for gloss in &entry.source_glosses {
        out.push_str(&format!(
            "  gloss [{} {} {}]: {}\n",
            gloss.language, gloss.dataset, gloss.identifier, gloss.text
        ));
    }

    out.push('\n');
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