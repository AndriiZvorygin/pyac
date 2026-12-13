//! Fill mirrored grammar-word roots from the committed dictionary source.
//!
//! A **grammar atom** is identified by the dictionary convention in
//! `pyac_linker::is_grammar`: an English surface ending in `_`. Its lexical
//! **word form** uses `tlat hfam`; the lexical root mirrors it with
//! `hgaf hfam`. Root matching uses an exact English surface after removing one
//! grammar suffix, then resolves homonyms by the shortest Pyac key. The small
//! override table records cases where the source glosses select a different
//! or multiple roots.
//!
//! Usage:
//! ```text
//! cargo run --release -p pyac --example link_grammar_roots -- audit dictionary
//! cargo run --release -p pyac --example link_grammar_roots -- apply dictionary /tmp/grammar-linked
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const ROOT_OVERRIDES: &[(&str, &[&str])] = &[
    ("xliim", &["lwam lyat"]),
    ("fi", &["hwit", "pcin hwit"]),
    ("jo", &["cyuc"]),
    ("wii", &["hjiik"]),
    ("pcih", &["swit"]),
    ("brih", &["hbis"]),
    ("kxah", &["rwait"]),
    ("tluh", &["hdun hfam"]),
    ("sruh", &["hsoit"]),
    ("cweh", &["hmen", "myain"]),
    ("kceh", &["pcac"]),
    ("treh", &["bvis", "cyic"]),
    ("tfoh", &["hdos hmop"]),
    ("croh", &["hcuc"]),
    ("kxoh", &["kyom"]),
    ("byaun", &["clan", "xlaun"]),
    ("bwih", &["hsium hmas"]),
    ("pyah", &["pyan"]),
    ("kcuh", &["kcut nyim"]),
    ("xei", &["pfus"]),
    ("dzeh", &["bwit hkuc"]),
    ("kwuh", &["ksan hteut"]),
    ("pwuh", &["nwun"]),
    ("fyuh", &["klok hxit"]),
    ("kfuh", &["rwoc rwuc"]),
    ("jlah", &["hsuk"]),
    ("pwoh", &["kwek"]),
    ("fwuh", &["syat"]),
    ("srah", &["twik"]),
    ("pweh", &["hcos"]),
    ("dwoh", &["dlain gjat"]),
    ("bweh", &["myoc hdun"]),
];

struct LinkPlan {
    grammar_key: Vec<u16>,
    root_keys: Vec<Vec<u16>>,
}

fn source_files(directory: &Path) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let mut files = BTreeMap::new();
    for item in fs::read_dir(directory)? {
        let item = item?;
        if !item.file_type()?.is_file() {
            continue;
        }
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| std::io::Error::other("dictionary source filenames must be UTF-8"))?;
        if name.ends_with(".en.pya") {
            return Err(format!("English-form source is out of scope: {name}").into());
        }
        if name.ends_with(".pya") {
            files.insert(name, fs::read_to_string(item.path())?);
        }
    }
    Ok(files)
}

