//! Read the Open English WordNet JSON install into the two maps a link pass needs.
//!
//! This is a **curation input**, not part of the volume format. It reads an external
//! dataset from disk and must never be called by the dictionary reader or writer:
//! the volume is the source of truth, and this file only proposes what to add to it.
//!
//! Two indexes are built:
//!
//! - **lemma index** (`entries-<letter>.json`): a written form to its candidate
//!   synsets. This is the lookup a link pass starts from.
//! - **synset index** (`noun.*.json` and the other part-of-speech files): a synset
//!   id to its `hypernym` list, which is the graph a candidate is scored against.
//!
//! Nothing here interprets the relations. It reads them.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// One WordNet synset, reduced to what a link pass uses.
#[derive(Debug, Clone)]
pub struct Synset {
    /// The synset id as WordNet's JSON keys it, e.g. `06646237-n`.
    pub id: String,
    /// The id in the volume's spelling, e.g. `n:06646237-n`.
    ///
    /// The one-letter prefix is the part of speech (`n`oun, `v`erb, `a`djective
    /// head, `s`atellite adjective, `r` adverb), and it is **not** interchangeable:
    /// the volume cites all five. It comes from the part-of-speech file the synset
    /// was found in, not from a guess.
    pub citation: String,
    /// The first definition sentence, used for display only.
    pub definition: Option<String>,
    /// Direct hypernyms, in WordNet's bare id spelling.
    pub hypernyms: Vec<String>,
}

/// A WordNet install: lemmas to synsets, and synsets to their relations.
pub struct WordNetGraph {
    /// Written form (lowercased) to the synsets that list it.
    lemmas: BTreeMap<String, Vec<String>>,
    /// Synset id to its record, including the prefixed hypernym list.
    synsets: BTreeMap<String, Synset>,
}

/// Why a WordNet install could not be read.
#[derive(Debug)]
pub enum WordNetError {
    /// A directory or file could not be read.
    Io(String),
    /// A file is not the JSON this reader expects.
    Json(String),
    /// The directory holds no `entries-*.json`.
    NoLemmaIndex(String),
}

impl std::fmt::Display for WordNetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(reason) => write!(formatter, "cannot read WordNet: {reason}"),
            Self::Json(reason) => write!(formatter, "WordNet is not the expected JSON: {reason}"),
            Self::NoLemmaIndex(directory) => write!(
                formatter,
                "no entries-*.json in {directory}; point the reader at the open-english-wordnet JSON directory"
            ),
        }
    }
}

impl std::error::Error for WordNetError {}

impl WordNetGraph {
    /// Read every lemma and synset file in `directory`.
    pub fn open(directory: &Path) -> Result<Self, WordNetError> {
        let mut lemmas = BTreeMap::new();
        let mut synsets = BTreeMap::new();
        let mut saw_lemma_index = false;

        let entries = fs::read_dir(directory)
            .map_err(|error| WordNetError::Io(format!("{}: {error}", directory.display())))?;

        for entry in entries {
            let path = entry
                .map_err(|error| WordNetError::Io(error.to_string()))?
                .path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !name.ends_with(".json") {
                continue;
            }
            if name.starts_with("entries-") {
                saw_lemma_index = true;
                read_subjectHeading_computerFile(&path, &mut lemmas)?;
            } else if is_formClass_computerFile(name).is_some() {
                read_synset_computerFile(&path, &mut synsets)?;
            }
        }

        if !saw_lemma_index {
            return Err(WordNetError::NoLemmaIndex(directory.display().to_string()));
        }

        Ok(Self { lemmas, synsets })
    }

    /// Every synset that lists `surface` as a written form.
    ///
    /// WordNet writes a multi-word lemma with a space or a hyphen, while the
    /// dictionary stores one with an underscore, so both are tried. The lookup is
    /// case-insensitive: WordNet keeps proper nouns capitalised.
    pub fn synset_for_surface(&self, surface: &str) -> Vec<&Synset> {
        let mut found: Vec<&Synset> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for candidate in lookup_spelling(surface) {
            let Some(ids) = self.lemmas.get(&candidate) else {
                continue;
            };
            for id in ids {
                if !seen.insert(id.clone()) {
                    continue;
                }
                if let Some(synset) = self.synsets.get(id) {
                    found.push(synset);
                }
            }
        }
        found
    }

    /// The synset record for an id written as the volume stores it.
    ///
    /// The volume cites `n:06646237-n`; WordNet's JSON keys on `06646237-n`. Both
    /// spellings resolve so a caller never has to know which side it holds.
    pub fn synset(&self, identifier: &str) -> Option<&Synset> {
        self.synsets
            .get(identifier)
            .or_else(|| self.synsets.get(strip_prefix(identifier)))
    }

    /// Whether a synset id names a concept the graph knows.
    pub fn contains(&self, identifier: &str) -> bool {
        self.synset(identifier).is_some()
    }

    /// How many synsets the install holds, for a diagnostic line.
    pub fn synset_count(&self) -> usize {
        self.synsets.len()
    }

    /// **subject-heading**, Pyac key `hti7c hnim` (Open English WordNet 2025
    /// `n:06356061-n`): *"the heading that indicates the subject of an annotation
    /// or a literary composition or a dictionary entry"*. How many written forms
    /// (lemmas) the install holds, for a diagnostic line.
    pub fn subjectHeading_count(&self) -> usize {
        self.lemmas.len()
    }
}

