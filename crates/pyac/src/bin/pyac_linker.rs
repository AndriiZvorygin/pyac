#![allow(non_snake_case)]
//! Add WordNet citations and their exact glosses where a dictionary entry has an
//! English surface in Open English WordNet.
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
//! An exact English lemma match is evidence. Ancestor coverage ranks senses when it
//! exists; WordNet's sense order breaks ties and supplies a choice when the dictionary
//! has no prior WordNet anchors. An optional unique SUMO crosswalk can recover a
//! missing lemma. Every citation written here gets its exact WordNet definition.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pyac::dictionary::{DictionaryVolume, DictionaryVolumeEntry, SourceGloss, SourceLink};

use super::sumo::SumoCrosswalk;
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
    /// How many English forms of the entry map to this synset.
    pub surface_agreement: usize,
    /// Position in the WordNet sense list for the matching English lemma.
    pub sense_order: usize,
    /// Whether this target was recovered through a unique SUMO crosswalk record.
    pub via_sumo_crosswalk: bool,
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
    /// How many of this entry's candidate senses another entry already cites.
    ///
    /// A concept-sense names one meaning, so a sense already claimed is not available
    /// to this entry. When every candidate is claimed the entry stays unlinked rather
    /// than duplicating a citation.
    pub claimed_elsewhere: usize,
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
    /// A direct lemma match is evidence even when existing links cannot distinguish
    /// the senses. In that case, WordNet's own sense ordering breaks the tie.
    pub fn chosen(&self) -> Option<&Candidate> {
        self.candidates.first()
    }
}

/// What a link pass found, for the caller to report.
#[derive(Debug, Default)]
pub struct LinkReport {
    /// Entries that already carry a WordNet link but have no paired source gloss.
    pub already_linked: usize,
    /// Entries that already carry at least one paired citation and gloss.
    pub already_covered: usize,
    /// Grammar entries — a surface ending in `_` — skipped by decision.
    pub grammar_skipped: usize,
    /// Entries with no lexical form to look up.
    pub no_surface: usize,
    /// Entries whose surfaces resolve to no WordNet lemma.
    pub no_lemma: usize,
    /// Entries where every candidate scored zero, so nothing was applied.
    pub unresolved: Vec<String>,
    /// Entries whose every candidate sense is already cited by another entry.
    ///
    /// Left unlinked deliberately: a second citation would give one meaning two names.
    pub claimed_elsewhere: Vec<String>,
    /// The decisions with at least one supported candidate.
    pub applied: Vec<Decision>,
    /// Entries whose selected target came from the optional SUMO crosswalk.
    pub sumo_matches: usize,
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
        .translation
        .iter()
        .any(|form| form.surface.ends_with('_'))
}

/// Whether an entry already cites WordNet.
pub fn wordnet_reference(entry: &DictionaryVolumeEntry) -> bool {
    entry
        .source_links
        .iter()
        .any(|link| link.dataset.eq_ignore_ascii_case("wordnet"))
}

/// The English surfaces WordNet can actually resolve.
fn lookup_surface(entry: &DictionaryVolumeEntry) -> Vec<String> {
    entry
        .translation
        .iter()
        .filter(|form| form.language.eq_ignore_ascii_case("en"))
        .map(|form| form.surface.clone())
        .collect()
}

