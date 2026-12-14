//! Render a decoded volume as Pyac `.pya`: the codelet sentences themselves.
//!
//! Entries are declared once as `key na tlat kwon ksuh`; their following data
//! rows omit the owner key and end in a verb that names the row type:
//!
//! ```text
//! <value> <case> … <verb> li
//! ```
//!
//! The row verb and field cases identify each record, so data rows have no
//! generic record marker. Text is a
//! `zi.kyit. <text> .kyit.zi` frame; vectors are `ve <n> <lanes…>`; numbers stay
//! typed literals. Every value is algorithmic — no lookup table, no ISO-code table.
//!
//! A definition body is the one record that is not a value: it is ordinary Pyac
//! carried as codelets, so it renders as a dependent clause `la … ko` with a case
//! word naming its role (see `signify_meaning`).
//!
//! # Keys that spell a grammar word
//!
//! `wo` quotes what follows — the next grammar word, or the next run of roots — so
//! a key that spells `na`, `wo`, `gi` or `li` needs no further escaping. Key `na` is
//! `wo na na` (`wo` opens and quotes, the second `na` closes) and key `wo` is
//! `wo wo na`. See `note_head`.
//!
//! # Gate
//!
//! `dictionary_gates/glyph.rs` renders the published volume, parses the text back, and
//! requires the same codelets. `pyac_record_coverage.rs` measures the whole volume.

//! Named after `ryan tyif` ("interpret", unique translation).
//! Pyac key: `ryan tyif`. Dictionary lookup: *translate or explain the meaning of*.

use std::fmt::Write;

use super::signify_meaning;
use super::interpretation_of_thought::DecodeError;
use super::rule_book::{DictionaryVolume, DictionaryVolumeEntry};
use super::legal_record::PROFILE_VERSION_V9;
use super::spelling::{
    ACCUSATIVE, CLAUSE_TAIL, COMITATIVE, DECLARATIVE, DEFINITION, DEPENDENT_CLAUSE, DESTINATION,
    DICTIONARY_ENTRY, ESSIVE, GRAMMATICAL_FORM, INSTRUMENTAL, LANGUAGE, NOMINATIVE, UNIQUE_TRANSLATION,
    FINAL_RESULT, OPERATION_SIGNATURE, PARAGRAPH, REALIS, SEQUENCE_WAY_CASE, SOURCE,
    SERIES_LINK, TASK, TEXT_VERB, TRANSLATION, WORD_FORM, WORD_NOUN_CLASS,
};

/// The vector grammar word, `ve`.
const VECTOR_WORD: u16 = 0x2ede;
/// The kind root of a `zi` text frame, `kyit`.
const TEXT_KIND: &str = "kyit";

/// The Pya spelling of one word.
fn word_spelling(word: u16) -> String {
    let mut buffer = [0u8; 8];
    match pyac_vliw_core::word_code::decode_tone_approximation(word, &mut buffer) {
        Ok(length) => String::from_utf8_lossy(&buffer[..length]).into_owned(),
        Err(_) => format!("0x{word:04x}"),
    }
}

/// The record head: the key, and the closing nominative case.
///
/// **word form**, Pyac key `tlat hfam` (`pyash dict from pyac tlat hfam`): *"the
/// phonological or orthographic sound or appearance of a word"*. The entry head
/// writes the form of its canonical Pyac key.
///
/// # `wo` is not decoration
///
/// `wo` quotes what follows, and it is needed only when the first key word would
/// otherwise be read as grammar — `na`, `wo`, `gi`, `li`, `ka`. A lexical key needs
/// nothing: `pyac na` is already unambiguous. So the quote is written for those
/// words and for nothing else.
///
/// That is why a key spelling `na` is `wo na na` — the quote, the key, the closer —
/// while a key spelling `pyac` is just `pyac na`.
fn note_head(key: &[u16]) -> Result<String, DecodeError> {
    if key.is_empty() {
        return Err(DecodeError::EmptyKey);
    }
    let mut out = String::new();
    for (position, word) in key.iter().enumerate() {
        let mut buffer = [0u8; 8];
        if pyac_vliw_core::word_code::decode(*word, &mut buffer).is_err() {
            return Err(DecodeError::UnspellableKey { hnuc: *word });
        }
        if !out.is_empty() {
            out.push(' ');
        }
        if position == 0 && needs_quote(*word) {
            out.push_str(&word_spelling(WORD_NOUN_CLASS));
            out.push(' ');
        }
        out.push_str(&word_spelling(*word));
    }
    out.push(' ');
    out.push_str(&word_spelling(NOMINATIVE));
    Ok(out)
}

