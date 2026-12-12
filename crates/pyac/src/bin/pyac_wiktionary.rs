//! Add article citations and definitions from the configured Wiktionary ZIM mirror.
//!
//! A **link**, Pyac key `rwoc hl6n` (`pyash dict from pyac rwoc hl6n`), cites the
//! article. A **concept-sense**, Pyac key `kfen pcat` (`pyash dict from pyac kfen
//! pcat`), stores the first English definition from each part of speech. This is an
//! additive curation input; it never removes or rewrites an existing citation.

use std::process::Command;
use std::thread;

use pyac::dictionary::{DictionaryVolume, DictionaryVolumeEntry, SourceGloss, SourceLink};

const DATASET: &str = "wiktionary";
const RELEASE: &str = "en_all_nopic_2026-08";
const DEFAULT_BASE: &str = "https://zim.zvorygin.ca/content/wiktionary_en_all_nopic_2026-08/";
const WORKERS: usize = 12;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub key: Vec<u16>,
    pub spelling: String,
    pub identifier: String,
    pub release: String,
    pub glosses: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub candidates: Vec<Candidate>,
    pub without_article: usize,
    pub without_english_form: usize,
}

#[derive(Debug, Default)]
pub struct Applied {
    pub links: usize,
    pub glosses: usize,
}

#[derive(Debug, Clone)]
struct Work {
    key: Vec<u16>,
    spelling: String,
    surfaces: Vec<String>,
    existing: Option<(String, String)>,
}

/// **plan-making**, Pyac key `hrom syet` (Open English WordNet 2025
/// `v:00706456-v`): *"make plans for something"*. Plan a Wiktionary link or
/// missing gloss for every dictionary entry.
pub fn planMaking(
    volume: &DictionaryVolume,
    spelling_of: impl Fn(&[u16]) -> Result<String, String>,
    only: Option<&str>,
) -> Result<Report, String> {
    let mut report = Report::default();
    let mut work = Vec::new();
    for entry in &volume.entries {
        let spelling = spelling_of(&entry.identifier).map_err(|error| error.to_string())?;
        if only.is_some_and(|only| only != spelling) {
            continue;
        }
        let existing = entry
            .source_links
            .iter()
            .find(|link| link.dataset.eq_ignore_ascii_case(DATASET))
            .map(|link| (link.release.clone(), link.identifier.clone()));
        if existing.is_none() && paired_translation(entry) {
            continue;
        }
        let surfaces: Vec<String> = entry
            .translation
            .iter()
            .filter(|form| form.language.eq_ignore_ascii_case("en"))
            .map(|form| form.surface.clone())
            .collect();
        if surfaces.is_empty() && existing.is_none() {
            report.without_english_form += 1;
            continue;
        }
        work.push(Work {
            key: entry.identifier.clone(),
            spelling,
            surfaces,
            existing,
        });
    }

    if work.is_empty() {
        return Ok(report);
    }
    let chunk_size = work.len().div_ceil(WORKERS);
    let chunks: Vec<&[Work]> = work.chunks(chunk_size).collect();
    let results = thread::scope(|scope| {
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|item| goAndFetch(item))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .map_err(|_| "Wiktionary worker stopped unexpectedly".to_owned())
            })
            .collect::<Result<Vec<_>, _>>()
    })?;

    for result in results.into_iter().flatten() {
        match result {
            Some(candidate) => report.candidates.push(candidate),
            None => report.without_article += 1,
        }
    }
    report
        .candidates
        .sort_by(|left, right| left.spelling.cmp(&right.spelling));
    Ok(report)
}

