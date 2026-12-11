//! Codelet-aware compaction for generated SSA names.

//! Named after `pran hzet` ("pack together", unique translation).
//! Pyac key: `pran hzet`. Dictionary lookup: *make more compact by or as if by pressing*.

use pyac_vliw_core::{VersionedBinding, word_code};

/// A generated **identifier**, Pyac key `hdif tyec` (*"a symbol that
/// establishes the identity of the one bearing it"*), tied to a structural
/// **identity**, Pyac key `trup hdif` (*"the individual characteristics by
/// which a thing is recognized or known"*). Its `roots` are the Pyac
/// **etymon/root** words, key `tlat hbis` (*"etymon, root"*). The optional
/// single-root spelling is considered only for generated names; authored
/// dictionary names keep their complete root sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratedSsaName<'a> {
    pub identity: VersionedBinding,
    pub scope: u32,
    pub roots: &'a [u16],
    pub headnoun: u16,
    pub authored: bool,
}

/// One emitted use of a generated SSA identity before sentence encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SsaNameOccurrence {
    pub identity: VersionedBinding,
    pub sentence_index: usize,
    pub root_start: usize,
}

/// One structural **identity**, Pyac key `trup hdif`, and the complete set of
/// occurrences that must receive its generated identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SsaNameEmissionRequest<'a> {
    pub name: GeneratedSsaName<'a>,
    pub occurrences: &'a [SsaNameOccurrence],
}

/// A source-level name assigned to one structural version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmittedSsaName {
    pub identity: VersionedBinding,
    pub scope: u32,
    pub roots: Vec<u16>,
    pub headnoun: u16,
    pub authored: bool,
}

/// Another source name visible in a scope, used to reject a colliding rewrite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SsaNameInScope<'a> {
    pub identity: VersionedBinding,
    pub scope: u32,
    pub roots: &'a [u16],
}

/// Counts of the canonical encoded sentence codelets before and after rewrite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SsaNameCompaction {
    pub codelets_before: usize,
    pub codelets_after: usize,
}

