//! Operation signatures: what a verb accepts and returns.
//!
//! # Identity is the Pyac key, not a WordNet number
//!
//! A Pyac word is the stable identity. It can carry several references —
//! a WordNet sense, a SUMO concept, an authored gloss — and those are
//! citations, not names. WordNet sense ids are **not stable**: they move
//! between WordNet releases, and several WordNet databases are already in the
//! volume. Never treat `n:06367706-n` as the identity of a concept; treat it as
//! one reference that the current release happens to attach to a Pyac word.
//!
//! For cross-linguistic work the Pyac word is the key. Look it up by its
//! spelling, not by a sense id.
//!
//! # The dispatch identity
//!
//! ```text
//! dispatch identity = verb + mood + sorted[(grammatical_case, noun_class)]
//! ```
//!
//! The signature clause itself carries each argument's type and case. There are
//! no separate argument labels or descriptions to repeat those fields.
//!
//! `OperationSignatureKey` here stores the identity as `Vec<u16>` HNUCs.
//! `SignatureView` in `pyac-vliw-core`'s `canonical_signature` stores the same
//! identity packed into `u32`. They are two encodings of one thing: see
//! `pack_quote_noun_class`/`pack_word_noun_class` there before assuming they
//! differ.
//!
//! # Arguments and results are different axes
//!
//! `arguments` are the case-keyed **inputs**: each one claims a grammatical case
//! and names the noun class it accepts. They are part of the key, because the
//! caller's case words have to match.
//!
//! `results` are the **outputs**: keyed by noun class only, with no dispatch
//! case. The clause writes an output noun class followed by the essive case and
//! `tlic ksik`, before the operation verb. Results are not part of the key, so
//! two signatures that differ only in what they produce are the same dispatch
//! target.
//!
//! Input versus output is the *case* axis, not the mood. Reading a mood as a
//! direction is the mistake this note exists to prevent. Today the shipped
//! root-level operation files (`dictionary/<verb>.pya`) declare no results, so every
//! shipped signature is input-only; the field remains available for outputs
//! declared in the signature clause.
//!
//! Named after `nyak srim` ("operation-signature", unique translation).
//! Pyac key: `nyak srim`. Dictionary lookup: *the signature of an operation*.

use std::cmp::Ordering;

use super::DictionaryEntry;
use super::DictionaryIndex;

/// One argument slot: the case it occupies and the noun class it accepts.
///
/// This is the dispatch discriminator, so it is a key, not documentation. The
/// name avoids `key` because `OperationSignatureKey` is the whole-signature key,
/// and avoids `slot` because `slot` is already a vocabulary word (0xac69,
/// "shoot") — naming an identifier after a different word is the defect this
/// module exists to avoid.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArgumentSlot {
    /// The grammatical case, WordNet `n:06321935-n`. Key `gvak`:
    /// `pyash dict from pyac gvak`.
    pub grammatical_case: Vec<u16>,
    /// The noun classes this slot accepts, as HNUC sequences. A noun class is
    /// what dispatch discriminates on; it is not a coarse scalar type.
    pub noun_class: Vec<u16>,
}

/// One case-keyed input — a `parameter`.
///
/// The identity is the compound **`parameter`**, not a sense number. Its Pyac
/// key is `tlas hrut`:
///
/// ```text
/// pyash dict from pyac "tlas hrut"      # the 1:1 entry
/// ```
///
/// The WordNet citation on that entry today is `n:06367706-n`, *"a reference or
/// value that is passed to a function, procedure, subroutine, command, or
/// program"*. Cite it as evidence; do not key on it — WordNet renumbers between
/// releases.
///
/// Use the compound, not a bare word: `pyash dict from en argument` returns eight
/// senses and `parameter` four, so only the compound names this one.
///
/// `case_type` is the full dispatch contract: the accepted noun class and the
/// grammatical case it occupies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationParameter {
    pub case_type: ArgumentSlot,
}

/// One output, keyed by noun class only — no case, and not part of the key.
/// **operation-result**, Pyac key `tlic ksik` (`pyash dict from pyac tlic
/// ksik`): *"something that results"*. The output noun class is the complete
/// result declaration; a label and description would only restate it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationResult {
    pub noun_class: Vec<u16>,
}

