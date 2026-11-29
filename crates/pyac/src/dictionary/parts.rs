//! Glyph source portions: apportion a volume into files and assemble those files.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{Display, Formatter};

use super::reader_codec::{RecordSubject, take_record_subject, take_vector};
use super::source::encode_line;
use super::volume::DictionaryVolume;
use super::words::{
    COMPONENT, DECLARATIVE, DICTIONARY_ENTRY, INSTRUMENTAL, OPERATION_ARGUMENT, OPERATION_RESULT,
    OPERATION_SIGNATURE, REALIS, SOURCE,
};

/// **profile metadata**, Pyac key `hze2t` (`n:08479732-n`): *data about data*.
pub const PROFILE_SOURCE_FILE: &str = "hze2t.pya";
/// **portion**, Pyac key `drec pfun` (`n:03938441-n`): *a separate part of a whole*.
pub const PORTION_STEM: &str = "tlut_tyas";

const ALPHABETS: [(u16, &str); 5] = [
    (16, "acfhiklmnpstuwy"),
    (19, "acefhiklmnoprstuwy"),
    (24, "abcdefghijklmnoprstuwyz"),
    (28, "6abcdefghijklmnopqrstuvwxyz"),
    (32, "12678abcdefghijklmnopqrstuvwxyz"),
];
const FINAL_LAYER: u16 = 33;

/// **apportioning**, Pyac key `syap plon` (`n:01086561-n`): the files produced by
/// distributing the dictionary volume into its authored source portions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryParts {
    /// The profile first, numbered portions in order, then operation files by name.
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
enum LineShape {
    Entry(String),
    Component(String),
    OperationSignature(String),
    OperationContinuation,
    Record,
    Other,
}

#[derive(Debug)]
struct EntryLines {
    layer: u16,
    lines: String,
    declaration: String,
    components: Vec<String>,
}

/// **layer**, Pyac key `tlut tyas` (`n:13872501-n`): the lowest alphabet step that
/// can spell every word in `key`.
pub fn layer_of(key: &str) -> u16 {
    key.split_whitespace()
        .map(|word| {
            ALPHABETS
                .iter()
                .find(|(_, alphabet)| word.chars().all(|glyph| alphabet.contains(glyph)))
                .map_or(FINAL_LAYER, |(layer, _)| *layer)
        })
        .max()
        .unwrap_or(FINAL_LAYER)
}

/// **portion**, Pyac key `drec pfun` (`n:03938441-n`): the filename for one
/// numbered source file. `layer` is 16, 19, 24, 28, 32, or the fallback 33.
pub fn portion_file_name(layer: u16) -> String {
    let ordinal = ALPHABETS
        .iter()
        .position(|(limit, _)| *limit == layer)
        .map_or(ALPHABETS.len() + 1, |index| index + 1);
    format!("{PORTION_STEM}_{ordinal:02}.pya")
}