/// **go-and-fetch**, Pyac identifier `hwit tlak` (Open English WordNet 2025
/// `v:01435927-v`): *"go or come after and bring or take back"*. Retrieves the
/// Wiktionary article for one work item and returns it as a candidate carrying
/// the article's English glosses.
fn goAndFetch(work: &Work) -> Option<Candidate> {
    if let Some((release, identifier)) = &work.existing {
        let html = get_article(identifier)?;
        let glosses = first_englishLanguage_glosses(&html);
        if glosses.is_empty() {
            return None;
        }
        return Some(Candidate {
            key: work.key.clone(),
            spelling: work.spelling.clone(),
            identifier: identifier.clone(),
            release: release.clone(),
            glosses,
        });
    }

    for surface in &work.surfaces {
        for identifier in article_identifiers(surface) {
            let capitalized = capitalize_first(&identifier);
            let ids = if capitalized == identifier {
                vec![identifier.clone()]
            } else {
                vec![identifier.clone(), capitalized]
            };
            for page_id in ids {
                let Some(html) = get_article(&page_id) else {
                    continue;
                };
                let glosses = first_englishLanguage_glosses(&html);
                if glosses.is_empty() {
                    continue;
                }
                return Some(Candidate {
                    key: work.key.clone(),
                    spelling: work.spelling.clone(),
                    identifier: page_id,
                    release: RELEASE.to_owned(),
                    glosses,
                });
            }
        }
    }
    None
}

fn get_article(identifier: &str) -> Option<String> {
    let url = format!("{DEFAULT_BASE}{}", encode_path_segment(identifier));
    let output = Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--max-time",
            "15",
            "--user-agent",
            "pyac-dictionary/0.1",
            &url,
        ])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn first_englishLanguage_glosses(html: &str) -> Vec<String> {
    let Some(english) = html.find("<h2 id=\"English\">") else {
        return Vec::new();
    };
    let end = html[english + 1..]
        .find("<h2 ")
        .map_or(html.len(), |offset| english + 1 + offset);
    let section = &html[english..end];
    let mut glosses = Vec::new();
    for part_of_speech in [
        "Noun",
        "Verb",
        "Adjective",
        "Adverb",
        "Pronoun",
        "Preposition",
        "Interjection",
        "Proper noun",
        "Determiner",
        "Conjunction",
        "Numeral",
        "Symbol",
        "Prefix",
        "Suffix",
    ] {
        let heading = format!("id=\"{part_of_speech}\"");
        let Some(position) = section.find(&heading) else {
            continue;
        };
        let tail = &section[position + heading.len()..];
        let next_heading = tail.find("<h3 ").unwrap_or(tail.len());
        let part = &tail[..next_heading];
        let Some(list) = part.find("<ol") else {
            continue;
        };
        let mut item = &part[list..];
        for _ in 0..16 {
            let Some(item_start) = item.find("<li") else {
                break;
            };
            let Some(open_end) = item[item_start..]
                .find('>')
                .map(|offset| offset + item_start + 1)
            else {
                break;
            };
            let body = &item[open_end..];
            let Some(item_end) = body.find("</li>") else {
                break;
            };
            let full_item = &body[..item_end];
            let mut definition = full_item;
            for marker in [
                "<ol",
                "<ul",
                "<dl",
                "<blockquote",
                "<div class=\"citation-whole\"",
                "<span class=\"defdate\"",
                "<sup",
            ] {
                if let Some(end) = definition.find(marker) {
                    definition = &definition[..end];
                }
            }
            let gloss = strip_list_number(&strip_html(definition));
            if !gloss.is_empty() && !gloss.chars().all(|c| c.is_ascii_digit() || c == '.') {
                if !glosses.contains(&gloss) {
                    glosses.push(gloss);
                }
                break;
            }
            item = &body[item_end + "</li>".len()..];
        }
    }
    glosses
}

fn strip_html(fragment: &str) -> String {
    let mut text = String::with_capacity(fragment.len());
    let mut in_tag = false;
    let mut entity = String::new();
    for character in fragment.chars() {
        if in_tag {
            if character == '>' {
                in_tag = false;
                text.push(' ');
            }
        } else if character == '<' {
            in_tag = true;
        } else if character == '&' {
            entity.clear();
            entity.push(character);
        } else if !entity.is_empty() {
            if character == ';' {
                if let Some(decoded) = decode_entity(&entity) {
                    text.push(decoded);
                } else {
                    text.push_str(&entity);
                    text.push(';');
                }
                entity.clear();
            } else if entity.len() < 16 && (character.is_ascii_alphanumeric() || character == '#') {
                entity.push(character);
            } else {
                text.push(' ');
                entity.clear();
                text.push(character);
            }
        } else {
            text.push(character);
        }
    }
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    normalized
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace(" ;", ";")
        .replace(" :", ":")
}