/// The spellings to try for one dictionary surface, in priority order.
fn lookup_spelling(surface: &str) -> Vec<String> {
    let mut forms = Vec::with_capacity(4);
    let mut push = |form: String| {
        if !forms.contains(&form) {
            forms.push(form);
        }
    };
    push(surface.to_lowercase());
    push(surface.replace('_', " ").to_lowercase());
    push(surface.replace('_', "-").to_lowercase());
    forms
}

/// Drop a leading `n:`, `v:`, `a:`, `r:`, `s:` so a volume citation matches a JSON key.
fn strip_prefix(identifier: &str) -> &str {
    match identifier.len() > 2 && identifier.as_bytes()[1] == b':' {
        true => &identifier[2..],
        false => identifier,
    }
}

/// **computer-file**, Pyac identifier `kyut hfas` (Open English WordNet 2025
/// `n:06521201-n`): *"(computer science) a file maintained in computer-readable
/// form"*. **form-class**, Pyac key `hfam tsuk` (Open English WordNet 2025
/// `n:06328457-n`): *"one of the traditional categories of words intended to
/// reflect their functions in a grammatical context"*. Returns the
/// part-of-speech letter when `name` is a WordNet part-of-speech data file's
/// name (`noun.`/`verb.`/`adj.`/`adv.` prefix).
fn is_formClass_computerFile(name: &str) -> Option<char> {
    let prefix = ["noun.", "verb.", "adj.", "adv."]
        .iter()
        .find(|prefix| name.starts_with(**prefix))?;
    Some(match *prefix {
        "noun." => 'n',
        "verb." => 'v',
        "adj." => 'a',
        "adv." => 'r',
        _ => return None,
    })
}

/// **computer-file**, Pyac identifier `kyut hfas` (Open English WordNet 2025
/// `n:06521201-n`): *"(computer science) a file maintained in computer-readable
/// form"*. Reads one WordNet subject-heading data file into the lemma map.
/// Shape: `{"<lemma>": {"<pos>": {"sense": [{"id": ..., "synset": "<id>"}...]}}}`.
fn read_subjectHeading_computerFile(
    path: &Path,
    lemmas: &mut BTreeMap<String, Vec<String>>,
) -> Result<(), WordNetError> {
    let text = fs::read_to_string(path)
        .map_err(|error| WordNetError::Io(format!("{}: {error}", path.display())))?;
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| WordNetError::Json(format!("{}: {error}", path.display())))?;
    let Some(by_lemma) = parsed.as_object() else {
        return Err(WordNetError::Json(format!(
            "{}: expected an object at the top level",
            path.display()
        )));
    };
    for (lemma, parts) in by_lemma {
        let Some(parts) = parts.as_object() else {
            continue;
        };
        for senses in parts.values() {
            let Some(list) = senses.get("sense").and_then(|value| value.as_array()) else {
                continue;
            };
            for sense in list {
                let Some(synset) = sense.get("synset").and_then(|value| value.as_str()) else {
                    continue;
                };
                let candidates = lemmas.entry(lemma.to_lowercase()).or_default();
                if !candidates.iter().any(|existing| existing == synset) {
                    candidates.push(synset.to_owned());
                }
            }
        }
    }
    Ok(())
}

/// `{"<synset id>": {"definition": [...], "hypernym": [...], ...}}`
///
/// The citation prefix comes from the synset id's own suffix (`01316379-n` → `n:`),
/// not from the file it was read in. Both `a`djective heads and `s`atellite
/// adjectives live in `adj.*.json`, so the file cannot tell them apart, while the
/// volume cites them differently and the suffix does.
fn read_synset_computerFile(
    path: &Path,
    synsets: &mut BTreeMap<String, Synset>,
) -> Result<(), WordNetError> {
    let text = fs::read_to_string(path)
        .map_err(|error| WordNetError::Io(format!("{}: {error}", path.display())))?;
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| WordNetError::Json(format!("{}: {error}", path.display())))?;
    let Some(by_id) = parsed.as_object() else {
        return Err(WordNetError::Json(format!(
            "{}: expected an object at the top level",
            path.display()
        )));
    };
    for (id, record) in by_id {
        let Some(record) = record.as_object() else {
            continue;
        };
        let definition = record
            .get("definition")
            .and_then(|value| value.as_array())
            .and_then(|list| list.first())
            .and_then(|value| value.as_str())
            .map(str::to_owned);
        let hypernyms = record
            .get("hypernym")
            .and_then(|value| value.as_array())
            .map(|list| {
                list.iter()
                    .filter_map(|value| value.as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        synsets.insert(
            id.clone(),
            Synset {
                citation: cite(id),
                id: id.clone(),
                definition,
                hypernyms,
            },
        );
    }
    Ok(())
}

/// The volume's spelling of a synset id: `01316379-n` becomes `n:01316379-n`.
///
/// The suffix after the last `-` is the part of speech, and it is the only
/// authoritative source for the prefix — `adj.*.json` holds both `-a` and `-s`.
fn cite(id: &str) -> String {
    match id.rsplit_once('-') {
        Some((_, part_of_speech)) if part_of_speech.len() == 1 => {
            format!("{part_of_speech}:{id}")
        }
        _ => id.to_owned(),
    }
}

/// Optional caller-selected location for the WordNet JSON dataset — a
/// **file-directory**, Pyac identifier `hfas dlet`: *"(computer science) a
/// listing of the files stored in memory (usually on a hard disk)"*.
pub fn default_fileDirectory() -> Option<std::path::PathBuf> {
    let candidate = std::path::PathBuf::from(std::env::var_os("PYAC_WORDNET_JSON")?);
    candidate.is_dir().then_some(candidate)
}
