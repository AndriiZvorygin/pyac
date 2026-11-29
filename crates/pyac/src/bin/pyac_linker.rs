//! Assign each unlinked dictionary entry the WordNet sense it best fits.
//!
//! **link**, Pyac key `rwoc hl6n` (`pyash dict from pyac rwoc hl6n`): *"the means of
//! connection between things linked in series"* — the same verb the source records
//! already use.
//!
//! # Why not "the most general sense"
//!
//! The senses of a word are siblings, not a chain: both senses of `health` sit under
//! `state`, and neither is the other's hypernym. Ranking by depth would either never
//! separate them or separate them arbitrarily.
//!
//! # What is scored instead
//!
//! **How many of a candidate's ancestors are already words.** Each candidate synset
//! has its hypernyms walked transitively; the score is the size of that ancestor set
//! intersected with the synsets the dictionary already cites. A sense whose ancestry
//! runs through `state`, `act` or `thing` — concepts the vocabulary has — beats one
//! that hangs off a branch it has no words for. The measure is mechanical, stable
//! across runs, and prefers the sense that fits the vocabulary as built.
//!
//! A candidate scoring zero is never applied: a guess with no support is exactly what
//! auto-application must not write into the source of truth.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pyac::dictionary::{DictionaryVolume, DictionaryVolumeEntry, SourceLink};

use super::wordnet::WordNetGraph;

/// How far up a hypernym chain a candidate's ancestry is walked.
const MAX_ANCESTOR_DEPTH: usize = 12;
/// How many synsets one candidate's ancestry may visit before it is treated as broad.
const MAX_ANCESTOR_VISITS: usize = 512;
/// The release string every applied link cites.
const RELEASE: &str = "Open English WordNet 2025";

/// A candidate sense and why it scored what it did.
#[derive(Debug, Clone)]
pub struct Candidate {
    /// The synset id in the volume's spelling, e.g. `n:06646237-n`.
    pub identifier: String,
    /// The first definition line, for a reviewer to read.
    pub definition: Option<String>,
    /// How many of the candidate's ancestors the dictionary already cites.
    pub known_ancestors: usize,
    /// How many ancestors the candidate has in total, whose count is the denominator
    /// of the specificity ratio. Reported so a reviewer can see that a score of 8 out
    /// of 9 is a far tighter fit than 8 out of 60.
    pub total_ancestors: usize,
    /// The ancestor ids that carried the score, sorted, for a reviewer to check.
    pub anchors: Vec<String>,
    /// How many of the entry's languages map to this synset.
    pub language_agreement: usize,
}

impl Candidate {
    /// The share of the candidate's ancestry the dictionary can already name, in
    /// permille so the comparison stays in integers.
    ///
    /// Every noun descends from `entity` and `abstraction`, and both are words, so a
    /// raw count gives every candidate the same two points of noise. Dividing by the
    /// candidate's own ancestry removes that: 8 known of 9 says the sense sits
    /// almost entirely inside named concepts, while 8 of 60 says it is adrift.
    pub fn specificity(&self) -> usize {
        match self.total_ancestors {
            0 => 0,
            total => self.known_ancestors * 1000 / total,
        }
    }
}

/// One entry's decision, keyed by the entry it belongs to.
#[derive(Debug)]
pub struct Decision {
    /// The entry's key, so an accepted row maps back to exactly one entry.
    pub key: Vec<u16>,
    /// The entry's Pyac spelling, for display.
    pub spelling: String,
    /// Every candidate, best first.
    pub candidates: Vec<Candidate>,
}

impl Decision {
    /// The candidate that would be applied, if any.
    ///
    /// The ancestor score exists to **choose between** senses, not to veto. When a
    /// surface resolves to exactly one synset there is nothing to choose, so a zero
    /// score carries no information and must not block the link — `endothermic` and
    /// `hallucinogenic` each have a single sense, and refusing them because the
    /// adjective relation graph is empty would be the tool inventing an ambiguity.
    ///
    /// With more than one candidate the score is required to be positive: an
    /// unsupported pick among several is exactly the guess auto-application must not
    /// write into the source of truth.
    pub fn chosen(&self) -> Option<&Candidate> {
        let best = self.candidates.first()?;
        match self.candidates.len() {
            1 => Some(best),
            _ => (best.known_ancestors > 0).then_some(best),
        }
    }
}