/// Whether a key word must be word-quoted to stay data.
///
/// A key word is data unless the grammar reads it as something else at the head of a
/// sentence. The core's own classifier answers that: every case, mood and clause
/// marker qualifies, plus the quote itself and the name opener.
///
/// This delegates rather than listing the words. A hand-picked list missed the
/// dative case (`yi`) and the epistemic mood, and each omission silently truncated a
/// record at the wrong word — the failure is quiet, which is why the list has to have
/// one home.
fn needs_quote(word: u16) -> bool {
    pyac_vliw_core::text_encode::is_grammar(word)
}

/// **framed-enclosure**, Pyac key `blit tram` (`pyash dict from pyac "blit tram"`):
/// *"enclose in a frame, as of a picture"*. A text value as `zi.kyit.<payload>.kyit.zi`,
/// escaping the close marker.
fn framedEnclosure(text: &str) -> String {
    let close = format!(".{TEXT_KIND}.zi");
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(position) = rest.find(&close) {
        out.push_str(&rest[..position].replace('\\', "\\\\"));
        out.push('\\');
        out.push_str(&close);
        rest = &rest[position + close.len()..];
    }
    out.push_str(&rest.replace('\\', "\\\\"));
    format!("zi.{TEXT_KIND}.{out}.{TEXT_KIND}.zi")
}

fn vector(lanes: &[u16]) -> String {
    let mut out = format!("{} {}", word_spelling(VECTOR_WORD), lanes.len());
    for lane in lanes {
        let _ = write!(out, " {lane}");
    }
    out
}

/// Decode the whole volume as Pyac records: the complete source tree.
///
/// **decode**, Pyac key `hkom tyac` (*"convert code into ordinary language"*), in
/// the glyph form: the code is the volume, the ordinary language is Pyac itself.
///
/// The output is a source tree, not a list of records. It opens with the two
/// profile sentences (the kind marker, then the metadata), declares each entry
/// before that entry's records, and closes with `prah` to complete the source tree.
///
/// # What the source does not state
///
/// The volume's metadata record also carries derived layout data. The source
/// states none of it; the compiler rebuilds it from the entries.
pub fn decode_linguisticCommunicationProcess_informationSource(volume: &DictionaryVolume) -> Result<String, DecodeError> {
    let mut out = String::new();
    computerDataRecord_metadata(&volume.metadata, &mut out)?;
    for entry in &volume.entries {
        out.push_str(&dictionaryEntry_base(entry)?);
    }
    out.push_str(&format!("{}\n", word_spelling(PARAGRAPH)));
    Ok(out)
}

pub(super) fn dictionaryEntry_base(entry: &DictionaryVolumeEntry) -> Result<String, DecodeError> {
    let mut out = String::new();
    computerDataRecord_declaration(&entry.identifier, &mut out)?;
    place_dictionaryEntry(entry, &mut out)?;
    Ok(out)
}