/// **apportion**, Pyac key `syap plon` (`v:02299140-v`): split a decoded volume
/// into its profile, glyph portions, and operation files.
pub fn apportion_volume(volume: &DictionaryVolume) -> Result<DictionaryParts, PartsError> {
    let text = super::decode_pyac_source(volume).map_err(|error| PartsError(error.to_string()))?;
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

    let mut entries: BTreeMap<String, EntryLines> = BTreeMap::new();
    let mut operation_files: BTreeMap<String, String> = BTreeMap::new();
    let mut operation_owners = std::collections::HashSet::<(String, String)>::new();
    let mut current: Option<String> = None;
    let mut active_dispatch: Option<(String, String)> = None;
    for (index, line) in lines.enumerate() {
        if line == "prah" {
            continue;
        }
        match line_shape(line) {
            Some(LineShape::Entry(key)) => {
                if entries
                    .insert(
                        key.clone(),
                        EntryLines {
                            layer: layer_of(&key),
                            lines: format!("{line}\n"),
                            declaration: line.to_owned(),
                            components: Vec::new(),
                        },
                    )
                    .is_some()
                {
                    return Err(PartsError(format!("duplicate entry declaration {key:?}")));
                }
                current = Some(key);
                active_dispatch = None;
            }
            Some(LineShape::Component(component)) => {
                let owner = current.as_deref().ok_or_else(|| {
                    PartsError(format!("component at line {} precedes an entry", index + 3))
                })?;
                let entry = entries
                    .get_mut(owner)
                    .ok_or_else(|| PartsError(format!("component for missing entry {owner:?}")))?;
                entry.components.push(component);
                entry.lines.push_str(line);
                entry.lines.push('\n');
                active_dispatch = None;
            }
            Some(LineShape::OperationSignature(verb)) => {
                let owner = current.as_deref().ok_or_else(|| {
                    PartsError(format!(
                        "operation signature at line {} precedes an entry",
                        index + 3
                    ))
                })?;
                let file = operation_file_name(&verb);
                if file == PROFILE_SOURCE_FILE || portion_ordinal(&file).is_some() {
                    return Err(PartsError(format!(
                        "signature verb {verb:?} collides with a reserved source filename"
                    )));
                }
                let owner_key = (file.clone(), owner.to_owned());
                let output = operation_files.entry(file).or_default();
                if operation_owners.insert(owner_key) {
                    let entry = entries.get(owner).ok_or_else(|| {
                        PartsError(format!("operation signature for missing entry {owner:?}"))
                    })?;
                    output.push_str(&entry.declaration);
                    output.push('\n');
                }
                output.push_str(line);
                output.push('\n');
                active_dispatch = Some((owner.to_owned(), operation_file_name(&verb)));
            }
            Some(LineShape::OperationContinuation) => {
                let Some((owner, file)) = active_dispatch.as_ref() else {
                    return Err(PartsError(format!(
                        "operation continuation at line {} has no preceding signature",
                        index + 3
                    )));
                };
                if current.as_deref() != Some(owner) {
                    return Err(PartsError(format!(
                        "operation continuation at line {} is outside its entry",
                        index + 3
                    )));
                }
                let output = operation_files
                    .get_mut(file)
                    .expect("signature created file");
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
                entry.lines.push_str(line);
                entry.lines.push('\n');
                active_dispatch = None;
            }
            Some(LineShape::Other) | None => {
                return Err(PartsError(format!(
                    "glyph renderer produced an unclassified line {}: {line}",
                    index + 3
                )));
            }
        }
    }

    let mut portions: BTreeMap<u16, Vec<(String, String)>> = BTreeMap::new();
    for (key, mut entry) in entries {
        for component in &entry.components {
            entry.layer = entry.layer.max(layer_of(component));
        }
        portions
            .entry(entry.layer)
            .or_default()
            .push((key, entry.lines));
    }

    let mut files = vec![(PROFILE_SOURCE_FILE.to_owned(), profile)];
    for (layer, mut entries) in portions {
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        let body = entries
            .into_iter()
            .map(|(_, text)| text)
            .collect::<String>();
        files.push((portion_file_name(layer), body));
    }
    files.extend(operation_files);
    Ok(DictionaryParts { files })
}