/// What a link pass found, for the caller to report.
#[derive(Debug, Default)]
pub struct LinkReport {
    /// Entries that already carried a WordNet link, and were skipped.
    pub already_linked: usize,
    /// Grammar entries — a surface ending in `_` — skipped by decision.
    pub grammar_skipped: usize,
    /// Entries with no lexical form to look up.
    pub no_surface: usize,
    /// Entries whose surfaces resolve to no WordNet lemma.
    pub no_lemma: usize,
    /// Entries where every candidate scored zero, so nothing was applied.
    pub unresolved: Vec<String>,
    /// The decisions with at least one supported candidate.
    pub applied: Vec<Decision>,
}

impl LinkReport {
    /// How many entries this pass would link.
    pub fn linked_count(&self) -> usize {
        self.applied
            .iter()
            .filter(|decision| decision.chosen().is_some())
            .count()
    }
}

/// Whether an entry is a grammar atom rather than a content word.
///
/// A grammar atom carries a surface ending in `_` (`hello_`, `habitual_aspect_`).
/// WordNet has no lemma for those, and the trailing underscore is the record that the
/// word is grammar, so no sense may be assigned to it automatically.
pub fn is_grammar(entry: &DictionaryVolumeEntry) -> bool {
    entry
        .lexical_forms
        .iter()
        .any(|form| form.surface.ends_with('_'))
}

/// Whether an entry already cites WordNet.
pub fn has_wordnet_link(entry: &DictionaryVolumeEntry) -> bool {
    entry
        .source_links
        .iter()
        .any(|link| link.dataset.eq_ignore_ascii_case("wordnet"))
}

/// The surfaces to look up, preferring English, then any other language.
///
/// English WordNet can only resolve English forms, so another language is tried only
/// when the entry has no English one — it will usually miss, and that miss is
/// reported rather than guessed around.
fn lookup_surfaces(entry: &DictionaryVolumeEntry) -> Vec<String> {
    let english: Vec<String> = entry
        .lexical_forms
        .iter()
        .filter(|form| form.language.eq_ignore_ascii_case("en"))
        .map(|form| form.surface.clone())
        .collect();
    if !english.is_empty() {
        return english;
    }
    entry
        .lexical_forms
        .iter()
        .map(|form| form.surface.clone())
        .collect()
}

/// Walk a synset's hypernyms transitively.
///
/// Breadth-first, so a nearer ancestor is reached before a farther one, and bounded on
/// both depth and total visits: a very general synset has an enormous ancestry, and
/// walking it whole would let one candidate dominate on volume alone.
fn ancestors(graph: &WordNetGraph, identifier: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    queue.push_back((identifier.to_owned(), 0));
    let mut visits = 0usize;

    while let Some((current, depth)) = queue.pop_front() {
        if depth >= MAX_ANCESTOR_DEPTH || visits >= MAX_ANCESTOR_VISITS {
            break;
        }
        visits += 1;
        let Some(synset) = graph.synset(&current) else {
            continue;
        };
        for hypernym in &synset.hypernyms {
            if !found.insert(hypernym.clone()) {
                continue;
            }
            if !graph.contains(hypernym) {
                continue;
            }
            queue.push_back((hypernym.clone(), depth + 1));
        }
    }
    found
}

/// Score every candidate sense for one entry.
///
/// Returns `None` when no surface resolves to a lemma at all.
fn score_entry(
    graph: &WordNetGraph,
    entry: &DictionaryVolumeEntry,
    known: &BTreeSet<String>,
    spelling: &str,
) -> Option<Decision> {
    if lookup_surfaces(entry).is_empty() {
        return None;
    }

    let mut identifiers: BTreeSet<String> = BTreeSet::new();
    let mut agreement: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut resolved_any = false;

    for form in &entry.lexical_forms {
        let hits = graph.synsets_for_surface(&form.surface);
        if hits.is_empty() {
            continue;
        }
        resolved_any = true;
        for synset in hits {
            identifiers.insert(synset.id.clone());
            agreement
                .entry(synset.id.clone())
                .or_default()
                .insert(form.language.clone());
        }
    }

    if !resolved_any {
        return None;
    }

    let mut candidates: Vec<Candidate> = identifiers
        .into_iter()
        .map(|id| {
            let reachable = ancestors(graph, &id);
            let anchors: Vec<String> = reachable
                .iter()
                .filter(|ancestor| known.contains(*ancestor))
                .cloned()
                .collect();
            let synset = graph.synset(&id);
            Candidate {
                definition: synset.and_then(|synset| synset.definition.clone()),
                known_ancestors: anchors.len(),
                total_ancestors: reachable.len(),
                anchors,
                language_agreement: agreement.get(&id).map_or(0, BTreeSet::len),
                identifier: synset
                    .map(|synset| synset.citation.clone())
                    .unwrap_or_else(|| id.clone()),
            }
        })
        .collect();

    // Best score first, then the tighter fit, then the sense the most languages agree
    // on, then the id, so the order is total and two runs on the same input agree.
    candidates.sort_by(|left, right| {
        right
            .known_ancestors
            .cmp(&left.known_ancestors)
            .then(right.specificity().cmp(&left.specificity()))
            .then(right.language_agreement.cmp(&left.language_agreement))
            .then(left.identifier.cmp(&right.identifier))
    });

    Some(Decision {
        key: entry.key.clone(),
        spelling: spelling.to_owned(),
        candidates,
    })
}