/// The two profile sentences: the kind marker, then the metadata.
///
/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*.
///
/// The profile is the volume's metadata, Pyac identifier `hze2t` (the profile
/// file `kwon/hze2t.pya`): *"data about data"*.
///
/// The profile version is authored source; entry offsets and counts are derived.
fn computerDataRecord_metadata(
    metadata: &super::DictionaryMetadata,
    out: &mut String,
) -> Result<(), DecodeError> {
    let head = note_head(&super::legal_record::PROFILE_SUBJECT)?;
    let tail = format!("{} {}", word_spelling(TEXT_VERB), word_spelling(REALIS));
    let _ = writeln!(
        out,
        "{head} {} {} {tail}",
        framedEnclosure(&metadata.kind),
        word_spelling(ACCUSATIVE)
    );
    let revision = [metadata.revision as u16, (metadata.revision >> 16) as u16];
    let _ = writeln!(
        out,
        "{head} {} {} {} {} {} {} {} {} {} {} {tail}",
        framedEnclosure(&metadata.title),
        word_spelling(ACCUSATIVE),
        vector(&revision),
        word_spelling(ESSIVE),
        framedEnclosure(&metadata.languages.join(",")),
        word_spelling(SOURCE),
        framedEnclosure(&metadata.normalization_policy),
        word_spelling(DESTINATION),
        framedEnclosure(PROFILE_VERSION_V9),
        word_spelling(COMITATIVE)
    );
    Ok(())
}

/// **computer-data-record**, Pyac key `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. One entry's declaration:
/// `<key> na tlat kwon ksuh`.
///
/// `tlat kwon` names the dictionary-entry record; its declaration owns the
/// following ownerless, semantically typed rows until the next declaration.
fn computerDataRecord_declaration(key: &[u16], out: &mut String) -> Result<(), DecodeError> {
    let head = note_head(key)?;
    let _ = writeln!(
        out,
        "{head} {} {} {}",
        word_spelling(DICTIONARY_ENTRY[0]),
        word_spelling(DICTIONARY_ENTRY[1]),
        word_spelling(DECLARATIVE)
    );
    Ok(())
}

