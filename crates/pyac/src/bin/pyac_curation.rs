#![allow(non_snake_case)]
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use pyac::dictionary::{
    DictionaryFileReader, DictionaryVolumeEntry, LexicalForm, SourceGloss, SourceLink,
    apportion_dictionary, foregather_parts, orthodoxConforming_linguisticCommunicationProcess_spelling, companion_index_path,
    encode_dictionary_with_index, glyph_informationSource_parser, separatePart_computerFileName,
};
use unicode_normalization::UnicodeNormalization;

use super::{dictionary_path, locale_language, key_spelling};

const MAX_COMPONENT_CANDIDATES: usize = 8;
const MAX_PHRASE_CANDIDATES: usize = 20;

/// Search lexical forms and linked definitions for existing compound parts.
///
/// **search**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover"*.
pub(super) fn locateAttempt(args: &[String]) -> Result<bool, String> {
    if args.len() < 4 || args.get(1).map(String::as_str) != Some("search") || args[2] != "for" {
        return Err("use `pyac dict search for <language> <phrase>`; see `pyac help`".to_owned());
    }

    let path = dictionary_path()?;
    let mut reader = DictionaryFileReader::open_with_index(&path)
        .map_err(|error| format!("cannot open dictionary {}: {error}", path.display()))?;
    let tail = &args[3..];
    let first = tail
        .first()
        .ok_or_else(|| "search needs a phrase".to_owned())?;
    let explicit_language = (tail.len() > 1)
        .then(|| {
            if first == "pyac" {
                Some(first.clone())
            } else {
                reader
                    .metadata()
                    .languages
                    .iter()
                    .find(|language| language.eq_ignore_ascii_case(first))
                    .cloned()
            }
        })
        .flatten();
    let language = explicit_language
        .clone()
        .unwrap_or_else(|| locale_language(&reader.metadata().languages));
    let query = tail[usize::from(explicit_language.is_some())..].join(" ");
    if query.trim().is_empty() {
        return Err("search needs a phrase".to_owned());
    }

    let mut exact = reader
        .lookup_surface(&language, &query)
        .map_err(|error| error.to_string())?;
    addenda_unique(
        &mut exact,
        reader
            .locateAttempt_definition(&language, &query)
            .map_err(|error| error.to_string())?,
    );

    println!("Search: {query} ({language})");
    println!("Phrase matches:");
    print_candidates(&mut reader, &exact, &language, MAX_PHRASE_CANDIDATES)?;

    let components = if language == "pyac" {
        query
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    } else {
        query
            .split(|character: char| !character.is_alphanumeric())
            .filter(|term| term.chars().count() > 1)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let mut any_component_hits = false;
    for component in components {
        let mut candidates = reader
            .lookup_surface(&language, &component)
            .map_err(|error| error.to_string())?;
        addenda_unique(
            &mut candidates,
            reader
                .locateAttempt_definition(&language, &component)
                .map_err(|error| error.to_string())?,
        );
        if candidates.is_empty() {
            continue;
        }
        any_component_hits = true;
        println!("Parts containing `{component}`:");
        print_candidates(
            &mut reader,
            &candidates,
            &language,
            MAX_COMPONENT_CANDIDATES,
        )?;
    }
    if exact.is_empty() && !any_component_hits {
        println!("No surface or definition matches.");
        return Ok(false);
    }
    Ok(true)
}

/// Add a new compound after checking its atoms, source links, and source round trip.
///
/// **union-formed-whole**, Pyac key `hnontcic` (Open English WordNet 2025
/// `n:05878802-n`): *"a whole formed by a union of two or more elements or parts"*.
pub(super) fn add_unionFormedWhole(args: &[String]) -> Result<bool, String> {
    let request = AddCompound::parser(args)?;
    let volume_path = dictionary_path()?;
    let source_dir = volume_path
        .parent()
        .ok_or_else(|| "dictionary volume has no parent directory".to_owned())?;
    let profile_path = source_dir.join("hze2t.pya");
    if !profile_path.is_file() {
        return Err(format!(
            "glyph source is not beside {}",
            volume_path.display()
        ));
    }

    let mut files = read_informationSource_parts(source_dir)?;
    let authored = foregather_parts(&files).map_err(|error| error.to_string())?;
    let mut volume = glyph_informationSource_parser(&authored).map_err(|error| error.to_string())?;
    let (current_bytes, _) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("current glyph source is invalid: {error}"))?;
    let published_bytes = fs::read(&volume_path)
        .map_err(|error| format!("cannot read {}: {error}", volume_path.display()))?;
    let is_lfs_pointer =
        published_bytes.starts_with(b"version https://git-lfs.github.com/spec/v1\n");
    if !is_lfs_pointer && current_bytes != published_bytes {
        return Err(
            "glyph source and compiled volume differ; reconcile them before adding a compound"
                .to_owned(),
        );
    }

    if volume.entries.iter().any(|entry| entry.identifier == request.key) {
        return Err(format!("Pyac key {} already exists", request.spelling));
    }
    for word in &request.key {
        if !volume.entries.iter().any(|entry| entry.identifier == [*word]) {
            let atom = key_spelling(&[*word])?;
            return Err(format!(
                "compound part {atom} has no canonical dictionary entry"
            ));
        }
    }

    for language in request
        .forms
        .iter()
        .map(|form| form.language.as_str())
        .chain(request.glosses.iter().map(|gloss| gloss.language.as_str()))
    {
        if !volume
            .metadata
            .languages
            .iter()
            .any(|candidate| candidate == language)
        {
            return Err(format!(
                "language {language:?} is not enabled in the dictionary"
            ));
        }
    }

    volume.entries.push(DictionaryVolumeEntry {
        identifier: request.key.clone(),
        translation: request.forms,
        unique_translation: Vec::new(),
        word_form: Vec::new(),
        source_links: request.links,
        source_glosses: request.glosses,
        grammatical_form: Vec::new(),
        task_keys: Vec::new(),
        reference: Vec::new(),
        operation_signatures: Vec::new(),
        definition: None,
    });
    let (expected_volume, expected_index) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("compound entry is invalid: {error}"))?;

    let apportioned = apportion_dictionary(&volume).map_err(|error| error.to_string())?;
    files = apportioned.files.into_iter().collect();
    let rebuilt_source = foregather_parts(&files).map_err(|error| error.to_string())?;
    let rebuilt_volume = glyph_informationSource_parser(&rebuilt_source).map_err(|error| error.to_string())?;
    let (compiled_volume, compiled_index) = encode_dictionary_with_index(&rebuilt_volume)
        .map_err(|error| format!("generated glyph source is invalid: {error}"))?;
    if compiled_volume != expected_volume || compiled_index != expected_index {
        return Err("generated glyph source does not reproduce its volume and index".to_owned());
    }

    computerDataRecord_rebuild_informationSource(
        &source_dir.to_path_buf(),
        &volume_path,
        &files,
        &compiled_volume,
        &compiled_index,
    )?;
    let index_path = companion_index_path(&volume_path);

    let prefix: String = request.spelling.chars().take(2).collect();
    println!(
        "Added {} to {} (shard {prefix}); rebuilt {} and {}.",
        request.spelling,
        source_dir
            .join(separatePart_computerFileName(&prefix))
            .display(),
        volume_path.display(),
        index_path.display()
    );
    Ok(true)
}