/// **ancestry**, Pyac identifier `cyac hlas` (Open English WordNet 2025 `s:01910144-s`):
/// *"the hereditary derivation of an individual"*. Walks a synset's hypernyms
/// transitively.
///
/// Breadth-first, so a nearer ancestor is reached before a farther one, and bounded on
/// both depth and total visits: a very general synset has an enormous ancestry, and
/// walking it whole would let one candidate dominate on volume alone.
fn ancestry(graph: &WordNetGraph, identifier: &str) -> BTreeSet<String> {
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
fn amount_dictionaryEntry(
    graph: &WordNetGraph,
    sumo: Option<&SumoCrosswalk>,
    entry: &DictionaryVolumeEntry,
    known: &BTreeSet<String>,
    claimed: &BTreeSet<String>,
    spelling: &str,
) -> Option<Decision> {
    if lookup_surface(entry).is_empty() {
        return None;
    }

    let mut identifiers: BTreeSet<String> = BTreeSet::new();
    let mut surface_matches: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut sense_order: BTreeMap<String, usize> = BTreeMap::new();
    let mut crosswalk_matches = BTreeSet::new();
    let mut resolved_any = false;

    for (surface_index, form) in entry
        .translation
        .iter()
        .filter(|form| form.language.eq_ignore_ascii_case("en"))
        .enumerate()
    {
        let hits = graph.synset_for_surface(&form.surface);
        if !hits.is_empty() {
            resolved_any = true;
        }
        for (sense_index, synset) in hits.into_iter().enumerate() {
            identifiers.insert(synset.id.clone());
            surface_matches
                .entry(synset.id.clone())
                .or_default()
                .insert(form.surface.to_lowercase());
            let order = surface_index
                .saturating_mul(100_000)
                .saturating_add(sense_index);
            sense_order
                .entry(synset.id.clone())
                .and_modify(|best| *best = (*best).min(order))
                .or_insert(order);
        }
        if graph.synset_for_surface(&form.surface).is_empty() {
            let Some(sumo) = sumo else {
                continue;
            };
            let hits = sumo.synset_for_surface(&form.surface);
            for (sense_index, target) in hits.into_iter().enumerate() {
                let Some(synset) = graph.synset(target) else {
                    continue;
                };
                resolved_any = true;
                identifiers.insert(synset.id.clone());
                surface_matches
                    .entry(synset.id.clone())
                    .or_default()
                    .insert(form.surface.to_lowercase());
                crosswalk_matches.insert(synset.id.clone());
                let order = surface_index
                    .saturating_mul(100_000)
                    .saturating_add(50_000)
                    .saturating_add(sense_index);
                sense_order
                    .entry(synset.id.clone())
                    .and_modify(|best| *best = (*best).min(order))
                    .or_insert(order);
            }
        }
    }

    if !resolved_any {
        return None;
    }

    // A concept-sense names one meaning, so a candidate another entry already cites is
    // not available here. Without this the pass links every entry whose surface matches
    // an already-cited one to the same sense — the defect that produced 1,721 duplicate
    // citations in an earlier run and had to be undone.
    let claimed_elsewhere = identifiers
        .iter()
        .filter(|id| claimed.contains(*id))
        .count();
    identifiers.retain(|id| !claimed.contains(id));

    let mut candidates: Vec<Candidate> = identifiers
        .into_iter()
        .map(|id| {
            let reachable = ancestry(graph, &id);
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
                surface_agreement: surface_matches.get(&id).map_or(0, BTreeSet::len),
                sense_order: sense_order.get(&id).copied().unwrap_or(usize::MAX),
                via_sumo_crosswalk: crosswalk_matches.contains(&id),
                identifier: synset
                    .map(|synset| synset.citation.clone())
                    .unwrap_or_else(|| id.clone()),
            }
        })
        .collect();

    candidates.retain(|candidate| {
        candidate
            .definition
            .as_ref()
            .is_some_and(|definition| !definition.trim().is_empty())
    });

    // Rank by supported ancestors, tighter fit, number of matching English forms,
    // WordNet sense order, then id for a stable total order.
    candidates.sort_by(|left, right| {
        right
            .known_ancestors
            .cmp(&left.known_ancestors)
            .then(right.specificity().cmp(&left.specificity()))
            .then(right.surface_agreement.cmp(&left.surface_agreement))
            .then(left.sense_order.cmp(&right.sense_order))
            .then(left.identifier.cmp(&right.identifier))
    });

    Some(Decision {
        key: entry.identifier.clone(),
        spelling: spelling.to_owned(),
        candidates,
        claimed_elsewhere,
    })
}

