//! Codelet-aware compaction for generated SSA names.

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

/// Select the next unused single-word Pyac **root**, key `tlat hbis`
/// (*"etymon, root"*), in one generated-name scope. Candidate progression
/// follows the codec's legal HNUC sequence; dictionary order is not involved.
pub fn next_generated_ssa_root(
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
    if name.roots.iter().any(|root| !is_root(*root)) {
        return Err(SsaNameCompactionError::InvalidRoot);
    }
    if !is_root(name.headnoun) {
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
        .map(|sentence| sentence_codelet_count(sentence.len()))
        .sum::<usize>();
    let codelets_after = sentences
        .iter()
        .zip(&shrink_by_sentence)
        .map(|(sentence, shrink)| sentence_codelet_count(sentence.len() - shrink))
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

fn is_root(word: u16) -> bool {
    matches!(
        word_code::classify_identity(word),
        Some(word_code::WordClass::LongRoot | word_code::WordClass::ShortRoot)
    )
}

fn sentence_codelet_count(word_count: usize) -> usize {
    word_count.div_ceil(crate::WORDS_PER_CODELET - 1)
}
