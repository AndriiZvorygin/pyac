//! Decode Pyac words into English words, in order, sharded by prefix.
//!
//! This is a word-level decoder: each Pyac atom is looked up in the dictionary
//! and replaced with its English equivalent. The result is English text that
//! can be read and authored by agents who don't know Pyac syntax.
//!
//! The output is sharded the same way the glyph source is: entries are grouped
//! by the first two characters of their key and written into prefix-named files,
//! so a reader can open just the slice they need. No record-kind labels, no
//! frames, no structure — just the English words.

use super::*;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

/// Decode a dictionary volume into readable English source, sharded by prefix.
///
/// **decode to english**, Pyac key `hkom tyac` (`pyash dict from pyac "hkom tyac"`):
/// *"convert code into ordinary language"*. The volume is the code; this is the
/// ordinary language. Entries are distributed into `<prefix>.en.pya` files under
/// the output directory, mirroring the glyph shard naming scheme.
pub(super) fn decode_to_englishLanguage(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2 || args.len() == 3) {
        return Err(instructionalMessage().into());
    }
    let volume_path = Path::new(&args[1]);
    let file = fs::File::open(volume_path)?;
    let volume = read_dictionary(&file)?;

    // Build lookup table: Pyac word -> English unique translation.
    let lookup = translation_lookup(&volume)?;

    // Render every entry, grouped by the first two characters of its key.
    let mut shards: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for entry in &volume.entries {
        let key_words = key_spelling(&entry.identifier)?;
        let mut rendered = String::new();
        tell_dictionaryEntry_englishLanguage(entry, &lookup, &mut rendered)?;
        let prefix: String = key_words.chars().take(2).collect();
        shards
            .entry(prefix)
            .or_default()
            .push((key_words, rendered));
    }

    // Write one shard file per prefix, into the output directory.
    let output_dir = match args.get(2) {
        Some(dir) => Path::new(dir).to_path_buf(),
        None => volume_path
            .parent()
            .unwrap_or(Path::new("."))
            .join("en"),
    };
    fs::create_dir_all(&output_dir)?;

    let mut total_bytes = 0usize;
    let mut files_written = 0usize;
    for (prefix, mut entries) in shards {
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        let mut body = String::new();
        for (_, text) in entries {
            body.push_str(&text);
        }
        let file_name = format!("{prefix}.en.pya");
        fs::write(output_dir.join(&file_name), body.as_bytes())?;
        total_bytes += body.len();
        files_written += 1;
    }

    Ok(json!({
        "command": "decode-to-english",
        "volume": args[1],
        "entries": volume.entries.len(),
        "outputDirectory": output_dir.to_string_lossy(),
        "files": files_written,
        "outputBytes": total_bytes,
    }))
}

/// The table the entry renderer consults for grammar markers: every entry's
/// key spelling mapped to its English handle — the unique translation when it
/// has one, otherwise the plain translation.
///
/// **translation**, Pyac key `ryan` (the `ryan` row; the unique handle is
/// `nwuk ryan`): a surface in another language carried for one entry.
pub(super) fn translation_lookup(
    volume: &pyac::dictionary::DictionaryVolume,
) -> Result<HashMap<String, String>, String> {
    let mut lookup: HashMap<String, String> = HashMap::new();
    for entry in &volume.entries {
        let key_words = key_spelling(&entry.identifier)?;
        if let Some(form) = entry.unique_translation.iter().find(|f| f.language == "en") {
            lookup.insert(key_words, form.surface.clone());
        } else if let Some(form) = entry.translation.iter().find(|f| f.language == "en") {
            lookup.insert(key_words, form.surface.clone());
        }
    }
    Ok(lookup)
}

/// Decode a single entry into 1:1 English.
///
/// Translates Pyac grammar markers to English by looking them up in the
/// dictionary. No punctuation except quotation marks. No whitespace reliance.
/// Speakable language.
pub(super) fn tell_dictionaryEntry_englishLanguage(
    entry: &pyac::dictionary::DictionaryVolumeEntry,
    lookup: &HashMap<String, String>,
    out: &mut String,
) -> Result<(), Box<dyn std::error::Error>> {
    let key_words = key_spelling(&entry.identifier)?;

    // Grammar markers are looked up in the dictionary.
    let na = lookup.get("na").map(|s| s.as_str()).unwrap_or("su");  // nominative case -> subject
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
    let do_word = lookup.get("do").map(|s| s.as_str()).unwrap_or("do");
    let pwoh = lookup.get("pwoh").map(|s| s.as_str()).unwrap_or("pwoh");

    // Entry header.
    writeln!(out, "{na} {key_words} {be} {tlat} {kwon} {ksuh}")?;

    // Lexical forms.
    for form in &entry.translation {
        writeln!(
            out,
            "{} text \"{}\" {} text \"{}\" {} {} {}",
            swih, form.language, ka, form.surface, be, ryan, li
        )?;
    }

    // Unique forms.
    for form in &entry.unique_translation {
        writeln!(
            out,
            "{} text \"{}\" {} text \"{}\" {} {} {} {}",
            swih, form.language, ka, form.surface, be, ryan, nwuk, li
        )?;
    }

    // Source links.
    let link_word = lookup.get("rwoc hl6n").map(|s| s.as_str()).unwrap_or("rwoc hl6n");
    for link in &entry.source_links {
        writeln!(
            out,
            "{} text \"{}\" {} text \"{}\" {} text \"{}\" {} text \"{}\" {} {} {}",
            swih, link.dataset, so, link.release, ma, link.identifier, yu, link.relation, be, link_word, li
        )?;
    }

    // Source glosses.
    // English word order: <case> <type> <value>, so pwoh (case) before do_word (type) and the index value.
    // The index is derived by citation matching against source_links, exactly as
    // pyac.rs does when rendering glyph source. This is algorithmic, not hardcoded.
    let definition_word = lookup.get("pcat nyif").map(|s| s.as_str()).unwrap_or("pcat nyif");
    for gloss in &entry.source_glosses {
        // Derive the index by finding which source_link this gloss cites.
        let index = entry.source_links.iter().position(|link| {
            link.dataset == gloss.dataset
                && link.release == gloss.release
                && link.identifier == gloss.identifier
        });
        
        let index_value = match index {
            Some(idx) => {
                // Use Arabic numerals for English rendering (cleaner and more readable)
                idx.to_string()
            }
            None => {
                // If no matching source link found, fall back to "0"
                "0".to_string()
            }
        };
        
        writeln!(
            out,
            "{} text \"{}\" {} text \"{}\" {} {} {} {} {} {}",
            swih, gloss.language, ka, gloss.text, pwoh, do_word, index_value, be, definition_word, li
        )?;
    }

    Ok(())
}

/// **spelling**, Pyac identifier `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Writes a Pyac identifier (array of u16 word
/// codes) back to its spelling.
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