/// Select the next unused single-word Pyac **etymon**, key `tlat hbis`
/// (*"etymon, root"*), in one generated-name scope. Candidate progression
/// follows the codec's legal HNUC sequence; dictionary order is not involved.
pub fn next_generated_ssa_etymon(
    after: u16,
    scope: u32,
    names_in_scope: &[SsaNameInScope<'_>],
) -> Option<u16> {
    let mut candidate = word_code::next_legal_root(after)?;
    loop {
        let occupied = names_in_scope
            .iter()
            .any(|name| name.scope == scope && name.roots == [candidate]);
        if !occupied {
            return Some(candidate);
        }
        candidate = word_code::next_legal_root(candidate)?;
    }
}

/// Assign source-level names to a request sequence where requests for each
/// binding are ordered by version. Version zero keeps its supplied root
/// sequence; each later version receives the next free legal root after its
/// predecessor. Every supplied occurrence is checked as `gi + roots + case`
/// before any sentence is changed.
///
/// `names_in_scope` and version-zero requests reserve their existing spellings,
/// so allocation cannot steal a root used by an authored or generated name.
pub fn emit_ssa_names(
    sentences: &mut [Vec<u16>],
    requests: &[SsaNameEmissionRequest<'_>],
    names_in_scope: &[SsaNameInScope<'_>],
) -> Result<Vec<EmittedSsaName>, SsaNameCompactionError> {
    let name_introducer =
        word_code::encode("gi").map_err(|_| SsaNameCompactionError::MissingNameIntroducer)?;
    let mut reserved = names_in_scope.to_vec();
    for request in requests {
        if request.name.identity.version == 0 {
            reserved.push(SsaNameInScope {
                identity: request.name.identity,
                scope: request.name.scope,
                roots: request.name.roots,
            });
        }
    }

    let mut emitted = Vec::<EmittedSsaName>::with_capacity(requests.len());
    let mut replacements = Vec::<(usize, usize, usize, u16)>::new();
    let mut occupied_spans = Vec::<(usize, usize, usize)>::new();
    for request in requests {
        let name = request.name;
        if name.roots.is_empty() {
            return Err(SsaNameCompactionError::EmptyRootSequence);
        }
        if name.roots.iter().any(|root| !is_rootWord(*root)) || !is_rootWord(name.headnoun) {
            return Err(SsaNameCompactionError::InvalidRoot);
        }
        if !name.roots.contains(&name.headnoun) {
            return Err(SsaNameCompactionError::HeadnounNotInSequence);
        }
        if request.occurrences.is_empty() {
            return Err(SsaNameCompactionError::NoOccurrences);
        }
        if emitted.iter().any(|entry| entry.identity == name.identity) {
            return Err(SsaNameCompactionError::DuplicateVersion);
        }

        let (roots, headnoun, authored) = if name.identity.version == 0 {
            if emitted
                .iter()
                .any(|entry| entry.identity.binding == name.identity.binding)
            {
                return Err(SsaNameCompactionError::DuplicateVersion);
            }
            if spelling_is_occupied(name.scope, name.identity, name.roots, &reserved, &emitted) {
                return Err(SsaNameCompactionError::NameCollision);
            }
            (name.roots.to_vec(), name.headnoun, name.authored)
        } else {
            let Some(version_zero) = emitted.iter().find(|entry| {
                entry.identity.binding == name.identity.binding && entry.identity.version == 0
            }) else {
                return Err(SsaNameCompactionError::MissingPriorVersion);
            };
            if version_zero.scope != name.scope {
                return Err(SsaNameCompactionError::ScopeMismatch);
            }
            if version_zero.roots != name.roots || version_zero.headnoun != name.headnoun {
                return Err(SsaNameCompactionError::InconsistentSourceName);
            }
            let predecessor_version = name.identity.version - 1;
            let Some(predecessor) = emitted.iter().find(|entry| {
                entry.identity.binding == name.identity.binding
                    && entry.identity.version == predecessor_version
            }) else {
                return Err(SsaNameCompactionError::MissingPriorVersion);
            };
            let anchor = if predecessor.roots.len() == 1 {
                predecessor.roots[0]
            } else {
                predecessor.headnoun
            };
            let root =
                next_etymon_for_emission(anchor, name.scope, name.identity, &reserved, &emitted)?;
            (vec![root], root, false)
        };

        for occurrence in request.occurrences {
            if occurrence.identity != name.identity {
                return Err(SsaNameCompactionError::OccurrenceIdentityMismatch);
            }
            let sentence = sentences
                .get(occurrence.sentence_index)
                .ok_or(SsaNameCompactionError::OccurrenceOutOfBounds)?;
            let end = validityConfirmation_name_occurrence(
                sentence,
                occurrence.root_start,
                name.roots,
                name_introducer,
            )?;
            occupied_spans.push((occurrence.sentence_index, occurrence.root_start, end));
            if roots.as_slice() != name.roots {
                replacements.push((
                    occurrence.sentence_index,
                    occurrence.root_start,
                    end,
                    roots[0],
                ));
            }
        }

        emitted.push(EmittedSsaName {
            identity: name.identity,
            scope: name.scope,
            roots,
            headnoun,
            authored,
        });
    }

    occupied_spans.sort_unstable();
    let mut previous: Option<(usize, usize, usize)> = None;
    for span in occupied_spans {
        if previous.is_some_and(|prior| prior.0 == span.0 && prior.2 > span.1) {
            return Err(SsaNameCompactionError::OccurrencesOverlap);
        }
        previous = Some(span);
    }

    replacements.sort_unstable_by_key(|(sentence, start, _, _)| (*sentence, *start));
    for (sentence_index, root_start, end, root) in replacements.iter().rev() {
        sentences[*sentence_index].splice(*root_start..*end, [*root]);
    }
    Ok(emitted)
}

fn spelling_is_occupied(
    scope: u32,
    identity: VersionedBinding,
    roots: &[u16],
    reserved: &[SsaNameInScope<'_>],
    emitted: &[EmittedSsaName],
) -> bool {
    reserved
        .iter()
        .any(|entry| entry.scope == scope && entry.identity != identity && entry.roots == roots)
        || emitted
            .iter()
            .any(|entry| entry.scope == scope && entry.identity != identity && entry.roots == roots)
}

fn next_etymon_for_emission(
    after: u16,
    scope: u32,
    identity: VersionedBinding,
    reserved: &[SsaNameInScope<'_>],
    emitted: &[EmittedSsaName],
) -> Result<u16, SsaNameCompactionError> {
    let mut candidate =
        word_code::next_legal_root(after).ok_or(SsaNameCompactionError::RootSequenceExhausted)?;
    loop {
        if !spelling_is_occupied(scope, identity, &[candidate], reserved, emitted) {
            return Ok(candidate);
        }
        candidate = word_code::next_legal_root(candidate)
            .ok_or(SsaNameCompactionError::RootSequenceExhausted)?;
    }
}

fn validityConfirmation_name_occurrence(
    sentence: &[u16],
    root_start: usize,
    roots: &[u16],
    name_introducer: u16,
) -> Result<usize, SsaNameCompactionError> {
    let introducer_index = root_start
        .checked_sub(1)
        .ok_or(SsaNameCompactionError::MissingNameIntroducer)?;
    if sentence.get(introducer_index) != Some(&name_introducer) {
        return Err(SsaNameCompactionError::MissingNameIntroducer);
    }
    let end = root_start
        .checked_add(roots.len())
        .ok_or(SsaNameCompactionError::OccurrenceOutOfBounds)?;
    if sentence.get(root_start..end) != Some(roots) {
        return Err(SsaNameCompactionError::OccurrenceOutOfBounds);
    }
    if !sentence
        .get(end)
        .is_some_and(|case| pyac_vliw_core::text_encode::is_case(*case))
    {
        return Err(SsaNameCompactionError::MissingNameCase);
    }
    Ok(end)
}

/// Invalid structural input to the generated-name compactor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SsaNameCompactionError {
    EmptyRootSequence,
    InvalidRoot,
    HeadnounNotInSequence,
    NoOccurrences,
    OccurrenceIdentityMismatch,
    OccurrenceOutOfBounds,
    OccurrencesOverlap,
    MissingNameIntroducer,
    MissingNameCase,
    MissingPriorVersion,
    DuplicateVersion,
    InconsistentSourceName,
    ScopeMismatch,
    NameCollision,
    RootSequenceExhausted,
}

/// Replace every occurrence of one generated multiword name with its selected
/// headnoun when that rewrite preserves scope uniqueness and removes at least
/// one codelet from the canonical sentence encoding.
///
/// `sentences` contains each sentence's unchunked 16-bit word stream.
/// Occurrence offsets address root words only, excluding `gi` and the closing
/// grammatical case. The caller supplies every use of `name.identity` in this
/// rewrite unit. All input is validated before any sentence is mutated.
///
/// `Ok(None)` means the name is authored, the candidate would collide, or the
/// serialized codelet count would not fall. A successful result mutates all
/// listed occurrences and reports the exact before/after codelet counts.
pub fn compact_generated_ssa_name(
    name: &GeneratedSsaName<'_>,
    sentences: &mut [Vec<u16>],
    occurrences: &[SsaNameOccurrence],
    names_in_scope: &[SsaNameInScope<'_>],
) -> Result<Option<SsaNameCompaction>, SsaNameCompactionError> {
    if name.authored || name.roots.len() < 2 {
        return Ok(None);
    }
    if name.roots.iter().any(|root| !is_rootWord(*root)) {
        return Err(SsaNameCompactionError::InvalidRoot);
    }
    if !is_rootWord(name.headnoun) {
        return Err(SsaNameCompactionError::InvalidRoot);
    }
    if !name.roots.contains(&name.headnoun) {
        return Err(SsaNameCompactionError::HeadnounNotInSequence);
    }
    if occurrences.is_empty() {
        return Err(SsaNameCompactionError::NoOccurrences);
    }
    let name_introducer =
        word_code::encode("gi").map_err(|_| SsaNameCompactionError::MissingNameIntroducer)?;
    if names_in_scope.iter().any(|other| {
        other.scope == name.scope
            && other.identity != name.identity
            && other.roots == [name.headnoun]
    }) {
        return Ok(None);
    }

    let mut ordered = occurrences.to_vec();
    ordered.sort_unstable_by_key(|occurrence| (occurrence.sentence_index, occurrence.root_start));
    let mut shrink_by_sentence = vec![0usize; sentences.len()];
    let mut prior: Option<SsaNameOccurrence> = None;
    for occurrence in &ordered {
        if occurrence.identity != name.identity {
            return Err(SsaNameCompactionError::OccurrenceIdentityMismatch);
        }
        let Some(sentence) = sentences.get(occurrence.sentence_index) else {
            return Err(SsaNameCompactionError::OccurrenceOutOfBounds);
        };
        let Some(introducer_index) = occurrence.root_start.checked_sub(1) else {
            return Err(SsaNameCompactionError::MissingNameIntroducer);
        };
        if sentence.get(introducer_index) != Some(&name_introducer) {
            return Err(SsaNameCompactionError::MissingNameIntroducer);
        }
        let Some(end) = occurrence.root_start.checked_add(name.roots.len()) else {
            return Err(SsaNameCompactionError::OccurrenceOutOfBounds);
        };
        if sentence.get(occurrence.root_start..end) != Some(name.roots) {
            return Err(SsaNameCompactionError::OccurrenceOutOfBounds);
        }
        if !sentence
            .get(end)
            .is_some_and(|case| pyac_vliw_core::text_encode::is_case(*case))
        {
            return Err(SsaNameCompactionError::MissingNameCase);
        }
        if prior.is_some_and(|previous| {
            previous.sentence_index == occurrence.sentence_index
                && previous.root_start + name.roots.len() > occurrence.root_start
        }) {
            return Err(SsaNameCompactionError::OccurrencesOverlap);
        }
        shrink_by_sentence[occurrence.sentence_index] += name.roots.len() - 1;
        prior = Some(*occurrence);
    }

    let codelets_before = sentences
        .iter()
        .map(|sentence| sentence_constituentUnit_count(sentence.len()))
        .sum::<usize>();
    let codelets_after = sentences
        .iter()
        .zip(&shrink_by_sentence)
        .map(|(sentence, shrink)| sentence_constituentUnit_count(sentence.len() - shrink))
        .sum::<usize>();
    if codelets_after >= codelets_before {
        return Ok(None);
    }

    for occurrence in ordered.iter().rev() {
        let sentence = &mut sentences[occurrence.sentence_index];
        let end = occurrence.root_start + name.roots.len();
        sentence.splice(occurrence.root_start..end, [name.headnoun]);
    }

    Ok(Some(SsaNameCompaction {
        codelets_before,
        codelets_after,
    }))
}

fn is_rootWord(word: u16) -> bool {
    matches!(
        word_code::classify_identity(word),
        Some(word_code::WordClass::LongRoot | word_code::WordClass::ShortRoot)
    )
}

fn sentence_constituentUnit_count(word_count: usize) -> usize {
    word_count.div_ceil(crate::WORDS_PER_CODELET - 1)
}