#[derive(Default)]
struct AddCompound {
    spelling: String,
    key: Vec<u16>,
    forms: Vec<LexicalForm>,
    links: Vec<SourceLink>,
    glosses: Vec<SourceGloss>,
}

impl AddCompound {
    fn parser(args: &[String]) -> Result<Self, String> {
        if args.len() < 9
            || args.get(0).map(String::as_str) != Some("dict")
            || args.get(1).map(String::as_str) != Some("add")
            || args.get(2).map(String::as_str) != Some("compound")
            || args.get(3).map(String::as_str) != Some("from")
            || args.get(4).map(String::as_str) != Some("pyac")
            || args.get(6).map(String::as_str) != Some("as")
        {
            return Err(add_instructionalMessage());
        }

        let atoms = args[5]
            .split_whitespace()
            .filter(|atom| !atom.is_empty())
            .collect::<Vec<_>>();
        if atoms.len() < 2 {
            return Err("a compound key needs at least two Pyac atoms".to_owned());
        }
        let key = atoms
            .iter()
            .map(|atom| {
                pyac_vliw_core::word_code::encode(atom)
                    .map_err(|error| format!("invalid Pyac atom {atom:?}: {error:?}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let spelling = key_spelling(&key)?;
        let mut request = Self {
            spelling,
            key,
            forms: vec![wordForm(&args[7], &args[8])],
            ..Self::default()
        };

        let mut cursor = 9;
        while cursor < args.len() {
            let case = args[cursor].as_str();
            let (width, description) = match case {
                "form" => (2, "form <language> <surface>"),
                "link" => (4, "link <dataset> <release> <identifier> <relation>"),
                "gloss" => (
                    5,
                    "gloss <language> <dataset> <release> <identifier> <text>",
                ),
                _ => {
                    return Err(format!(
                        "unknown add case {case:?}; expected form, link, or gloss"
                    ));
                }
            };
            if cursor + width >= args.len() {
                return Err(format!("incomplete {description}"));
            }
            match case {
                "form" => request
                    .forms
                    .push(wordForm(&args[cursor + 1], &args[cursor + 2])),
                "link" => request.links.push(SourceLink {
                    dataset: args[cursor + 1].clone(),
                    release: args[cursor + 2].clone(),
                    identifier: args[cursor + 3].clone(),
                    relation: args[cursor + 4].clone(),
                }),
                "gloss" => request.glosses.push(SourceGloss {
                    language: args[cursor + 1].clone(),
                    dataset: args[cursor + 2].clone(),
                    release: args[cursor + 3].clone(),
                    identifier: args[cursor + 4].clone(),
                    text: args[cursor + 5].clone(),
                }),
                _ => unreachable!(),
            }
            cursor += width + 1;
        }

        if request.links.is_empty() {
            return Err("add at least one versioned concept link with `link`".to_owned());
        }
        if request.glosses.is_empty() {
            return Err("add at least one source-linked definition with `gloss`".to_owned());
        }
        Ok(request)
    }
}

/// Builds a language-tagged word-form record for a curation request.
fn wordForm(language: &str, surface: &str) -> LexicalForm {
    LexicalForm {
        language: language.to_owned(),
        surface: surface.to_owned(),
        normalized: surface.nfc().collect(),
    }
}

/// Write the regenerated shards, volume and companion index.
///
/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. What is recorded is the
/// **rebuild** of the informationSource, Pyac identifier `htas plit`: *"build
/// again"* — regenerated from the glyph source.
///
/// Only files whose bytes changed are touched, so an unchanged run leaves the tree
/// alone and `git status` stays quiet.
fn computerDataRecord_rebuild_informationSource(
    source_dir: &Path,
    volume_path: &Path,
    files: &BTreeMap<String, String>,
    compiled_volume: &[u8],
    compiled_index: &[u8],
) -> Result<(), String> {
    for (name, body) in files {
        let path = source_dir.join(name);
        let bytes = body.as_bytes();
        if fs::read(&path).ok().as_deref() != Some(bytes) {
            atomic_computerDataRecord(&path, bytes)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
    }
    atomic_computerDataRecord(volume_path, compiled_volume)
        .map_err(|error| format!("cannot write {}: {error}", volume_path.display()))?;
    let index_path = companion_index_path(volume_path);
    atomic_computerDataRecord(&index_path, compiled_index)
        .map_err(|error| format!("cannot write {}: {error}", index_path.display()))?;
    Ok(())
}

/// Link every unlinked content entry to the WordNet sense that fits it best.
///
/// **series-link**, Pyac key `rwoc hl6n`: *"the means of connection between things linked in
/// series"*. The candidate ranking lives in `pyac_linker`; this reads the volume,
/// plans, optionally applies, and reports.
pub(super) fn seriesLink(args: &[String]) -> Result<bool, String> {
    if args.get(2).map(String::as_str) == Some("from")
        && args.get(3).map(String::as_str) == Some("wiktionary")
    {
        return seriesLink_wiktionary(args);
    }

    let mut apply_changes = false;
    let mut only: Option<String> = None;
    let mut graph_directory: Option<PathBuf> = None;
    let mut sumo_path: Option<PathBuf> = None;
    let mut show_unresolved = false;

    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "from" => {
                index += 1;
                if args.get(index).map(String::as_str) != Some("wordnet") {
                    return Err("the `from` case needs `wordnet <directory>`".to_owned());
                }
                index += 1;
                graph_directory =
                    Some(PathBuf::from(args.get(index).ok_or_else(|| {
                        "`from wordnet` needs a data directory".to_owned()
                    })?));
            }
            "for" => {
                index += 1;
                only = Some(
                    args.get(index)
                        .ok_or_else(|| "the `for` case needs an entry spelling".to_owned())?
                        .clone(),
                );
            }
            "with" => {
                index += 1;
                if args.get(index).map(String::as_str) != Some("sumo") {
                    return Err("the `with` case supports `sumo <crosswalk file>`".to_owned());
                }
                index += 1;
                sumo_path =
                    Some(PathBuf::from(args.get(index).ok_or_else(|| {
                        "`with sumo` needs a crosswalk file".to_owned()
                    })?));
            }
            "apply" => apply_changes = true,
            "show" => {
                index += 1;
                if args.get(index).map(String::as_str) != Some("unresolved") {
                    return Err("the `show` case supports `unresolved`".to_owned());
                }
                show_unresolved = true;
            }
            other => {
                return Err(format!(
                    "unknown case {other:?}; use `pyac dict link from wordnet <directory> [with sumo <crosswalk>] [for <spelling>] [apply]`"
                ));
            }
        }
        index += 1;
    }

    let directory = match graph_directory.or_else(super::wordnet::default_fileDirectory) {
        Some(directory) => directory,
        None => {
            return Err("no WordNet JSON directory; use `from wordnet <directory>` or set PYAC_WORDNET_JSON".to_owned());
        }
    };
    let graph =
        super::wordnet::WordNetGraph::open(&directory).map_err(|error| error.to_string())?;
    let sumo = sumo_path
        .as_deref()
        .map(super::sumo::SumoCrosswalk::open)
        .transpose()
        .map_err(|error| error.to_string())?;

    let volume_path = dictionary_path()?;
    let source_dir = volume_path
        .parent()
        .ok_or_else(|| "dictionary volume has no parent directory".to_owned())?
        .to_path_buf();
    if !source_dir.join("hze2t.pya").is_file() {
        return Err(format!(
            "glyph source is not beside {}",
            volume_path.display()
        ));
    }

    let mut files = read_informationSource_parts(&source_dir)?;
    let authored = foregather_parts(&files).map_err(|error| error.to_string())?;
    let mut volume = glyph_informationSource_parser(&authored).map_err(|error| error.to_string())?;
    let (current_bytes, _) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("current glyph source is invalid: {error}"))?;
    let published = fs::read(&volume_path)
        .map_err(|error| format!("cannot read {}: {error}", volume_path.display()))?;
    let is_lfs_pointer = published.starts_with(b"version https://git-lfs.github.com/spec/v1\n");
    if !is_lfs_pointer && current_bytes != published {
        return Err(
            "glyph source and compiled volume differ; reconcile them before linking".to_owned(),
        );
    }

    let report = super::linker::planMaking(&volume, &graph, sumo.as_ref(), key_spelling);
    let mut entries_with_source_gloss = 0usize;
    let mut entries_without_source_gloss = 0usize;
    let mut unpaired_sources = BTreeMap::<String, usize>::new();
    for entry in &volume.entries {
        let mut paired = false;
        for link in &entry.source_links {
            if entry.source_glosses.iter().any(|gloss| {
                gloss.dataset == link.dataset
                    && gloss.release == link.release
                    && gloss.identifier == link.identifier
            }) {
                paired = true;
            } else {
                *unpaired_sources.entry(link.dataset.clone()).or_default() += 1;
            }
        }
        if paired {
            entries_with_source_gloss += 1;
        } else {
            entries_without_source_gloss += 1;
        }
    }

    println!(
        "WordNet: {} synsets, {} lemmas",
        graph.synset_count(),
        graph.subjectHeading_count()
    );
    println!(
        "Entries: {} already had a WordNet link, {} grammar, {} without an English surface, {} with no lemma",
        report.already_linked, report.grammar_skipped, report.no_surface, report.no_lemma
    );
    println!(
        "WordNet matches: {}, unresolved: {}, already claimed by another entry: {}",
        report.linked_count(),
        report.unresolved.len(),
        report.claimed_elsewhere.len()
    );
    if let Some(sumo) = &sumo {
        println!(
            "Unique SUMO crosswalk: {} lemma forms; {} WordNet matches recovered through it.",
            sumo.subjectHeading_count(),
            report.sumo_matches
        );
    }
    println!(
        "Source coverage: {} entries have a paired gloss; {} do not. Unpaired citations by dataset: {}",
        entries_with_source_gloss,
        entries_without_source_gloss,
        unpaired_sources
            .iter()
            .map(|(dataset, count)| format!("{dataset} {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if show_unresolved {
        for spelling in &report.unresolved {
            println!("  unresolved: {spelling}");
        }
    }

    let show: Vec<&super::linker::Decision> = match &only {
        None => report.applied.iter().collect(),
        Some(spelling) => report
            .applied
            .iter()
            .filter(|decision| &decision.spelling == spelling)
            .collect(),
    };
    for decision in &show {
        let Some(best) = decision.chosen() else {
            continue;
        };
        let runner_up = decision
            .candidates
            .get(1)
            .map_or(0, |candidate| candidate.known_ancestors);
        println!(
            "  {} -> {} (known ancestors {}, fit {}‰, next {}){}  {}",
            decision.spelling,
            best.identifier,
            best.known_ancestors,
            best.specificity(),
            runner_up,
            if best.via_sumo_crosswalk {
                " [SUMO crosswalk]"
            } else {
                ""
            },
            best.definition.as_deref().unwrap_or("")
        );
        if best.known_ancestors > 0 {
            let anchors: Vec<&str> = best.anchors.iter().take(4).map(String::as_str).collect();
            println!("      known ancestors: {}", anchors.join(", "));
        }
    }

    if only.is_some() && show.is_empty() {
        return Err(format!(
            "{:?} is not in the linkable set; it may already have a paired gloss, be a grammar atom, or have no matching lemma",
            only.unwrap_or_default()
        ));
    }

    let accepted = match &only {
        None => super::linker::chosen_keys(&report),
        Some(spelling) => report
            .applied
            .iter()
            .filter(|decision| &decision.spelling == spelling)
            .filter(|decision| decision.chosen().is_some())
            .map(|decision| decision.key.clone())
            .collect(),
    };

    if !apply_changes {
        let mut preview = volume.clone();
        let changes = super::linker::attaching(&mut preview, &report, &accepted, &graph);
        println!(
            "Preview: {} source links and {} source glosses would be added. Nothing written; add `apply` to save.",
            changes.links, changes.glosses
        );
        return Ok(true);
    }

    let applied = super::linker::attaching(&mut volume, &report, &accepted, &graph);
    if applied.links == 0 && applied.glosses == 0 {
        println!("No source links or glosses need adding.");
        return Ok(true);
    }

    let (expected_volume, expected_index) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("linked volume is invalid: {error}"))?;
    let apportioned = apportion_dictionary(&volume).map_err(|error| error.to_string())?;
    files = apportioned.files.into_iter().collect();
    let rebuilt_source = foregather_parts(&files).map_err(|error| error.to_string())?;
    let rebuilt_volume = glyph_informationSource_parser(&rebuilt_source).map_err(|error| error.to_string())?;
    let (compiled_volume, compiled_index) = encode_dictionary_with_index(&rebuilt_volume)
        .map_err(|error| format!("generated glyph source is invalid: {error}"))?;
    if compiled_volume != expected_volume || compiled_index != expected_index {
        return Err("generated glyph source does not reproduce its volume and index".to_owned());
    }

    computerDataRecord_rebuild_informationSource(
        &source_dir,
        &volume_path,
        &files,
        &compiled_volume,
        &compiled_index,
    )?;

    println!(
        "Added {} source links and {} source glosses; rebuilt {} and {}.",
        applied.links,
        applied.glosses,
        volume_path.display(),
        companion_index_path(&volume_path).display()
    );
    Ok(true)
}

/// Remove one cited source link, and the gloss that came with it, from an entry.
///
/// **delete**, Pyac key `dlas` (`pyash dict from pyac dlas`): *"cut or eliminate"*.
///
/// The inverse of `seriesLink`. A citation and its gloss are one fact recorded twice — the
/// link names the external sense, the gloss carries its text — so removing only one
/// leaves an entry that cites a sense with no gloss, or glosses a sense it no longer
/// cites. Both go.
///
/// The spelling resolves through [`orthodoxConforming_linguisticCommunicationProcess_spelling`], the same lowering a
/// lookup uses, so an entry can be named by any accepted spelling: joined or spaced,
/// Pyac glyphs or IPA.
pub(super) fn dataDeletion(args: &[String]) -> Result<bool, String> {
    let mut apply_changes = false;
    let mut spelling: Option<String> = None;
    let mut dataset: Option<String> = None;
    let mut identifier: Option<String> = None;

    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "for" => {
                index += 1;
                spelling = Some(
                    args.get(index)
                        .ok_or_else(|| "the `for` case needs an entry spelling".to_owned())?
                        .clone(),
                );
            }
            "from" => {
                index += 1;
                dataset = Some(
                    args.get(index)
                        .ok_or_else(|| "the `from` case needs a dataset name".to_owned())?
                        .to_ascii_lowercase(),
                );
            }
            "source" => {
                index += 1;
                identifier = Some(
                    args.get(index)
                        .ok_or_else(|| "the `source` case needs an identifier".to_owned())?
                        .clone(),
                );
            }
            "apply" => apply_changes = true,
            other => {
                return Err(format!(
                    "unknown case {other:?}; use `pyac dict unlink for <spelling> from <dataset> source <identifier> [apply]`"
                ));
            }
        }
        index += 1;
    }

    let spelling = spelling.ok_or_else(|| {
        "use `pyac dict unlink for <spelling> from <dataset> source <identifier> [apply]`"
            .to_owned()
    })?;
    let dataset = dataset.ok_or_else(|| "the `from` case needs a dataset name".to_owned())?;
    let identifier =
        identifier.ok_or_else(|| "the `source` case needs an identifier".to_owned())?;

    let volume_path = dictionary_path()?;
    let source_dir = volume_path
        .parent()
        .ok_or_else(|| "dictionary volume has no parent directory".to_owned())?
        .to_path_buf();
    if !source_dir.join("hze2t.pya").is_file() {
        return Err(format!(
            "glyph source is not beside {}",
            volume_path.display()
        ));
    }

    let mut files = read_informationSource_parts(&source_dir)?;
    let authored = foregather_parts(&files).map_err(|error| error.to_string())?;
    let mut volume = glyph_informationSource_parser(&authored).map_err(|error| error.to_string())?;
    let (current_bytes, _) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("current glyph source is invalid: {error}"))?;
    let published = fs::read(&volume_path)
        .map_err(|error| format!("cannot read {}: {error}", volume_path.display()))?;
    let is_lfs_pointer = published.starts_with(b"version https://git-lfs.github.com/spec/v1\n");
    if !is_lfs_pointer && current_bytes != published {
        return Err(
            "glyph source and compiled volume differ; reconcile them before unlinking".to_owned(),
        );
    }