/// The synsets the dictionary already cites, in WordNet's own id spelling.
///
/// A snapshot taken before any decision, so applying one link cannot change the score
/// of the next. Without it the result would depend on entry order.
///
/// The volume spells an id `n:06646237-n` and WordNet's JSON keys on `06646237-n`, so
/// the citation is stripped to the bare id here. Comparing the two spellings directly
/// matches nothing and every candidate scores zero, which reads as "no evidence"
/// rather than as the bug it is.
fn known_synsets(volume: &DictionaryVolume) -> BTreeSet<String> {
    let mut known = BTreeSet::new();
    for entry in &volume.entries {
        for link in &entry.source_links {
            if link.dataset.eq_ignore_ascii_case("wordnet") {
                known.insert(bare_synset_id(&link.identifier).to_owned());
            }
        }
    }
    known
}

/// Drop a leading `n:`, `v:`, `a:`, `r:` or `s:` from a synset id.
fn bare_synset_id(identifier: &str) -> &str {
    match identifier.len() > 2 && identifier.as_bytes()[1] == b':' {
        true => &identifier[2..],
        false => identifier,
    }
}

/// Plan a link for every unlinked entry. Applies nothing.
pub fn plan(
    volume: &DictionaryVolume,
    graph: &WordNetGraph,
    spelling_of: impl Fn(&[u16]) -> Result<String, String>,
) -> LinkReport {
    let known = known_synsets(volume);
    let mut report = LinkReport::default();

    for entry in &volume.entries {
        if has_wordnet_link(entry) {
            report.already_linked += 1;
            continue;
        }
        if is_grammar(entry) {
            report.grammar_skipped += 1;
            continue;
        }
        if lookup_surfaces(entry).is_empty() {
            report.no_surface += 1;
            continue;
        }
        let Ok(spelling) = spelling_of(&entry.key) else {
            report.no_surface += 1;
            continue;
        };
        match score_entry(graph, entry, &known, &spelling) {
            None => report.no_lemma += 1,
            Some(decision) if decision.chosen().is_some() => report.applied.push(decision),
            Some(decision) => report.unresolved.push(decision.spelling),
        }
    }

    report
}

/// Attach the chosen link to every entry in `accepted`.
///
/// `accepted` is a set of entry keys, so a reviewer can approve a subset — by default
/// the caller passes every key the report chose for. Matching on the key rather than
/// the spelling keeps the write aligned with what was reviewed even when two entries
/// share an English form.
///
/// Returns how many links were written.
pub fn apply(
    volume: &mut DictionaryVolume,
    report: &LinkReport,
    accepted: &BTreeSet<Vec<u16>>,
) -> usize {
    let mut chosen: BTreeMap<&[u16], &str> = BTreeMap::new();
    for decision in &report.applied {
        let Some(best) = decision.chosen() else {
            continue;
        };
        if accepted.contains(&decision.key) {
            chosen.insert(decision.key.as_slice(), best.identifier.as_str());
        }
    }

    let mut applied = 0usize;
    for entry in &mut volume.entries {
        if has_wordnet_link(entry) || is_grammar(entry) {
            continue;
        }
        let Some(identifier) = chosen.get(entry.key.as_slice()).map(|id| (*id).to_owned()) else {
            continue;
        };
        entry.source_links.push(SourceLink {
            dataset: "wordnet".to_owned(),
            release: RELEASE.to_owned(),
            identifier,
            relation: "exact-sense".to_owned(),
        });
        applied += 1;
    }
    applied
}

/// Every key the report chose a sense for, which is the default acceptance set.
pub fn chosen_keys(report: &LinkReport) -> BTreeSet<Vec<u16>> {
    report
        .applied
        .iter()
        .filter(|decision| decision.chosen().is_some())
        .map(|decision| decision.key.clone())
        .collect()
}