/// The synsets the dictionary already cites from this exact release.
///
/// A snapshot taken before any decision, so applying one link cannot change the score
/// of the next. Batch claims are tracked separately and only prevent the same exact
/// sense from being assigned twice.
///
/// Sense ids can change between releases, so an id from another WordNet generation is
/// not an anchor in this graph.
fn known_synset(volume: &DictionaryVolume) -> BTreeSet<String> {
    let mut known = BTreeSet::new();
    for entry in &volume.entries {
        for link in &entry.source_links {
            if link.dataset.eq_ignore_ascii_case("wordnet") && link.release == RELEASE {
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

#[cfg(test)]
#[path = "pyac_linker_tests.rs"]
mod tests;

/// **plan-making**, Pyac key `hrom syet` (Open English WordNet 2025
/// `v:00706456-v`): *"make plans for something"*. Plan a WordNet link or
/// missing WordNet gloss for every English lemma match.
pub fn planMaking(
    volume: &DictionaryVolume,
    graph: &WordNetGraph,
    sumo: Option<&SumoCrosswalk>,
    spelling_of: impl Fn(&[u16]) -> Result<String, String>,
) -> LinkReport {
    let known = known_synset(volume);
    let mut claimed = known.clone();
    let mut report = LinkReport::default();
    // Lexicographic Pyac-key order makes shared-sense ownership stable across row order.
    let mut entries: Vec<_> = volume.entries.iter().collect();
    entries.sort_by(|left, right| left.identifier.cmp(&right.identifier));

    for entry in entries {
        if has_paired_informationSource_conceptSense(entry) {
            report.already_covered += 1;
            continue;
        }
        if wordnet_reference(entry) {
            report.already_linked += 1;
        }
        if is_grammar(entry) {
            report.grammar_skipped += 1;
            continue;
        }
        if lookup_surface(entry).is_empty() {
            report.no_surface += 1;
            continue;
        }
        let Ok(spelling) = spelling_of(&entry.identifier) else {
            report.no_surface += 1;
            continue;
        };
        match amount_dictionaryEntry(graph, sumo, entry, &known, &claimed, &spelling) {
            None => report.no_lemma += 1,
            Some(decision) if decision.chosen().is_some() => {
                let chosen = decision.chosen().expect("guard checked the chosen sense");
                claimed.insert(bare_synset_id(&chosen.identifier).to_owned());
                report.sumo_matches += usize::from(
                    decision
                        .chosen()
                        .is_some_and(|candidate| candidate.via_sumo_crosswalk),
                );
                report.applied.push(decision);
            }
            Some(decision) if decision.candidates.is_empty() && decision.claimed_elsewhere > 0 => {
                report.claimed_elsewhere.push(decision.spelling);
            }
            Some(decision) => report.unresolved.push(decision.spelling),
        }
    }

    report
}

/// **information-source**, Pyac key `hpok hsoun` (Open English WordNet 2025
/// `n:06687867-n`): *"a document (or organization) from which information is
/// obtained"*. Checks whether the entry carries a concept-sense (Pyac identifier
/// `kfen pcat`: *"the meaning of a word or expression"*) paired with one of its
/// source links (same dataset, release, and identifier).
fn has_paired_informationSource_conceptSense(entry: &DictionaryVolumeEntry) -> bool {
    entry.source_links.iter().any(|link| {
        entry.source_glosses.iter().any(|gloss| {
            gloss.dataset == link.dataset
                && gloss.release == link.release
                && gloss.identifier == link.identifier
        })
    })
}

/// Attach the chosen link and matching gloss to every entry in `accepted`, then add
/// missing glosses for all existing links to this exact WordNet release.
///
/// `accepted` is a set of entry keys, so a reviewer can approve a subset — by default
/// the caller passes every key the report chose for. Matching on the key rather than
/// the spelling keeps the write aligned with what was reviewed even when two entries
/// share an English form.
///
/// Counts new source links and source glosses.
#[derive(Debug, Default)]
pub struct Applied {
    pub links: usize,
    pub glosses: usize,
}

/// **attaching**, Pyac key `vlan` (Open English WordNet 2025
/// `v:01299048-v`): *"cause to be attached"*. Attaches the report's chosen
/// source link and matching gloss to every entry in `accepted`, counting what
/// was added.
pub fn attaching(
    volume: &mut DictionaryVolume,
    report: &LinkReport,
    accepted: &BTreeSet<Vec<u16>>,
    graph: &WordNetGraph,
) -> Applied {
    let mut chosen: BTreeMap<&[u16], &Candidate> = BTreeMap::new();
    for decision in &report.applied {
        let Some(best) = decision.chosen() else {
            continue;
        };
        if accepted.contains(&decision.key) {
            chosen.insert(decision.key.as_slice(), best);
        }
    }

    let mut applied = Applied::default();
    for entry in &mut volume.entries {
        if is_grammar(entry) {
            continue;
        }
        let Some(candidate) = chosen.get(entry.identifier.as_slice()).copied() else {
            continue;
        };
        let identifier = candidate.identifier.clone();
        let matching: Vec<String> = entry
            .source_links
            .iter()
            .filter(|link| {
                link.dataset.eq_ignore_ascii_case("wordnet")
                    && link.release == RELEASE
                    && link.identifier == identifier
            })
            .map(|link| link.dataset.clone())
            .collect();
        if matching.is_empty() {
            entry.source_links.push(SourceLink {
                dataset: "wordnet".to_owned(),
                release: RELEASE.to_owned(),
                identifier: identifier.clone(),
                relation: "exact-sense".to_owned(),
            });
            applied.links += 1;
        }
        if matching.len() <= 1
            && !entry.source_glosses.iter().any(|gloss| {
                matching
                    .first()
                    .is_some_and(|dataset| gloss.dataset == *dataset)
                    && gloss.release == RELEASE
                    && gloss.identifier == identifier
            })
        {
            if let Some(text) = candidate.definition.as_ref() {
                entry.source_glosses.push(SourceGloss {
                    language: "en".to_owned(),
                    text: text.clone(),
                    dataset: matching
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "wordnet".to_owned()),
                    release: RELEASE.to_owned(),
                    identifier,
                });
                applied.glosses += 1;
            }
        }
    }

    for entry in &mut volume.entries {
        let citations: Vec<(String, String)> = entry
            .source_links
            .iter()
            .filter(|link| link.dataset.eq_ignore_ascii_case("wordnet") && link.release == RELEASE)
            .map(|link| (link.dataset.clone(), link.identifier.clone()))
            .collect();
        for (dataset, identifier) in citations {
            let matches = entry
                .source_links
                .iter()
                .filter(|link| {
                    link.dataset == dataset
                        && link.release == RELEASE
                        && link.identifier == identifier
                })
                .count();
            if matches != 1
                || entry.source_glosses.iter().any(|gloss| {
                    gloss.dataset == dataset
                        && gloss.release == RELEASE
                        && gloss.identifier == identifier
                })
            {
                continue;
            }
            let Some(text) = graph
                .synset(&identifier)
                .and_then(|synset| synset.definition.as_ref())
                .filter(|text| !text.trim().is_empty())
            else {
                continue;
            };
            entry.source_glosses.push(SourceGloss {
                language: "en".to_owned(),
                text: text.clone(),
                dataset,
                release: RELEASE.to_owned(),
                identifier,
            });
            applied.glosses += 1;
        }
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