    // The spelling lowers to canonical Pyac, then to the entry key it names.
    let key = {
        let canonical = orthodoxConforming_linguisticCommunicationProcess_spelling(&spelling)
            .ok_or_else(|| format!("{spelling:?} is not a Pyac spelling"))?;
        canonical
            .split(' ')
            .map(pyac_vliw_core::word_code::encode)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("{spelling:?} is not a Pyac spelling: {error:?}"))?
    };

    let Some(entry) = volume.entries.iter_mut().find(|entry| entry.identifier == key) else {
        return Err(format!("{} is not a dictionary entry", spelling));
    };

    let before_links = entry.source_links.len();
    let before_glosses = entry.source_glosses.len();
    entry.source_links.retain(|link| {
        !(link.dataset.eq_ignore_ascii_case(&dataset) && link.identifier == identifier)
    });
    entry.source_glosses.retain(|gloss| {
        !(gloss.dataset.eq_ignore_ascii_case(&dataset) && gloss.identifier == identifier)
    });
    let removed_links = before_links - entry.source_links.len();
    let removed_glosses = before_glosses - entry.source_glosses.len();

    if removed_links == 0 && removed_glosses == 0 {
        return Err(format!(
            "{spelling} carries no {dataset} citation {identifier}"
        ));
    }

    println!(
        "{spelling}: {identifier} -> removed {removed_links} link(s) and {removed_glosses} gloss(es)"
    );

    if !apply_changes {
        println!("Preview only; add `apply` to save.");
        return Ok(true);
    }

    let (expected_volume, expected_index) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("edited volume is invalid: {error}"))?;
    let apportioned = apportion_dictionary(&volume).map_err(|error| error.to_string())?;
    files = apportioned.files.into_iter().collect();
    let rebuilt_source = foregather_parts(&files).map_err(|error| error.to_string())?;
    let rebuilt_volume = glyph_informationSource_parser(&rebuilt_source).map_err(|error| error.to_string())?;
    let (compiled_volume, compiled_index) = encode_dictionary_with_index(&rebuilt_volume)
        .map_err(|error| format!("generated glyph source is invalid: {error}"))?;
    if compiled_volume != expected_volume || compiled_index != expected_index {
        return Err("generated glyph source does not reproduce its volume and index".to_owned());
    }

    computerDataRecord_rebuild_informationSource(
        &source_dir,
        &volume_path,
        &files,
        &compiled_volume,
        &compiled_index,
    )?;
    println!(
        "Rebuilt {} and {}.",
        volume_path.display(),
        companion_index_path(&volume_path).display()
    );
    Ok(true)
}

