//! Glyph source shards: apportion a volume into files and assemble those files.

//! Named after `psuk hbiit` ("incomplete piece", unique translation).
//! Pyac key: `psuk hbiit`. Dictionary lookup: *an incomplete piece or fragment*.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{Display, Formatter};

use super::rule_book::DictionaryVolume;

#[path = "incomplete_piece/contributory_help.rs"]
mod contributory_help;
use contributory_help::{
    is_separatePart_computerFileName, line_shape, ruleSpecifiedDataProcessing_computerFileName,
    separatePart_prefix, separatePart_prefix_from_computerFileName,
};

/// **metadata**, Pyac key `hzeut` (Open English WordNet 2025 `n:08479732-n`):
/// *data about data*. This source file contains the dictionary profile metadata.
pub const PROFILE_SOURCE_FILE: &str = "hze2t.pya";

/// **apportioning**, Pyac key `syap plon` (`n:01086561-n`): the files produced by
/// distributing the dictionary volume into its authored source shards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryParts {
    /// The profile first, shard files sorted by prefix, then operation files by name.
    pub files: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartsError(pub String);

impl Display for PartsError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PartsError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LineShape {
    Entry(String),
    OperationSignature(String),
    Record,
    Other,
}

/// **separate-part**, Pyac key `drec pfun` (`n:03938441-n`): *"a separate part of
/// a whole"* — here, the **computer-file-name** for one prefix-named source file.
/// **computer-file-name**, Pyac key `vlam` (Open English WordNet 2025
/// `n:06346543-n`): *"the name given to a computer file in order to distinguish it
/// from other files"*. The prefix is the first two characters of the entry
/// identifier (the Pyac spelling key).
pub fn separatePart_computerFileName(prefix: &str) -> String {
    format!("{prefix}.pya")
}

/// **apportion**, Pyac key `syap plon` (`v:02299140-v`): split a decoded volume
/// into its profile, glyph shards, and operation files.
pub fn apportion_dictionary(volume: &DictionaryVolume) -> Result<DictionaryParts, PartsError> {
    let text = super::decode_linguisticCommunicationProcess_informationSource(volume).map_err(|error| PartsError(error.to_string()))?;
    let mut lines = text.lines();
    let profile = [
        lines
            .next()
            .ok_or_else(|| PartsError("glyph source has no kind marker".into()))?,
        lines
            .next()
            .ok_or_else(|| PartsError("glyph source has no profile metadata".into()))?,
    ]
    .join("\n")
        + "\n";

    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut operation_files: BTreeMap<String, String> = BTreeMap::new();
    let mut operation_owners = std::collections::HashSet::<(String, String)>::new();
    let mut current: Option<String> = None;
    for (index, line) in lines.enumerate() {
        if line == "prah" {
            continue;
        }
        match line_shape(line) {
            Some(LineShape::Entry(key)) => {
                if entries.insert(key.clone(), format!("{line}\n")).is_some() {
                    return Err(PartsError(format!("duplicate entry declaration {key:?}")));
                }
                current = Some(key);
            }
            Some(LineShape::OperationSignature(verb)) => {
                let owner = current.as_deref().ok_or_else(|| {
                    PartsError(format!(
                        "operation signature at line {} precedes an entry",
                        index + 3
                    ))
                })?;
                let file = ruleSpecifiedDataProcessing_computerFileName(&verb);
                if file == PROFILE_SOURCE_FILE {
                    return Err(PartsError(format!(
                        "signature verb {verb:?} collides with the profile filename"
                    )));
                }
                let owner_key = (file.clone(), owner.to_owned());
                // Determine if this operation file will be merged into a shard
                // (two-character name matching a shard prefix). If so, skip prepending
                // the declaration since the shard already contains it.
                let stem = file.strip_suffix(".pya").unwrap_or(&file);
                let will_merge_into_shard = stem.len() == 2
                    && stem
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
                let output = operation_files.entry(file).or_default();
                if operation_owners.insert(owner_key) && !will_merge_into_shard {
                    let declaration = entries.get(owner).ok_or_else(|| {
                        PartsError(format!("operation signature for missing entry {owner:?}"))
                    })?;
                    output.push_str(declaration);
                }
                output.push_str(line);
                output.push('\n');
            }
            Some(LineShape::Record) => {
                let owner = current.as_deref().ok_or_else(|| {
                    PartsError(format!("record at line {} precedes an entry", index + 3))
                })?;
                let entry = entries
                    .get_mut(owner)
                    .ok_or_else(|| PartsError(format!("record for missing entry {owner:?}")))?;
                entry.push_str(line);
                entry.push('\n');
            }
            Some(LineShape::Other) | None => {
                return Err(PartsError(format!(
                    "glyph renderer produced an unclassified line {}: {line}",
                    index + 3
                )));
            }
        }
    }

    let mut shards: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (key, text) in entries {
        let prefix = separatePart_prefix(&key);
        shards.entry(prefix).or_default().push((key, text));
    }

    let mut files = vec![(PROFILE_SOURCE_FILE.to_owned(), profile)];
    for (prefix, mut entries) in shards {
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        let mut body = entries
            .into_iter()
            .map(|(_, text)| text)
            .collect::<String>();
        // If an operation file has the same name as this shard (e.g. ba.pya),
        // append its content here instead of creating a separate file. The declaration
        // was not prepended for shard-colliding operations, so no deduplication needed.
        let shard_name = separatePart_computerFileName(&prefix);
        if let Some(op_body) = operation_files.remove(&shard_name) {
            body.push_str(&op_body);
        }
        files.push((shard_name, body));
    }
    // Remaining operation files that don't collide with shard names.
    files.extend(operation_files);
    Ok(DictionaryParts { files })
}

