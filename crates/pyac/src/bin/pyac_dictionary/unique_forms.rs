//! Attach the English unique-forms catalog to the dictionary as `nwuk ryan` rows.
//!
//! This is the migration that gives every ambiguous English gloss a single
//! disambiguating handle. The catalog lives in the `pyash` sister repository as
//! `pyac_english_unique_forms.pya`; each row is a map entry whose value is an
//! escaped JSON object carrying `pyacKey` (the Pyac spelling) and `surface` (the
//! unique English form). This script reads that catalog, resolves each `pyacKey`
//! to a dictionary entry, and appends a `unique_forms` row to it.
//!
//! The join is on the **spelling**, never on a sense id or an English surface:
//! a word's identity is its spelling. Each catalog row is resolved by lowering
//! the `pyacKey` through the same canonical-spelling path the reader uses, so a
//! row that does not resolve to a real entry is reported, not silently dropped.
//!
//! The output is a new glyph source tree. It is written back over the dictionary
//! directory, then recompiled and re-apportioned to confirm the byte-identity
//! gates still hold: source → volume → source must be identical.

use super::*;
use unicode_normalization::UnicodeNormalization;

/// One catalog row: the Pyac spelling and its unique English surface.
struct CatalogRow {
    key: String,
    surface: String,
}

/// Read the catalog and extract every `(pyacKey, surface)` pair.
///
/// The catalog is a map file: a header block of `format` / `meta:` rows, then one
/// row per entry of the shape
/// `su text "pyac-english-form-<hash>" ob text "<escaped JSON>" ya`. Only the
/// `pyacKey` and `surface` fields are read; the rest (rationale, model, run id)
/// are provenance and are not part of the dictionary.
fn read_catalog(path: &Path) -> Result<Vec<CatalogRow>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        // Only the entry rows carry the JSON payload; the header rows do not.
        // The row shape is: su text "pyac-english-form-<hash>" ob text "<escaped JSON>" ya
        if !line.contains("pyac-english-form-") {
            continue;
        }
        let Some(start) = line.find("ob text \"") else {
            continue;
        };
        let after_ob = &line[start + 9..]; // skip "ob text \""
        let Some(end) = after_ob.rfind("\" ya") else {
            continue;
        };
        let escaped = &after_ob[..end];
        // Unescape the JSON string: the catalog escapes `"` as `\"`.
        let mut json = String::with_capacity(escaped.len());
        let mut chars = escaped.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => json.push('"'),
                    Some('\\') => json.push('\\'),
                    Some(other) => {
                        json.push('\\');
                        json.push(other);
                    }
                    None => json.push('\\'),
                }
            } else {
                json.push(c);
            }
        }
        let key = json_field(&json, "pyacKey")?;
        let surface = json_field(&json, "surface")?;
        rows.push(CatalogRow { key, surface });
    }
    if rows.is_empty() {
        return Err("catalog carries no pyacKey rows".into());
    }
    Ok(rows)
}

/// Pull one top-level string field out of the JSON object.
///
/// The catalog's JSON is flat (no nesting in the fields we read), so a simple
/// scan for `"field":"value"` is enough; a full JSON parser is not warranted
/// here and would add a dependency the crate does not otherwise carry.
fn json_field(json: &str, field: &str) -> Result<String, Box<dyn std::error::Error>> {
    let needle = format!("\"{field}\":\"");
    let start = json
        .find(&needle)
        .ok_or_else(|| format!("catalog row has no {field} field"))?;
    let rest = &json[start + needle.len()..];
    let end = rest
        .find('"')
        .ok_or_else(|| format!("catalog row {field} field is not terminated"))?;
    Ok(rest[..end].to_owned())
}

/// Lower a Pyac spelling to its key, the same way the reader does.
fn spelling_to_key(spelling: &str) -> Result<Vec<u16>, Box<dyn std::error::Error>> {
    let canonical = pyac::dictionary::orthodoxConforming_linguisticCommunicationProcess_spelling(spelling)
        .ok_or_else(|| format!("spelling {spelling:?} lowers to no Pyac atom"))?;
    canonical
        .split(' ')
        .map(pyac_vliw_core::word_code::encode)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("spelling {spelling:?} does not encode: {error:?}").into())
}

/// Attach the unique forms and write the new glyph source tree.
///
/// **attach unique forms**, the migration step: read the catalog, resolve each
/// `pyacKey` to an entry, append its `unique_forms` row, then re-apportion. The
/// result is written back over `dictionary_dir`; a row whose key does not resolve
/// is collected and reported rather than dropped.
pub(super) fn attach_unique_forms(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 3) {
        return Err(instructionalMessage().into());
    }
    let catalog_path = Path::new(&args[1]);
    let dictionary_dir = Path::new(&args[2]);

    // 1. Read the catalog.
    let rows = read_catalog(catalog_path)?;

    // 2. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;

    // 3. Build a key → entry index so the join is O(1) per row.
    let mut by_key: std::collections::HashMap<Vec<u16>, usize> =
        std::collections::HashMap::with_capacity(volume.entries.len());
    for (index, entry) in volume.entries.iter().enumerate() {
        by_key.insert(entry.identifier.clone(), index);
    }

    // 4. Attach each row. A row whose key does not resolve is reported, not dropped.
    let mut attached = 0usize;
    let mut unresolved: Vec<String> = Vec::new();
    for row in &rows {
        let key = match spelling_to_key(&row.key) {
            Ok(key) => key,
            Err(error) => {
                unresolved.push(format!("{}: {error}", row.key));
                continue;
            }
        };
        let Some(index) = by_key.get(&key).copied() else {
            unresolved.push(format!("{}: no such dictionary entry", row.key));
            continue;
        };
        let entry = &mut volume.entries[index];
        // Do not attach a surface the entry already carries, so re-running the
        // migration is idempotent.
        if entry
            .unique_translation
            .iter()
            .any(|form| form.surface == row.surface)
        {
            continue;
        }
        entry.unique_translation.push(pyac::dictionary::LexicalForm {
            language: "en".to_owned(),
            surface: row.surface.clone(),
            normalized: row.surface.nfc().collect(),
        });
        attached += 1;
    }

    // 5. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }

    Ok(json!({
        "command": "attach-unique-forms",
        "catalog": args[1],
        "dictionary": args[2],
        "catalogRows": rows.len(),
        "attached": attached,
        "unresolved": unresolved.len(),
        "unresolvedSample": unresolved.iter().take(20).collect::<Vec<_>>(),
        "filesWritten": parts.files.len(),
    }))
}