/// Attach a named external sense, with its gloss, to an existing entry.
///
/// **cite**, Pyac key `rwoc hl6n` — the same **link** verb the source records use.
/// Where `link` infers the best sense and `unlink` removes one, `cite` writes an
/// explicitly chosen sense. It exists because the inference can be wrong: `hwit`
/// ("return") has the American-football return among its candidate senses, and the
/// ancestry score prefers it, so the only way to record the general sense is to name
/// it.
///
/// The gloss is the sense's own WordNet definition, the same text `link` writes, so a
/// cited entry is indistinguishable from an inferred one.
pub(super) fn cite(args: &[String]) -> Result<bool, String> {
    let mut apply_changes = false;
    let mut spelling: Option<String> = None;
    let mut graph_directory: Option<PathBuf> = None;
    let mut dataset: Option<String> = None;
    let mut identifier: Option<String> = None;

    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "for" => {
                index += 1;
                spelling = Some(
                    args.get(index)
                        .ok_or_else(|| "the `for` case needs an entry spelling".to_owned())?
                        .clone(),
                );
            }
            "from" => {
                index += 1;
                match args.get(index).map(String::as_str) {
                    Some("wordnet") => {
                        index += 1;
                        dataset = Some("wordnet".to_owned());
                        graph_directory =
                            Some(PathBuf::from(args.get(index).ok_or_else(|| {
                                "`from wordnet` needs a data directory".to_owned()
                            })?));
                    }
                    Some(other) => {
                        return Err(format!(
                            "the `from` case supports `wordnet <directory>`, not {other:?}"
                        ));
                    }
                    None => return Err("the `from` case needs a dataset".to_owned()),
                }
            }
            "source" => {
                index += 1;
                identifier = Some(
                    args.get(index)
                        .ok_or_else(|| "the `source` case needs an identifier".to_owned())?
                        .clone(),
                );
            }
            "apply" => apply_changes = true,
            other => {
                return Err(format!(
                    "unknown case {other:?}; use `pyac dict cite for <spelling> from wordnet <directory> source <identifier> [apply]`"
                ));
            }
        }
        index += 1;
    }

    let spelling = spelling.ok_or_else(|| {
        "use `pyac dict cite for <spelling> from wordnet <directory> source <identifier> [apply]`"
            .to_owned()
    })?;
    let dataset = dataset.ok_or_else(|| "the `from` case needs a dataset".to_owned())?;
    let identifier =
        identifier.ok_or_else(|| "the `source` case needs an identifier".to_owned())?;

    let directory = match graph_directory.or_else(super::wordnet::default_fileDirectory) {
        Some(directory) => directory,
        None => {
            return Err(
                "no WordNet JSON directory; use `from wordnet <directory>` or set PYAC_WORDNET_JSON"
                    .to_owned(),
            );
        }
    };
    let graph =
        super::wordnet::WordNetGraph::open(&directory).map_err(|error| error.to_string())?;
    let synset = graph
        .synset(&identifier)
        .ok_or_else(|| format!("{identifier} is not a synset in {}", directory.display()))?;
    let citation = synset.citation.clone();
    let definition = synset
        .definition
        .clone()
        .ok_or_else(|| format!("{identifier} has no definition to cite"))?;

    let volume_path = dictionary_path()?;
    let source_dir = volume_path
        .parent()
        .ok_or_else(|| "dictionary volume has no parent directory".to_owned())?
        .to_path_buf();
    if !source_dir.join("hze2t.pya").is_file() {
        return Err(format!(
            "glyph source is not beside {}",
            volume_path.display()
        ));
    }

    let mut files = read_informationSource_parts(&source_dir)?;
    let authored = foregather_parts(&files).map_err(|error| error.to_string())?;
    let mut volume = glyph_informationSource_parser(&authored).map_err(|error| error.to_string())?;
    let (current_bytes, _) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("current glyph source is invalid: {error}"))?;
    let published = fs::read(&volume_path)
        .map_err(|error| format!("cannot read {}: {error}", volume_path.display()))?;
    let is_lfs_pointer = published.starts_with(b"version https://git-lfs.github.com/spec/v1\n");
    if !is_lfs_pointer && current_bytes != published {
        return Err(
            "glyph source and compiled volume differ; reconcile them before citing".to_owned(),
        );
    }

    let key = {
        let canonical = orthodoxConforming_linguisticCommunicationProcess_spelling(&spelling)
            .ok_or_else(|| format!("{spelling:?} is not a Pyac spelling"))?;
        canonical
            .split(' ')
            .map(pyac_vliw_core::word_code::encode)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("{spelling:?} is not a Pyac spelling: {error:?}"))?
    };

    let Some(entry) = volume.entries.iter_mut().find(|entry| entry.identifier == key) else {
        return Err(format!("{} is not a dictionary entry", spelling));
    };

    if entry
        .source_links
        .iter()
        .any(|link| link.dataset.eq_ignore_ascii_case(&dataset) && link.identifier == citation)
    {
        println!("{spelling} already cites {citation}; nothing to do.");
        return Ok(true);
    }

    println!("{spelling}: cite {citation} — {definition}");
    entry.source_links.push(SourceLink {
        dataset: dataset.clone(),
        release: "Open English WordNet 2025".to_owned(),
        identifier: citation.clone(),
        relation: "exact-sense".to_owned(),
    });
    entry.source_glosses.push(SourceGloss {
        language: "en".to_owned(),
        text: definition,
        dataset,
        release: "Open English WordNet 2025".to_owned(),
        identifier: citation,
    });

    if !apply_changes {
        println!("Preview only; add `apply` to save.");
        return Ok(true);
    }

    let (expected_volume, expected_index) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("edited volume is invalid: {error}"))?;
    let apportioned = apportion_dictionary(&volume).map_err(|error| error.to_string())?;
    files = apportioned.files.into_iter().collect();
    let rebuilt_source = foregather_parts(&files).map_err(|error| error.to_string())?;
    let rebuilt_volume = glyph_informationSource_parser(&rebuilt_source).map_err(|error| error.to_string())?;
    let (compiled_volume, compiled_index) = encode_dictionary_with_index(&rebuilt_volume)
        .map_err(|error| format!("generated glyph source is invalid: {error}"))?;
    if compiled_volume != expected_volume || compiled_index != expected_index {
        return Err("generated glyph source does not reproduce its volume and index".to_owned());
    }

    computerDataRecord_rebuild_informationSource(
        &source_dir,
        &volume_path,
        &files,
        &compiled_volume,
        &compiled_index,
    )?;
    println!(
        "Rebuilt {} and {}.",
        volume_path.display(),
        companion_index_path(&volume_path).display()
    );
    Ok(true)
}