/// Concatenate the flat glyph source files into parser input. The profile is read
/// first; numbered portions follow by ordinal, then operation files by filename.
/// Each operation record is attached to its owning entry before parsing.
pub fn assemble_parts(files: &BTreeMap<String, String>) -> Result<String, PartsError> {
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

    let mut portion_names = Vec::new();
    let mut operation_names = Vec::new();
    for name in files.keys() {
        if name == PROFILE_SOURCE_FILE {
            continue;
        }
        if portion_ordinal(name).is_some() {
            portion_names.push(name.clone());
        } else if name.ends_with(".pya") {
            operation_names.push(name.clone());
        } else {
            return Err(PartsError(format!(
                "unexpected file in dictionary parts: {name}"
            )));
        }
    }
    portion_names.sort_by_key(|name| portion_ordinal(name).unwrap_or(usize::MAX));
    operation_names.sort();

    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut entry_order: Vec<String> = Vec::new();
    let mut computed_layers: HashMap<String, u16> = HashMap::new();
    let mut assigned_layers: HashMap<String, u16> = HashMap::new();
    for name in portion_names {
        let body = &files[&name];
        let expected_layer = layer_for_portion(&name)
            .ok_or_else(|| PartsError(format!("invalid numbered portion file {name:?}")))?;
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
                    let slot = entries.entry(key.clone()).or_default();
                    slot.push_str(line);
                    slot.push('\n');
                    entry_order.push(key.clone());
                    computed_layers.insert(key.clone(), layer_of(&key));
                    assigned_layers.insert(key.clone(), expected_layer);
                    current = Some(key);
                }
                Some(LineShape::Component(component)) => {
                    let owner = current.as_deref().ok_or_else(|| {
                        PartsError(format!("component at line {} precedes an entry", index + 1))
                    })?;
                    append_record(&mut entries, &current, line, index + 1)?;
                    let layer = computed_layers.get_mut(owner).ok_or_else(|| {
                        PartsError(format!("component for missing entry {owner:?}"))
                    })?;
                    *layer = (*layer).max(layer_of(&component));
                }
                Some(LineShape::Record) => {
                    append_record(&mut entries, &current, line, index + 1)?;
                }
                Some(LineShape::OperationSignature(_) | LineShape::OperationContinuation) => {
                    return Err(PartsError(format!(
                        "operation record appears in vocabulary portion {name:?}"
                    )));
                }
                Some(LineShape::Other) | None => {
                    return Err(PartsError(format!(
                        "unclassified glyph line in {name:?}: {line}"
                    )));
                }
            }
        }
    }

    for (key, computed) in &computed_layers {
        let assigned = assigned_layers[key];
        if *computed != assigned {
            return Err(PartsError(format!(
                "entry {key:?} computes to layer {computed} but is assigned to layer {assigned}"
            )));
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
                Some(LineShape::OperationContinuation) => {
                    let owner = active_owner.as_ref().ok_or_else(|| {
                        PartsError(format!(
                            "operation continuation in {name:?} precedes its owner declaration"
                        ))
                    })?;
                    if !owner_has_signature {
                        return Err(PartsError(format!(
                            "operation continuation in {name:?} has no preceding signature"
                        )));
                    }
                    let output = dispatch_by_key.entry(owner.clone()).or_default();
                    output.push_str(line);
                    output.push('\n');
                    has_dispatch = true;
                }
                _ => {
                    return Err(PartsError(format!(
                        "non-operation glyph line in {name:?}: {line}"
                    )));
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

fn append_record(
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

fn line_shape(line: &str) -> Option<LineShape> {
    let (_, sentence) = encode_line(line, 1).ok()?;
    let words = &sentence.words;
    if words.last() != Some(&REALIS) {
        if words.last() == Some(&DECLARATIVE) {
            let mut cursor = 0;
            let RecordSubject::Name(key_words) =
                take_record_subject(&sentence, &mut cursor).ok()?
            else {
                return Some(LineShape::Other);
            };
            if words.get(cursor..)
                == Some(&[DICTIONARY_ENTRY[0], DICTIONARY_ENTRY[1], DECLARATIVE][..])
            {
                return Some(LineShape::Entry(key_spelling(&key_words)?));
            }
        }
        return Some(LineShape::Other);
    }

    if ends_with_predicate(words, &OPERATION_SIGNATURE) {
        let mut cursor = 0;
        let vector = take_vector(words, &mut cursor).ok()?;
        if words.get(cursor) != Some(&INSTRUMENTAL) {
            return Some(LineShape::Other);
        }
        return Some(LineShape::OperationSignature(signature_verb(&vector)?));
    }
    if ends_with_predicate(words, &OPERATION_ARGUMENT)
        || ends_with_predicate(words, &OPERATION_RESULT)
    {
        return Some(LineShape::OperationContinuation);
    }
    if ends_with_predicate(words, &COMPONENT) {
        let mut cursor = 0;
        let vector = take_vector(words, &mut cursor).ok()?;
        if words.get(cursor) == Some(&SOURCE) {
            return Some(LineShape::Component(key_spelling(&vector)?));
        }
    }
    Some(LineShape::Record)
}

fn ends_with_predicate(words: &[u16], predicate: &[u16]) -> bool {
    words.len() > predicate.len()
        && words.last() == Some(&REALIS)
        && words[words.len() - predicate.len() - 1..words.len() - 1] == *predicate
}

fn signature_verb(vector: &[u16]) -> Option<String> {
    let length = usize::from(*vector.first()?);
    if length == 0 {
        return None;
    }
    key_spelling(vector.get(1..1 + length)?)
}

fn operation_file_name(verb: &str) -> String {
    format!(
        "{}.pya",
        verb.split_whitespace().collect::<Vec<_>>().join("_")
    )
}

fn key_spelling(words: &[u16]) -> Option<String> {
    let mut spellings = Vec::with_capacity(words.len());
    for word in words {
        let mut bytes = [0u8; 8];
        let length = pyac_vliw_core::word_code::decode(*word, &mut bytes).ok()?;
        spellings.push(std::str::from_utf8(&bytes[..length]).ok()?.to_owned());
    }
    Some(spellings.join(" "))
}

fn portion_ordinal(name: &str) -> Option<usize> {
    let stem = name.strip_suffix(".pya")?;
    let ordinal = stem.strip_prefix(&format!("{PORTION_STEM}_"))?;
    if ordinal.len() != 2 || !ordinal.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let ordinal = ordinal.parse::<usize>().ok()?;
    (1..=ALPHABETS.len() + 1)
        .contains(&ordinal)
        .then_some(ordinal)
}

fn layer_for_portion(name: &str) -> Option<u16> {
    let ordinal = portion_ordinal(name)?;
    ALPHABETS
        .get(ordinal - 1)
        .map(|(layer, _)| *layer)
        .or(Some(FINAL_LAYER))
}

#[cfg(test)]
mod tests {
    use super::{LineShape, layer_for_portion, layer_of, line_shape, portion_file_name};
    use std::collections::BTreeMap;

    #[test]
    fn alphabets_assign_expected_layers() {
        assert_eq!(layer_of("clac htaf"), 16);
        assert_eq!(layer_of("clac cron"), 19);
        assert_eq!(layer_of("bjak hpi2k"), 32);
        assert_eq!(layer_of("x3"), 33);
        assert_eq!(portion_file_name(16), "tlut_tyas_01.pya");
        assert_eq!(portion_file_name(33), "tlut_tyas_06.pya");
    }

    #[test]
    fn every_committed_entry_matches_its_portion_layer() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("workspace root");
        let directory = root.join("dictionary");
        let Ok(items) = std::fs::read_dir(directory) else {
            return;
        };
        let mut checked = 0usize;
        for item in items.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let Some(assigned) = layer_for_portion(&name) else {
                continue;
            };
            let body = std::fs::read_to_string(item.path()).expect("read glyph portion");
            let mut entries = BTreeMap::<String, u16>::new();
            let mut current = None;
            for line in body.lines() {
                match line_shape(line).expect("each committed glyph line classifies") {
                    LineShape::Entry(key) => {
                        current = Some(key.clone());
                        entries.insert(key.clone(), layer_of(&key));
                        checked += 1;
                    }
                    LineShape::Component(component) => {
                        let owner = current.as_ref().expect("component follows its entry");
                        let layer = entries.get_mut(owner).expect("component follows its entry");
                        *layer = (*layer).max(layer_of(&component));
                    }
                    LineShape::Record => {
                        assert!(current.is_some(), "record follows its entry");
                    }
                    LineShape::OperationSignature(_)
                    | LineShape::OperationContinuation
                    | LineShape::Other => {
                        panic!("unexpected line in vocabulary portion {name}: {line}");
                    }
                }
            }
            for (key, computed) in entries {
                assert_eq!(
                    computed, assigned,
                    "entry {key:?} computes to layer {computed} in {name}, which claims {assigned}"
                );
            }
        }
        assert!(checked > 60_000, "checked only {checked} entries");
    }
}