fn place_dictionaryEntry(entry: &DictionaryVolumeEntry, out: &mut String) -> Result<(), DecodeError> {
    let tail = word_spelling(REALIS);
    for form in &entry.translation {
        let verb = TRANSLATION
            .iter()
            .map(|word| word_spelling(*word))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            out,
            "{} {} {} {} {} {}",
            framedEnclosure(&form.language),
            word_spelling(LANGUAGE),
            framedEnclosure(&form.surface),
            word_spelling(ACCUSATIVE),
            verb,
            tail
        );
    }
    for form in &entry.unique_translation {
        let verb = UNIQUE_TRANSLATION
            .iter()
            .map(|word| word_spelling(*word))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            out,
            "{} {} {} {} {} {}",
            framedEnclosure(&form.language),
            word_spelling(LANGUAGE),
            framedEnclosure(&form.surface),
            word_spelling(ACCUSATIVE),
            verb,
            tail
        );
    }
    for word_form in &entry.word_form {
        if word_form.is_empty() {
            return Err(DecodeError::EmptyKey);
        }
        let _ = writeln!(
            out,
            "{} {} {} {} {}",
            vector(word_form),
            word_spelling(ACCUSATIVE),
            word_spelling(WORD_FORM[0]),
            word_spelling(WORD_FORM[1]),
            tail
        );
    }
    for link in &entry.source_links {
        let _ = writeln!(
            out,
            "{} {} {} {} {} {} {} {} {} {} {}",
            framedEnclosure(&link.dataset),
            word_spelling(LANGUAGE),
            framedEnclosure(&link.release),
            word_spelling(SOURCE),
            framedEnclosure(&link.identifier),
            word_spelling(DESTINATION),
            framedEnclosure(&link.relation),
            word_spelling(INSTRUMENTAL),
            word_spelling(SERIES_LINK[0]),
            word_spelling(SERIES_LINK[1]),
            tail
        );
    }
    for gloss in &entry.source_glosses {
        let mut source_link_index = None;
        for (index, link) in entry.source_links.iter().enumerate() {
            if link.dataset == gloss.dataset
                && link.release == gloss.release
                && link.identifier == gloss.identifier
            {
                if source_link_index.is_some() {
                    return Err(DecodeError::InvalidSourceGloss(
                        "citation identity selects more than one source-link row",
                    ));
                }
                source_link_index = Some(index);
            }
        }
        let index = source_link_index.ok_or(DecodeError::InvalidSourceGloss(
            "citation identity has no source-link row",
        ))?;
        let index = u16::try_from(index).map_err(|_| {
            DecodeError::InvalidSourceGloss("source-link index exceeds the uint16 literal range")
        })?;
        let _ = writeln!(
            out,
            "{} {} {} {} {} {} {} {} {}",
            framedEnclosure(&gloss.language),
            word_spelling(LANGUAGE),
            framedEnclosure(&gloss.text),
            word_spelling(ACCUSATIVE),
            signify_meaning::encode_numeral(index),
            word_spelling(SEQUENCE_WAY_CASE),
            word_spelling(DEFINITION[0]),
            word_spelling(DEFINITION[1]),
            tail
        );
    }
    for task in &entry.task_keys {
        let _ = writeln!(
            out,
            "{} {} {} {} {}",
            vector(task),
            word_spelling(COMITATIVE),
            word_spelling(TASK[0]),
            word_spelling(TASK[1]),
            tail
        );
    }
    for reference in &entry.reference {
        let _ = writeln!(
            out,
            "{} {} {} {} {}",
            vector(reference),
            word_spelling(DESTINATION),
            word_spelling(SERIES_LINK[0]),
            word_spelling(SERIES_LINK[1]),
            tail
        );
    }
    for grammatical_form in &entry.grammatical_form {
        let _ = writeln!(
            out,
            "wo {} {} {} {} {}",
            word_spelling(*grammatical_form),
            word_spelling(ACCUSATIVE),
            word_spelling(GRAMMATICAL_FORM[0]),
            word_spelling(GRAMMATICAL_FORM[1]),
            tail
        );
    }
    for signature in &entry.operation_signatures {
        // The operation signature is the actual Pyash sentence, nested as the
        // source of this dispatch-table row. Result noun classes use their essive
        // marker in the same clause, before the operation verb.
        let body = words_spelling(&signatureMark_sentence_words(signature))?;
        if let Some(handler) = &signature.rust_handler {
            let _ = writeln!(
                out,
                "{} {} {} {} {} {} {} {} {}",
                word_spelling(DEPENDENT_CLAUSE),
                body,
                word_spelling(CLAUSE_TAIL),
                word_spelling(SOURCE),
                framedEnclosure(handler),
                word_spelling(INSTRUMENTAL),
                word_spelling(OPERATION_SIGNATURE[0]),
                word_spelling(OPERATION_SIGNATURE[1]),
                tail
            );
        } else {
            let _ = writeln!(
                out,
                "{} {} {} {} {} {} {}",
                word_spelling(DEPENDENT_CLAUSE),
                body,
                word_spelling(CLAUSE_TAIL),
                word_spelling(SOURCE),
                word_spelling(OPERATION_SIGNATURE[0]),
                word_spelling(OPERATION_SIGNATURE[1]),
                tail
            );
        }
    }
    // A definition body is a dependent clause: `la <body> ko <case>`. `la` opens a
    // subordinate clause and `ko` closes it; they are grammar markers, not case
    // words. The body is ordinary Pyac, so it is spelled from its own codelets.
    //
    // The clause marker makes a native definition a clause-valued row. The retired
    // v6 component row had a vector shape and is rejected by the v8 parser.
    if let Some(definition) = &entry.definition {
        let _ = writeln!(
            out,
            "{} {} {} {} {} {} {}",
            word_spelling(DEPENDENT_CLAUSE),
            signify_meaning::sentence_spelling(definition),
            word_spelling(CLAUSE_TAIL),
            word_spelling(SOURCE),
            word_spelling(DEFINITION[0]),
            word_spelling(DEFINITION[1]),
            tail
        );
    }
    Ok(())
}