fn seriesLink_wiktionary(args: &[String]) -> Result<bool, String> {
    let mut apply_changes = false;
    let mut only: Option<String> = None;
    let mut index = 4;
    while index < args.len() {
        match args[index].as_str() {
            "for" => {
                index += 1;
                only = Some(
                    args.get(index)
                        .ok_or_else(|| "the `for` case needs an entry spelling".to_owned())?
                        .clone(),
                );
            }
            "apply" => apply_changes = true,
            other => {
                return Err(format!(
                    "unknown case {other:?}; use `pyac dict link from wiktionary [for <spelling>] [apply]`"
                ));
            }
        }
        index += 1;
    }

    let volume_path = dictionary_path()?;
    let source_dir = volume_path
        .parent()
        .ok_or_else(|| "dictionary volume has no parent directory".to_owned())?
        .to_path_buf();
    if !source_dir.join("hze2t.pya").is_file() {
        return Err(format!(
            "glyph source is not beside {}",
            volume_path.display()
        ));
    }
    let mut files = read_informationSource_parts(&source_dir)?;
    let authored = foregather_parts(&files).map_err(|error| error.to_string())?;
    let mut volume = glyph_informationSource_parser(&authored).map_err(|error| error.to_string())?;
    let (current_bytes, _) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("current glyph source is invalid: {error}"))?;
    let published = fs::read(&volume_path)
        .map_err(|error| format!("cannot read {}: {error}", volume_path.display()))?;
    let is_lfs_pointer = published.starts_with(b"version https://git-lfs.github.com/spec/v1\n");
    if !is_lfs_pointer && current_bytes != published {
        return Err(
            "glyph source and compiled volume differ; reconcile them before linking".to_owned(),
        );
    }

    let report = super::wiktionary::planMaking(&volume, key_spelling, only.as_deref())?;
    println!(
        "Wiktionary {}: {} articles with English definitions; {} entries had no article; {} had no English form.",
        "en_all_nopic_2026-08",
        report.candidates.len(),
        report.without_article,
        report.without_english_form
    );
    let show: Vec<&super::wiktionary::Candidate> = match &only {
        None => report.candidates.iter().take(20).collect(),
        Some(spelling) => report
            .candidates
            .iter()
            .filter(|candidate| &candidate.spelling == spelling)
            .collect(),
    };
    for candidate in &show {
        println!(
            "  {} -> {}  {}",
            candidate.spelling,
            candidate.identifier,
            candidate.glosses.join(" | ")
        );
    }
    if only.is_some() && show.is_empty() {
        return Err(format!(
            "{:?} has no Wiktionary article with an English definition",
            only.unwrap_or_default()
        ));
    }

    let accepted = match &only {
        None => super::wiktionary::chosen_keys(&report),
        Some(spelling) => report
            .candidates
            .iter()
            .filter(|candidate| &candidate.spelling == spelling)
            .map(|candidate| candidate.key.clone())
            .collect(),
    };
    if !apply_changes {
        let mut preview = volume.clone();
        let changes = super::wiktionary::attaching(&mut preview, &report, &accepted);
        println!(
            "Preview: {} source links and {} source glosses would be added. Nothing written; add `apply` to save.",
            changes.links, changes.glosses
        );
        return Ok(true);
    }

    let changes = super::wiktionary::attaching(&mut volume, &report, &accepted);
    if changes.links == 0 && changes.glosses == 0 {
        println!("No Wiktionary source links or glosses need adding.");
        return Ok(true);
    }
    let (expected_volume, expected_index) = encode_dictionary_with_index(&volume)
        .map_err(|error| format!("linked volume is invalid: {error}"))?;
    let apportioned = apportion_dictionary(&volume).map_err(|error| error.to_string())?;
    files = apportioned.files.into_iter().collect();
    let rebuilt_source = foregather_parts(&files).map_err(|error| error.to_string())?;
    let rebuilt_volume = glyph_informationSource_parser(&rebuilt_source).map_err(|error| error.to_string())?;
    let (compiled_volume, compiled_index) = encode_dictionary_with_index(&rebuilt_volume)
        .map_err(|error| format!("generated glyph source is invalid: {error}"))?;
    if compiled_volume != expected_volume || compiled_index != expected_index {
        return Err("generated glyph source does not reproduce its volume and index".to_owned());
    }
    computerDataRecord_rebuild_informationSource(
        &source_dir,
        &volume_path,
        &files,
        &compiled_volume,
        &compiled_index,
    )?;
    println!(
        "Added {} Wiktionary source links and {} source glosses; rebuilt {} and {}.",
        changes.links,
        changes.glosses,
        volume_path.display(),
        companion_index_path(&volume_path).display()
    );
    Ok(true)
}