fn spell(key: &[u16]) -> String {
    key.iter()
        .map(|word| {
            let mut buffer = [0; 8];
            let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut buffer)
                .expect("dictionary keys must decode");
            String::from_utf8(buffer[..length].to_vec()).expect("Pyac spelling is UTF-8")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn encode_key(spelling: &str) -> Result<Vec<u16>, pyac_vliw_core::word_code::WordError> {
    spelling
        .split_whitespace()
        .map(pyac_vliw_core::word_code::encode)
        .collect()
}

fn normalized_surface(surface: &str) -> String {
    surface
        .trim()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn grammar_surfaces(entry: &pyac::dictionary::DictionaryVolumeEntry) -> Vec<&str> {
    entry
        .translation
        .iter()
        .filter(|form| form.language == "en" && form.surface.ends_with('_'))
        .map(|form| form.surface.as_str())
        .collect()
}

fn candidate_roots(
    volume: &pyac::dictionary::DictionaryVolume,
    grammar_index: usize,
    grammar_surface: &str,
) -> Vec<Vec<u16>> {
    let stem = grammar_surface
        .strip_suffix('_')
        .expect("grammar surfaces end with `_`");
    let nested_marker = stem.ends_with('_');
    let mut candidates = BTreeSet::new();
    for (index, entry) in volume.entries.iter().enumerate() {
        if index == grammar_index {
            continue;
        }
        let matched = entry.translation.iter().any(|form| {
            if form.language != "en" {
                return false;
            }
            if nested_marker {
                form.surface.eq_ignore_ascii_case(stem)
            } else {
                !form.surface.ends_with('_')
                    && normalized_surface(&form.surface) == normalized_surface(stem)
            }
        });
        if matched {
            candidates.insert(entry.identifier.clone());
        }
    }
    let Some(shortest) = candidates.iter().map(Vec::len).min() else {
        return Vec::new();
    };
    candidates
        .into_iter()
        .filter(|key| key.len() == shortest)
        .collect()
}

fn override_roots(grammar_key: &[u16]) -> Option<Vec<Vec<u16>>> {
    ROOT_OVERRIDES.iter().find_map(|(grammar, roots)| {
        (encode_key(grammar).ok()?.as_slice() == grammar_key).then(|| {
            roots
                .iter()
                .map(|root| encode_key(root).expect("valid root override"))
                .collect()
        })
    })
}

fn plan_links(
    volume: &pyac::dictionary::DictionaryVolume,
) -> Result<(Vec<LinkPlan>, usize, Vec<String>), Box<dyn std::error::Error>> {
    let mut plans = Vec::new();
    let mut already_linked = 0;
    let mut unresolved = Vec::new();
    for (index, grammar) in volume.entries.iter().enumerate() {
        let surfaces = grammar_surfaces(grammar);
        if surfaces.is_empty() {
            continue;
        }
        if grammar.identifier.len() != 1 {
            return Err(format!("grammar atom {:?} is not a single Pyac word", grammar.identifier).into());
        }
        if !grammar.word_form.is_empty() {
            already_linked += 1;
            continue;
        }

        let mut roots = BTreeSet::new();
        let mut ambiguous = Vec::new();
        for surface in &surfaces {
            let candidates = candidate_roots(volume, index, surface);
            match candidates.as_slice() {
                [root] => {
                    roots.insert(root.clone());
                }
                [] => ambiguous.push(format!("{surface}: no exact root")),
                _ => ambiguous.push(format!(
                    "{surface}: ambiguous shortest roots {:?}",
                    candidates.iter().map(|key| spell(key)).collect::<Vec<_>>()
                )),
            }
        }
        if !ambiguous.is_empty() {
            if let Some(overrides) = override_roots(&grammar.identifier) {
                roots.extend(overrides);
            } else {
                unresolved.push(format!("{}: {}", spell(&grammar.identifier), ambiguous.join("; ")));
                continue;
            }
        }
        if roots.is_empty() {
            unresolved.push(format!("{}: no root selected", spell(&grammar.identifier)));
            continue;
        }
        plans.push(LinkPlan {
            grammar_key: grammar.identifier.clone(),
            root_keys: roots.into_iter().collect(),
        });
    }
    Ok((plans, already_linked, unresolved))
}

fn apply_links(
    volume: &mut pyac::dictionary::DictionaryVolume,
    plans: &[LinkPlan],
) -> Result<(), Box<dyn std::error::Error>> {
    for plan in plans {
        let grammar_word = plan.grammar_key[0];
        for root_key in &plan.root_keys {
            let grammar = volume
                .entries
                .iter_mut()
                .find(|entry| entry.identifier == plan.grammar_key)
                .expect("planned grammar key remains present");
            if !grammar.word_form.contains(root_key) {
                grammar.word_form.push(root_key.clone());
            }
            let root = volume
                .entries
                .iter_mut()
                .find(|entry| entry.identifier == *root_key)
                .unwrap_or_else(|| {
                    panic!(
                        "selected root {} for {} is missing",
                        spell(root_key),
                        spell(&plan.grammar_key)
                    )
                });
            if !root.grammatical_form.contains(&grammar_word) {
                root.grammatical_form.push(grammar_word);
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mode = args.next().unwrap_or_default();
    let source_dir = PathBuf::from(args.next().unwrap_or_else(|| "dictionary".into()));
    let output_dir = args.next().map(PathBuf::from);
    let files = source_files(&source_dir)?;
    let source = pyac::dictionary::foregather_parts(&files)?;
    let mut volume = pyac::dictionary::glyph_informationSource_parser(&source)?;
    let (plans, already_linked, unresolved) = plan_links(&volume)?;
    let planned_pairs = plans.iter().map(|plan| plan.root_keys.len()).sum::<usize>();
    println!(
        "grammarEntries={} alreadyLinked={} plannedEntries={} plannedPairs={} unresolved={}",
        volume
            .entries
            .iter()
            .filter(|entry| !grammar_surfaces(entry).is_empty())
            .count(),
        already_linked,
        plans.len(),
        planned_pairs,
        unresolved.len()
    );
    for item in &unresolved {
        println!("unresolved: {item}");
    }
    match mode.as_str() {
        "audit" => return Ok(()),
        "apply" => {}
        _ => {
            return Err(
                "usage: link_grammar_roots audit <source-dir> | apply <source-dir> <output-dir>"
                    .into(),
            );
        }
    }
    if !unresolved.is_empty() {
        return Err("unresolved grammar atoms remain; source was not written".into());
    }
    let output_dir = output_dir.ok_or("apply requires an output directory")?;
    apply_links(&mut volume, &plans)?;
    let bytes = pyac::dictionary::encode_dictionary(&volume)?;
    let decoded = pyac::dictionary::read_dictionary(std::io::Cursor::new(bytes))?;
    let parts = pyac::dictionary::apportion_dictionary(&decoded)?;
    fs::create_dir_all(&output_dir)?;
    for (name, body) in parts.files {
        fs::write(output_dir.join(name), body)?;
    }
    println!("wrote source parts to {}", output_dir.display());
    Ok(())
}