fn signatureMark_sentence_words(signature: &super::operation_signature::OperationSignature) -> Vec<u16> {
    let mut words = Vec::new();
    for argument in &signature.arguments {
        // Signature position identifies the type directly. Preserve its words
        // verbatim; `wo` would be an extra quote word, not part of the type.
        words.extend(argument.case_type.noun_class.iter().copied());
        words.extend(argument.case_type.grammatical_case.iter().copied());
    }
    for result in &signature.results {
        words.extend(result.noun_class.iter().copied());
        words.push(ESSIVE);
        words.extend(FINAL_RESULT);
    }
    words.extend(signature.verb.iter().copied());
    words.extend(signature.mood.iter().copied());
    words
}

/// Render an operation signature as a Pyash English name.
///
/// The name is the word-level translation of the signature sentence: each Pyac
/// word in `signatureMark_sentence_words` is looked up and replaced with its English
/// equivalent. This produces a readable identifier that says what the operation
/// does, including its argument cases and noun classes, verb, and mood.
///
/// The lookup table maps Pyac spellings to their English unique translations or
/// translations. Words not found in the dictionary are kept as their Pyac spelling.
pub fn signatureMark_to_pyash_englishLanguage(
    signature: &super::operation_signature::OperationSignature,
    lookup: &std::collections::HashMap<String, String>,
) -> String {
    let words = signatureMark_sentence_words(signature);
    let mut parts = Vec::new();
    
    for word in &words {
        let spelled = word_spelling(*word);
        if let Some(english) = lookup.get(&spelled) {
            parts.push(english.clone());
        } else {
            // Fallback: keep the Pyac spelling if no English translation exists.
            parts.push(spelled);
        }
    }
    
    parts.join(" ")
}

/// Validate that a Rust function name matches its operation signature's Pyash English rendering.
///
/// Returns `Ok(())` if the name contains all the expected components from the signature,
/// or an error describing what's missing. This is used by the naming convention guard test
/// to ensure that function names are derived from their signatures.
pub fn validityConfirmation_function_name_against_signatureMark(
    function_name: &str,
    signature: &super::operation_signature::OperationSignature,
    lookup: &std::collections::HashMap<String, String>,
) -> Result<(), String> {
    let expected = signatureMark_to_pyash_englishLanguage(signature, lookup);
    
    // Check that the function name contains the key components.
    // The name should include at least the verb and mood translations.
    let words = signatureMark_sentence_words(signature);
    let mut missing = Vec::new();
    
    for word in &words {
        let spelled = word_spelling(*word);
        if let Some(english) = lookup.get(&spelled) {
            if !function_name.contains(english.as_str()) {
                missing.push(format!("{english} (from Pyac `{spelled}`)"));
            }
        }
    }
    
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "function name `{function_name}` is missing signature components: {}",
            missing.join(", ")
        ))
    }
}

fn words_spelling(words: &[u16]) -> Result<String, DecodeError> {
    if words.is_empty() {
        return Err(DecodeError::EmptyKey);
    }
    let mut out = String::new();
    for word in words {
        let mut buffer = [0u8; 8];
        let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut buffer)
            .map_err(|_| DecodeError::UnspellableKey { hnuc: *word })?;
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&String::from_utf8_lossy(&buffer[..length]));
    }
    Ok(out)
}

#[cfg(test)]
mod operation_signature_tests {
    use super::*;

    /// Renders the operation's results inside the signature's grammatical clause.
    ///
    /// **grammatical-clause**, Pyac identifier `myoc drat` (Open English WordNet
    /// 2025 `n:06325134-n`): *"(grammar) an expression including a subject and
    /// predicate functioning as a part of a complex sentence"*.
    #[test]
    fn results_render_inside_the_signatureMark_grammaticalClause() {
        let word = |spelling| pyac_vliw_core::word_code::encode(spelling).unwrap();
        let signature = super::super::operation_signature::OperationSignature {
            verb: vec![word("tyac")],
            mood: vec![word("tu")],
            arguments: Vec::new(),
            results: vec![super::super::operation_signature::OperationResult {
                noun_class: vec![word("bluh")],
            }],
            rust_handler: None,
        };

        assert_eq!(
            words_spelling(&signatureMark_sentence_words(&signature)).unwrap(),
            "bluh swih tlic ksik tyac tu"
        );
    }
}