/// **instructional-message**, Pyac key `drut nyac` (Open English WordNet 2025
/// `n:06799486-n`): *"a message describing how something is to be done"*. The
/// usage text for `dict add compound`, returned when its arguments are malformed.
fn add_instructionalMessage() -> String {
    "use `pyac dict add compound from pyac \"<atom atom>\" as <language> \"<surface>\" link <dataset> \"<release>\" <identifier> <relation> gloss <language> <dataset> \"<release>\" <identifier> \"<exact source gloss>\"`; repeat `form`, `link`, and `gloss` cases as needed".to_owned()
}

fn read_informationSource_parts(directory: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut files = BTreeMap::new();
    for item in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let item = item.map_err(|error| error.to_string())?;
        if !item
            .file_type()
            .map_err(|error| error.to_string())?
            .is_file()
        {
            continue;
        }
        let Some(name) = item.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.ends_with(".pya") && !name.ends_with(".en.pya") {
            files.insert(
                name,
                fs::read_to_string(item.path()).map_err(|error| error.to_string())?,
            );
        }
    }
    Ok(files)
}

/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Writes `bytes` to `path`
/// through a temporary file and a rename.
fn atomic_computerDataRecord(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temporary = path.to_path_buf();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("pyac");
    temporary.set_extension(format!("{extension}.tmp-{}", std::process::id()));
    let result = (|| {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn addenda_unique(into: &mut Vec<u32>, extra: Vec<u32>) {
    let mut seen = into.iter().copied().collect::<HashSet<_>>();
    into.extend(extra.into_iter().filter(|offset| seen.insert(*offset)));
}

fn print_candidates(
    reader: &mut DictionaryFileReader<fs::File>,
    offsets: &[u32],
    language: &str,
    limit: usize,
) -> Result<(), String> {
    if offsets.is_empty() {
        println!("  (no matches)");
        return Ok(());
    }
    for offset in offsets.iter().take(limit) {
        let key = reader
            .orthodoxConforming_key_at_computerAddress(*offset)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "search result has no Pyac key".to_owned())?;
        let spelling = key_spelling(&key)?;
        let entry = reader
            .dictionaryEntry_data_for_key(&key)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "search result has no entry data".to_owned())?;
        let mut seen_forms = HashSet::new();
        let forms = entry
            .translation
            .iter()
            .filter(|form| form.language == language)
            .filter_map(|form| {
                seen_forms
                    .insert(form.surface.as_str())
                    .then_some(form.surface.as_str())
            })
            .collect::<Vec<_>>();
        println!(
            "  {spelling}: {}",
            if forms.is_empty() {
                "(no forms in this language)".to_owned()
            } else {
                forms.join(", ")
            }
        );
        let mut seen_glosses = HashSet::new();
        for gloss in entry
            .source_glosses
            .iter()
            .filter(|gloss| gloss.language == "en")
        {
            if seen_glosses.insert((
                gloss.dataset.as_str(),
                gloss.identifier.as_str(),
                gloss.text.as_str(),
            )) {
                let source = match gloss.dataset.to_ascii_lowercase().as_str() {
                    "wordnet" => "WordNet",
                    "wiktionary" => "Wiktionary",
                    _ => &gloss.dataset,
                };
                println!("    {source} {}: {}", gloss.identifier, gloss.text);
            }
        }
    }
    if offsets.len() > limit {
        println!("  … {} more candidates", offsets.len() - limit);
    }
    Ok(())
}