/// **foregather**, Pyac identifier `txes kcat`: *"collect in one place"* —
/// concatenate the flat glyph source files into parser input. The profile is
/// read first; shard files follow sorted by prefix, then operation files by
/// filename. Each operation record is attached to its owning entry before
/// parsing.
pub fn foregather_parts(files: &BTreeMap<String, String>) -> Result<String, PartsError> {
    let profile = files
        .get(PROFILE_SOURCE_FILE)
        .ok_or_else(|| PartsError(format!("missing profile file {PROFILE_SOURCE_FILE}")))?;
    let profile_lines: Vec<&str> = profile
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if profile_lines.len() != 2 {
        return Err(PartsError(format!(
            "{PROFILE_SOURCE_FILE} must contain exactly two profile sentences"
        )));
    }

    let mut shard_names = Vec::new();
    let mut operation_names = Vec::new();
    for name in files.keys() {
        if name == PROFILE_SOURCE_FILE {
            continue;
        }
        if !name.ends_with(".pya") {
            return Err(PartsError(format!(
                "unexpected file in dictionary parts: {name}"
            )));
        }
        
        let body = &files[name];
        let mut has_operation_signature = false;
        for line in body.lines() {
            if let Some(LineShape::OperationSignature(_)) = line_shape(line) {
                has_operation_signature = true;
                break;
            }
        }
        
        // Two-character-named files are always shards. If they also contain operation
        // signatures (e.g. ba.pya), they are added to both lists so entries and dispatch
        // records are both processed.
        if is_separatePart_computerFileName(name) {
            shard_names.push(name.clone());
            if has_operation_signature {
                operation_names.push(name.clone());
            }
        } else if has_operation_signature {
            operation_names.push(name.clone());
        } else {
            return Err(PartsError(format!(
                "unexpected file in dictionary parts: {name}"
            )));
        }
    }
    shard_names.sort();
    operation_names.sort();

    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut entry_order: Vec<String> = Vec::new();
    for name in &shard_names {
        let prefix = separatePart_prefix_from_computerFileName(name);
        let body = &files[name];
        let mut current: Option<String> = None;
        for (index, line) in body.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            match line_shape(line) {
                Some(LineShape::Entry(key)) => {
                    if entries.contains_key(&key) {
                        return Err(PartsError(format!("duplicate entry {key:?}")));
                    }
                    let expected = separatePart_prefix(&key);
                    if expected != prefix {
                        return Err(PartsError(format!(
                            "entry {key:?} belongs in shard {expected:?} but appears in {name:?}"
                        )));
                    }
                    let slot = entries.entry(key.clone()).or_default();
                    slot.push_str(line);
                    slot.push('\n');
                    entry_order.push(key.clone());
                    current = Some(key);
                }
                Some(LineShape::Record) => {
                    addenda_note(&mut entries, &current, line, index + 1)?;
                }
                Some(LineShape::OperationSignature(_)) => {
                    // Operation signatures in shard files are handled by the operation
                    // processing pass; skip them here during entry parsing.
                }
                Some(LineShape::Other) | None => {
                    return Err(PartsError(format!(
                        "unclassified glyph line in {name:?}: {line}"
                    )));
                }
            }
        }
    }

    let mut dispatch_by_key: HashMap<String, String> = HashMap::new();
    for name in operation_names {
        let Some(stem) = name.strip_suffix(".pya") else {
            continue;
        };
        let verb_key = stem.replace('_', " ");
        let body = &files[&name];
        let mut has_dispatch = false;
        let mut active_owner: Option<String> = None;
        let mut owner_has_signature = false;
        let mut declared_owners = std::collections::HashSet::new();
        for line in body.lines().filter(|line| !line.trim().is_empty()) {
            match line_shape(line) {
                Some(LineShape::Entry(owner)) => {
                    // In combined shard+operation files, entry declarations are already
                    // processed by the shard pass. Just track the owner for dispatch attachment.
                    if active_owner.is_some() && !owner_has_signature {
                        return Err(PartsError(format!(
                            "operation owner block has no signature in {name:?}"
                        )));
                    }
                    if !declared_owners.insert(owner.clone()) {
                        return Err(PartsError(format!(
                            "operation file {name:?} declares owner {owner:?} more than once"
                        )));
                    }
                    if !entries.contains_key(&owner) {
                        return Err(PartsError(format!(
                            "operation file {name:?} names missing entry {owner:?}"
                        )));
                    }
                    active_owner = Some(owner);
                    owner_has_signature = false;
                }
                Some(LineShape::OperationSignature(verb)) => {
                    let signature_stem = verb.split_whitespace().collect::<Vec<_>>().join("_");
                    if signature_stem != stem {
                        return Err(PartsError(format!(
                            "operation file {name:?} contains signature for {verb:?}"
                        )));
                    }
                    let owner = active_owner.as_ref().ok_or_else(|| {
                        PartsError(format!(
                            "operation signature in {name:?} precedes its owner declaration"
                        ))
                    })?;
                    owner_has_signature = true;
                    let output = dispatch_by_key.entry(owner.clone()).or_default();
                    output.push_str(line);
                    output.push('\n');
                    has_dispatch = true;
                }
                Some(LineShape::Record) | Some(LineShape::Other) | None => {
                    // Skip non-operation lines in combined shard+operation files.
                    // Records and other content are handled by the shard pass.
                }
            }
        }
        if active_owner.is_some() && !owner_has_signature {
            return Err(PartsError(format!(
                "operation owner block has no signature in {name:?}"
            )));
        }
        if !has_dispatch {
            return Err(PartsError(format!("operation file {name:?} is empty")));
        }
        if !entries.contains_key(&verb_key) {
            return Err(PartsError(format!(
                "operation file {name:?} names missing verb entry {verb_key:?}"
            )));
        }
    }

    let mut output = profile_lines.join("\n") + "\n";
    for key in entry_order {
        output.push_str(&entries[&key]);
        if let Some(dispatch) = dispatch_by_key.remove(&key) {
            output.push_str(&dispatch);
        }
    }
    if let Some((key, _)) = dispatch_by_key.into_iter().next() {
        return Err(PartsError(format!(
            "operation records reference missing entry {key:?}"
        )));
    }
    output.push_str("prah\n");
    Ok(output)
}

fn addenda_note(
    entries: &mut BTreeMap<String, String>,
    current: &Option<String>,
    line: &str,
    line_number: usize,
) -> Result<(), PartsError> {
    let owner = current
        .as_deref()
        .ok_or_else(|| PartsError(format!("record at line {line_number} precedes an entry")))?;
    let block = entries
        .get_mut(owner)
        .ok_or_else(|| PartsError(format!("record for undeclared entry {owner:?}")))?;
    block.push_str(line);
    block.push('\n');
    Ok(())
}

#[cfg(test)]
#[path = "incomplete_piece/disease_test_sub.rs"]
mod disease_test_sub;