fn decode_entity(entity: &str) -> Option<char> {
    match entity {
        "&amp" => Some('&'),
        "&lt" => Some('<'),
        "&gt" => Some('>'),
        "&quot" => Some('"'),
        "&apos" | "&#39" => Some('\''),
        "&rsquo" | "&lsquo" => Some('’'),
        "&rdquo" | "&ldquo" => Some('”'),
        "&bull" => Some('•'),
        "&nbsp" => Some(' '),
        "&ndash" => Some('–'),
        "&mdash" => Some('—'),
        "&hellip" => Some('…'),
        _ if entity.starts_with("&#x") => u32::from_str_radix(&entity[3..], 16)
            .ok()
            .and_then(char::from_u32),
        _ if entity.starts_with("&#") => entity[2..].parse::<u32>().ok().and_then(char::from_u32),
        _ => None,
    }
}

fn strip_list_number(text: &str) -> String {
    if let Some((prefix, rest)) = text.split_once(". ") {
        if !prefix.is_empty() && prefix.chars().all(|character| character.is_ascii_digit()) {
            return rest.trim().to_owned();
        }
    }
    text.trim().to_owned()
}

fn article_identifiers(surface: &str) -> Vec<String> {
    let surface = surface.strip_suffix('_').unwrap_or(surface);
    let mut identifiers = Vec::new();
    for identifier in [
        surface.split_whitespace().collect::<Vec<_>>().join("_"),
        surface.replace('-', "_"),
        surface.replace('_', "-"),
    ] {
        if !identifiers.contains(&identifier) {
            identifiers.push(identifier);
        }
    }
    identifiers
}

fn capitalize_first(identifier: &str) -> String {
    let mut chars = identifier.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn paired_translation(entry: &DictionaryVolumeEntry) -> bool {
    entry.source_links.iter().any(|link| {
        entry.source_glosses.iter().any(|gloss| {
            gloss.dataset == link.dataset
                && gloss.release == link.release
                && gloss.identifier == link.identifier
        })
    })
}

/// **attaching**, Pyac key `vlan` (Open English WordNet 2025
/// `v:01299048-v`): *"cause to be attached"*. Attaches the accepted
/// Wiktionary candidate's source link and glosses to each matching entry.
pub fn attaching(
    volume: &mut DictionaryVolume,
    report: &Report,
    accepted: &std::collections::BTreeSet<Vec<u16>>,
) -> Applied {
    let candidates: std::collections::BTreeMap<&[u16], &Candidate> = report
        .candidates
        .iter()
        .filter(|candidate| accepted.contains(&candidate.key))
        .map(|candidate| (candidate.key.as_slice(), candidate))
        .collect();
    let mut applied = Applied::default();
    for entry in &mut volume.entries {
        let Some(candidate) = candidates.get(entry.identifier.as_slice()) else {
            continue;
        };
        let identity_links: Vec<String> = entry
            .source_links
            .iter()
            .filter(|link| {
                link.dataset == DATASET
                    && link.release == candidate.release
                    && link.identifier == candidate.identifier
            })
            .map(|link| link.dataset.clone())
            .collect();
        if identity_links.len() > 1 {
            continue;
        }
        if identity_links.is_empty() {
            entry.source_links.push(SourceLink {
                dataset: DATASET.to_owned(),
                release: candidate.release.clone(),
                identifier: candidate.identifier.clone(),
                relation: "exact-term".to_owned(),
            });
            applied.links += 1;
        }
        for text in &candidate.glosses {
            if entry.source_glosses.iter().any(|gloss| {
                gloss.dataset == DATASET
                    && gloss.release == candidate.release
                    && gloss.identifier == candidate.identifier
                    && gloss.text == *text
            }) {
                continue;
            }
            entry.source_glosses.push(SourceGloss {
                language: "en".to_owned(),
                text: text.clone(),
                dataset: DATASET.to_owned(),
                release: candidate.release.clone(),
                identifier: candidate.identifier.clone(),
            });
            applied.glosses += 1;
        }
    }
    applied
}

pub fn chosen_keys(report: &Report) -> std::collections::BTreeSet<Vec<u16>> {
    report
        .candidates
        .iter()
        .map(|candidate| candidate.key.clone())
        .collect()
}