/// **operation-signature**, Pyac key `nyak srim` (`pyash dict from pyac nyak
/// srim`): *"a distinguishing style"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationSignature {
    pub verb: Vec<u16>,
    pub mood: Vec<u16>,
    pub arguments: Vec<OperationParameter>,
    /// The operation results, Pyac key `tlic ksik`.
    pub results: Vec<OperationResult>,
    /// Explicit Rust source path for a built-in primitive, if this signature is
    /// implemented by the normative runtime. This is source data, not a function
    /// pointer or a numeric opcode.
    pub rust_handler: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationSignatureKey {
    verb: Vec<u16>,
    mood: Vec<u16>,
    arguments: Vec<ArgumentSlot>,
}

impl OperationSignatureKey {
    pub fn new(verb: Vec<u16>, mood: Vec<u16>, mut arguments: Vec<ArgumentSlot>) -> Self {
        arguments.sort_unstable();
        Self {
            verb,
            mood,
            arguments,
        }
    }

    pub fn verb(&self) -> &[u16] {
        &self.verb
    }

    pub fn mood(&self) -> &[u16] {
        &self.mood
    }

    pub fn arguments(&self) -> &[ArgumentSlot] {
        &self.arguments
    }
}

#[derive(Debug, Clone)]
pub(super) struct OperationPosting {
    pub(super) entry_index: usize,
    pub(super) signature_index: usize,
}

pub(super) fn validityConfirmation_signatureMark(
    signature: &OperationSignature,
) -> Option<&'static str> {
    if signature.verb.is_empty() || signature.mood.is_empty() {
        return Some("verb and mood keys must be present");
    }
    if signature
        .rust_handler
        .as_ref()
        .is_some_and(|handler| handler.trim().is_empty())
    {
        return Some("Rust handler path must be non-empty when present");
    }
    if signature.arguments.iter().any(|argument| {
        argument.case_type.grammatical_case.is_empty() || argument.case_type.noun_class.is_empty()
    }) {
        return Some("each argument must declare a case and noun class");
    }
    if signature.arguments.iter().any(|argument| {
        argument
            .case_type
            .noun_class
            .iter()
            .any(|word| pyac_vliw_core::text_encode::is_case(*word))
    }) || signature.results.iter().any(|result| {
        result
            .noun_class
            .iter()
            .any(|word| pyac_vliw_core::text_encode::is_case(*word))
    }) {
        return Some("a noun class cannot contain a grammatical case word");
    }
    if signature
        .arguments
        .windows(2)
        .any(|pair| pair[0].case_type.grammatical_case == pair[1].case_type.grammatical_case)
    {
        return Some("an argument case may occur only once");
    }
    if signature
        .results
        .iter()
        .any(|result| result.noun_class.is_empty())
    {
        return Some("each result must declare a noun class");
    }
    None
}

pub(super) fn compare_signatureMark(
    left: &OperationSignature,
    right: &OperationSignature,
) -> Ordering {
    left.verb
        .cmp(&right.verb)
        .then(left.mood.cmp(&right.mood))
        .then_with(|| compare_arguments(&left.arguments, &right.arguments))
}

pub(super) fn compare_signatureMark_to_key(
    signature: &OperationSignature,
    key: &OperationSignatureKey,
) -> Ordering {
    signature
        .verb
        .cmp(&key.verb)
        .then(signature.mood.cmp(&key.mood))
        .then_with(|| {
            signature
                .arguments
                .iter()
                .map(|argument| &argument.case_type)
                .cmp(key.arguments.iter())
        })
}

fn compare_arguments(left: &[OperationParameter], right: &[OperationParameter]) -> Ordering {
    left.iter()
        .map(|argument| &argument.case_type)
        .cmp(right.iter().map(|argument| &argument.case_type))
}

impl DictionaryIndex {
    /// **dictionary-entry**, Pyac key `tlat kwon` (Open English WordNet 2025
    /// `n:06311813-n`): *"the entry in a dictionary of information about a word"*.
    /// Returns all entries matching the same structural signature, ignoring documentation labels.
    pub fn ruleSpecifiedDataProcessing_signatureMark_dictionaryEntry(
        &self,
        key: &OperationSignatureKey,
    ) -> impl Iterator<Item = &DictionaryEntry> {
        self.by_ruleSpecifiedDataProcessing_signatureMark(key).map(|(entry, _)| entry)
    }
}
