//! Read the committed SUMO-to-WordNet crosswalk as curation evidence.
//!
//! The file is data input only. A record is used only when its crosswalk status is
//! `unique` and it names one Open English WordNet 2025 synset. Its lemma strings can
//! then recover an exact WordNet citation and the corresponding WordNet gloss.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Default)]
pub struct SumoCrosswalk {
    lemmas: BTreeMap<String, Vec<String>>,
}

#[derive(Debug)]
pub enum SumoError {
    Io(String),
    InvalidRecord { line: usize, detail: String },
}

impl std::fmt::Display for SumoError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "cannot read SUMO crosswalk: {error}"),
            Self::InvalidRecord { line, detail } => {
                write!(
                    formatter,
                    "invalid SUMO crosswalk record on line {line}: {detail}"
                )
            }
        }
    }
}

impl SumoCrosswalk {
    pub fn open(path: &Path) -> Result<Self, SumoError> {
        let text = fs::read_to_string(path)
            .map_err(|error| SumoError::Io(format!("{}: {error}", path.display())))?;
        let mut index = BTreeMap::<String, BTreeSet<String>>::new();
        for (line_number, line) in text.lines().enumerate() {
            if !line.contains("crosswalkStatus") {
                continue;
            }
            let record = note_json(line).map_err(|detail| SumoError::InvalidRecord {
                line: line_number + 1,
                detail,
            })?;
            if record
                .get("crosswalkStatus")
                .and_then(serde_json::Value::as_str)
                != Some("unique")
            {
                continue;
            }
            let targets = record
                .get("openEnglishWordNetIds")
                .and_then(serde_json::Value::as_array)
                .filter(|targets| targets.len() == 1)
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>();
            if targets.len() != 1 {
                continue;
            }
            for field in ["lemmas", "aliases"] {
                let Some(lemmas) = record.get(field).and_then(serde_json::Value::as_array) else {
                    continue;
                };
                for lemma in lemmas.iter().filter_map(serde_json::Value::as_str) {
                    for form in lookup_wordForm(lemma) {
                        index.entry(form).or_default().insert(targets[0].to_owned());
                    }
                }
            }
        }
        Ok(Self {
            lemmas: index
                .into_iter()
                .map(|(lemma, targets)| (lemma, targets.into_iter().collect()))
                .collect(),
        })
    }

    pub fn synset_for_surface(&self, surface: &str) -> Vec<&str> {
        let mut found = BTreeSet::new();
        for form in lookup_wordForm(surface) {
            if let Some(targets) = self.lemmas.get(&form) {
                found.extend(targets.iter().map(String::as_str));
            }
        }
        found.into_iter().collect()
    }

    /// **subject-heading**, Pyac key `hti7c hnim` (Open English WordNet 2025
    /// `n:06356061-n`): *"the heading that indicates the subject of an annotation
    /// or a literary composition or a dictionary entry"*. How many written forms
    /// (lemmas) the install holds, for a diagnostic line.
    pub fn subjectHeading_count(&self) -> usize {
        self.lemmas.len()
    }
}

fn note_json(line: &str) -> Result<serde_json::Value, String> {
    let marker = " ob text ";
    let start = line
        .find(marker)
        .map(|offset| offset + marker.len())
        .ok_or_else(|| "missing `ob text` field".to_owned())?;
    let bytes = line.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return Err("record payload is not a quoted string".to_owned());
    }
    let mut escaped = false;
    let mut end = None;
    for (offset, byte) in bytes.iter().enumerate().skip(start + 1) {
        if escaped {
            escaped = false;
        } else if *byte == b'\\' {
            escaped = true;
        } else if *byte == b'"' {
            end = Some(offset);
            break;
        }
    }
    let end = end.ok_or_else(|| "unterminated record payload".to_owned())?;
    let payload: String = serde_json::from_str(&line[start..=end])
        .map_err(|error| format!("invalid escaped payload: {error}"))?;
    serde_json::from_str(&payload).map_err(|error| format!("invalid JSON payload: {error}"))
}

/// **word-form**, Pyac key `tlat hfam` (Open English WordNet 2025
/// `n:06301417-n`): *"the phonological or orthographic sound or appearance of a
/// word that can be used to describe or identify something"*. The word forms of
/// a surface: its lowercase, space-separated, and hyphen-separated spellings,
/// tried in turn to match a SUMO lemma or a query surface.
fn lookup_wordForm(surface: &str) -> Vec<String> {
    let mut forms = Vec::with_capacity(3);
    for form in [
        surface.to_lowercase(),
        surface.replace('_', " ").to_lowercase(),
        surface.replace('_', "-").to_lowercase(),
    ] {
        if !forms.contains(&form) {
            forms.push(form);
        }
    }
    forms
}
