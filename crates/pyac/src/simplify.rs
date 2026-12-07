//! Natural-language sentence lowering to the Rust Pyac sentence codec.

//! Named after `kwan prec` ("simplify", unique translation).
//! Pyac key: `kwan prec`. Dictionary lookup: *make simpler or easier or reduce in complexity or extent*.

use std::collections::HashMap;
use std::io::{Read, Seek};
use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::assimilative_intake::{SurfaceResolution, resolve_surface};
use crate::dictionary::{DictionaryFileReader, DictionaryReadError};

/// A lexical **word form**, Pyac key `tlat hfam`, resolved to one canonical key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredPhrase {
    /// Normalized source phrase; atomic phrases use an exact dictionary form.
    pub surface: String,
    /// Half-open byte span in the caller's original text.
    pub source_span: Range<usize>,
    /// The stable identity of the first selected dictionary entry.
    pub key: Vec<u16>,
    /// The grammatical conjunction word, e.g. **and**, Pyac key `wa`.
    pub conjunction_word: Option<u16>,
    /// The second selected dictionary entry when the phrase is coordinated.
    pub conjunct_key: Option<Vec<u16>>,
    /// A subject-relative clause that shares this phrase's head.
    pub relative_clause: Option<Box<LoweredRelativeClause>>,
}

/// A subject-gap **relative clause**, Pyac key `drat fyak`:
/// *"a clause introduced by a relative pronoun"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredRelativeClause {
    /// Predicate phrase for the relative clause.
    pub verb: LoweredPhrase,
    /// Direct object, if present.
    pub object: Option<LoweredPhrase>,
    /// Oblique case fields such as location, source, or instrument.
    pub obliques: Vec<LoweredOblique>,
}

/// A complete **clause**, Pyac key `myoc drat`, used as a sentence or complement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredClause {
    /// Phrase in the nominative role.
    pub subject: LoweredPhrase,
    /// Predicate phrase in the verb position.
    pub verb: LoweredPhrase,
    /// Lexical phrase in the accusative role, if present.
    pub object: Option<LoweredPhrase>,
    /// Oblique case fields such as location, source, or instrument.
    pub obliques: Vec<LoweredOblique>,
    /// Dependent object clause introduced by English `that`, if present.
    pub object_clause: Option<Box<LoweredClause>>,
}

/// A phrase attached through an **oblique case**, Pyac key `rweh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredOblique {
    /// Canonical Pyac case word that closes the phrase.
    pub case_word: u16,
    /// The lexical phrase carried by this case.
    pub phrase: LoweredPhrase,
}

/// A complete **sentence** lowered to canonical Pyac words and codelets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredSentence {
    /// Half-open byte range in the caller's original text.
    pub source_span: Range<usize>,
    /// The full parsed clause structure.
    pub clause: LoweredClause,
    /// Complete encoded codelets for this sentence, without the file header.
    pub codelets: Vec<[u16; crate::WORDS_PER_CODELET]>,
}

/// An ordered paragraph lowered to a canonical `.pyac` pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredParagraph {
    /// Complete sentences in source order.
    pub sentences: Vec<LoweredSentence>,
    /// Complete `.pyac` pack, including its canonical header sentence.
    pub bytes: Vec<u8>,
}

/// Why a source sentence could not be lowered completely.
#[derive(Debug)]
pub enum LoweringError {
    /// The input contains no sentence.
    EmptyInput,
    /// The bounded parser currently has English word order and function words.
    UnsupportedLanguage(String),
    /// The bounded grammar could not produce exactly one complete **clause**.
    UnresolvedSentence {
        /// Source sentence span.
        source_span: Range<usize>,
        /// Individual lexical forms with no safe resolution.
        forms: Vec<FormDiagnostic>,
        /// True when the forms resolve but the sentence construction is unsupported.
        unsupported_syntax: bool,
    },
    /// Dictionary data or the Rust codec rejected the request.
    Dictionary(DictionaryReadError),
    /// The resulting `.pyac` pack could not be encoded.
    Pack(crate::PyacError),
    /// An internal Pyac spelling could not be converted to its canonical word.
    InvalidPyacWord(String),
    /// The text was not accepted by the Rust Pyac sentence encoder.
    Codec(String),
}

/// Why a required **word form** could not participate in a complete sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormStatus {
    /// The surface has no entry in the selected language.
    Unknown,
    /// The surface identifies more than one Pyac key.
    Ambiguous,
    /// The key is unique but has no noun or verb citation used by this grammar slice.
    Unsupported,
}

/// Lexical evidence attached to an unresolved sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormDiagnostic {
    /// Normalized surface form.
    pub surface: String,
    /// Byte span in the original text.
    pub source_span: Range<usize>,
    /// Resolution state.
    pub status: FormStatus,
    /// Distinct candidate Pyac keys, empty only for `Unknown`.
    pub candidate_keys: Vec<Vec<u16>>,
}

impl std::fmt::Display for LoweringError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyInput => formatter.write_str("no source sentence was supplied"),
            Self::UnsupportedLanguage(language) => write!(
                formatter,
                "sentence lowering currently supports English syntax, not `{language}`"
            ),
            Self::UnresolvedSentence {
                source_span,
                forms,
                unsupported_syntax,
            } => {
                write!(
                    formatter,
                    "sentence at bytes {}..{} was not lowered",
                    source_span.start, source_span.end
                )?;
                for form in forms {
                    write!(formatter, "\n  {:?} {:?}", form.status, form.surface)?;
                    if !form.candidate_keys.is_empty() {
                        formatter.write_str(": ")?;
                        for (index, key) in form.candidate_keys.iter().enumerate() {
                            if index > 0 {
                                formatter.write_str(", ")?;
                            }
                            match spell_key(key) {
                                Some(spelling) => formatter.write_str(&spelling)?,
                                None => write!(formatter, "{key:?}")?,
                            }
                        }
                    }
                }
                if *unsupported_syntax {
                    formatter.write_str("\n  unsupported sentence construction")?;
                }
                Ok(())
            }
            Self::Dictionary(error) => write!(formatter, "dictionary lookup failed: {error}"),
            Self::Pack(error) => write!(formatter, "Pyac pack encoding failed: {error}"),
            Self::InvalidPyacWord(word) => write!(formatter, "invalid canonical Pyac word: {word}"),
            Self::Codec(error) => write!(formatter, "Pyac sentence encoding failed: {error}"),
        }
    }
}

impl std::error::Error for LoweringError {}

impl From<DictionaryReadError> for LoweringError {
    fn from(error: DictionaryReadError) -> Self {
        Self::Dictionary(error)
    }
}

impl From<crate::PyacError> for LoweringError {
    fn from(error: crate::PyacError) -> Self {
        Self::Pack(error)
    }
}

/// Lower complete English sentence(s) whose syntax is supported by this version.
///
/// This first grammar slice is intentionally closed: it accepts simple
/// subject–verb and subject–verb–object clauses, `that` object complements and
/// subject-relative clauses, two-member noun phrases joined by `and`, and
/// common prepositional obliques. Function words are parsed as grammar markers;
/// content words must resolve to one Pyac key with the required WordNet part of
/// speech. Any incomplete or ambiguous sentence rejects the whole request.
pub fn lower_english_paragraph<R: Read + Seek>(
    reader: &mut DictionaryFileReader<R>,
    language: &str,
    text: &str,
) -> Result<LoweredParagraph, LoweringError> {
    if !language.eq_ignore_ascii_case("en") {
        return Err(LoweringError::UnsupportedLanguage(language.to_owned()));
    }
    let source_sentences = split_source_sentences(text)?;
    if source_sentences.is_empty() {
        return Err(LoweringError::EmptyInput);
    }

    let mut lowered_sentences = Vec::with_capacity(source_sentences.len());
    let mut codelets = Vec::new();
    for source in source_sentences {
        let mut resolver = Resolver {
            reader,
            language: "en",
            cache: HashMap::new(),
        };
        let plans = parse_clause(&source.tokens, 0, &mut resolver)?;
        if plans.len() != 1 {
            let forms = sentence_diagnostics(&source.tokens, &mut resolver)?;
            return Err(LoweringError::UnresolvedSentence {
                source_span: source.span,
                unsupported_syntax: forms.is_empty(),
                forms,
            });
        }
        let plan = plans.into_iter().next().expect("one parsed clause");
        let pyac_sentence = render_clause(&plan)?;
        let sentence_codelets = encode_pyac_sentence(&pyac_sentence)?;
        codelets.extend_from_slice(&sentence_codelets);
        lowered_sentences.push(LoweredSentence {
            source_span: source.span,
            clause: expose_clause(&plan),
            codelets: sentence_codelets,
        });
    }

    let bytes = crate::encode_pack(&codelets)?;
    Ok(LoweredParagraph {
        sentences: lowered_sentences,
        bytes,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    form: String,
    span: Range<usize>,
}

struct SourceSentence {
    tokens: Vec<Token>,
    span: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PhrasePlan {
    surface: String,
    span: Range<usize>,
    key: Vec<u16>,
    conjunction_word: Option<u16>,
    conjunct_key: Option<Vec<u16>>,
    relative_clause: Option<Box<RelativeClausePlan>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ObjectPlan {
    Phrase(PhrasePlan),
    Clause(Box<ClausePlan>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ObliquePlan {
    case_word: u16,
    phrase: PhrasePlan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativeClausePlan {
    verb: PhrasePlan,
    object: Option<PhrasePlan>,
    obliques: Vec<ObliquePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ClausePlan {
    subject: PhrasePlan,
    verb: PhrasePlan,
    object: Option<ObjectPlan>,
    obliques: Vec<ObliquePlan>,
}

#[derive(Debug, Clone, Copy)]
struct PartOfSpeech {
    noun: bool,
    verb: bool,
}

#[derive(Debug, Clone)]
enum CachedResolution {
    Unknown,
    Ambiguous(Vec<Vec<u16>>),
    Unique { key: Vec<u16>, pos: PartOfSpeech },
}

struct Resolver<'a, R> {
    reader: &'a mut DictionaryFileReader<R>,
    language: &'a str,
    cache: HashMap<String, CachedResolution>,
}

impl<R: Read + Seek> Resolver<'_, R> {
    fn lookup(&mut self, surface: &str) -> Result<CachedResolution, LoweringError> {
        if let Some(cached) = self.cache.get(surface) {
            return Ok(cached.clone());
        }
        let lookup = match resolve_surface(self.reader, self.language, surface)? {
            SurfaceResolution::Unknown => CachedResolution::Unknown,
            SurfaceResolution::Ambiguous { keys } => CachedResolution::Ambiguous(keys),
            SurfaceResolution::Unique { key } => {
                let pos = self
                    .reader
                    .entry_data_for_key(&key)?
                    .map(|entry| PartOfSpeech {
                        noun: entry.source_links.iter().any(|link| {
                            link.dataset.eq_ignore_ascii_case("wordnet")
                                && link.identifier.starts_with("n:")
                        }),
                        verb: entry.source_links.iter().any(|link| {
                            link.dataset.eq_ignore_ascii_case("wordnet")
                                && link.identifier.starts_with("v:")
                        }),
                    })
                    .unwrap_or(PartOfSpeech {
                        noun: false,
                        verb: false,
                    });
                CachedResolution::Unique { key, pos }
            }
        };
        self.cache.insert(surface.to_owned(), lookup.clone());
        Ok(lookup)
    }
}

fn split_source_sentences(text: &str) -> Result<Vec<SourceSentence>, LoweringError> {
    let mut sentences = Vec::new();
    let mut tokens = Vec::new();
    let mut token_start = None;
    let mut sentence_start = None;

    let flush_token = |end: usize,
                       tokens: &mut Vec<Token>,
                       token_start: &mut Option<usize>,
                       sentence_start: &mut Option<usize>| {
        if let Some(start) = token_start.take() {
            let raw = &text[start..end];
            let normalized = raw.nfc().collect::<String>().to_lowercase().nfc().collect();
            tokens.push(Token {
                form: normalized,
                span: start..end,
            });
            sentence_start.get_or_insert(start);
        }
    };

    for (offset, character) in text.char_indices() {
        let end = offset + character.len_utf8();
        if character.is_alphanumeric() || (is_combining_mark(character) && token_start.is_some()) {
            token_start.get_or_insert(offset);
            continue;
        }
        if character.is_whitespace()
            || matches!(
                character,
                '-' | '\u{2010}' | '\u{2011}' | '\u{2013}' | '\u{2014}'
            )
        {
            flush_token(offset, &mut tokens, &mut token_start, &mut sentence_start);
            continue;
        }
        if matches!(character, '.' | '?' | '!') {
            flush_token(offset, &mut tokens, &mut token_start, &mut sentence_start);
            if character != '.' {
                return Err(LoweringError::UnresolvedSentence {
                    source_span: offset..end,
                    forms: Vec::new(),
                    unsupported_syntax: true,
                });
            }
            if !tokens.is_empty() {
                let start = sentence_start
                    .take()
                    .expect("tokens establish sentence start");
                sentences.push(SourceSentence {
                    tokens: std::mem::take(&mut tokens),
                    span: start..end,
                });
            }
            continue;
        }
        return Err(LoweringError::UnresolvedSentence {
            source_span: offset..end,
            forms: Vec::new(),
            unsupported_syntax: true,
        });
    }
    flush_token(
        text.len(),
        &mut tokens,
        &mut token_start,
        &mut sentence_start,
    );
    if !tokens.is_empty() {
        let start = sentence_start.expect("tokens establish sentence start");
        sentences.push(SourceSentence {
            tokens,
            span: start..text.len(),
        });
    }
    Ok(sentences)
}

fn parse_clause<R: Read + Seek>(
    tokens: &[Token],
    depth: usize,
    resolver: &mut Resolver<'_, R>,
) -> Result<Vec<ClausePlan>, LoweringError> {
    const MAX_CLAUSE_DEPTH: usize = 4;
    if tokens.is_empty() || tokens.len() > 96 || depth > MAX_CLAUSE_DEPTH {
        return Ok(Vec::new());
    }

    let mut parses = Vec::new();
    for verb_start in 1..tokens.len() {
        let subjects = match resolve_phrase(tokens, 0, verb_start, ExpectedPart::Noun, resolver)? {
            Some(subject) => vec![subject],
            None => resolve_subject_relative(tokens, 0, verb_start, resolver)?,
        };
        if subjects.is_empty() {
            continue;
        }
        for subject in subjects {
            for verb_end in verb_start + 1..=tokens.len() {
                let Some(verb) =
                    resolve_phrase(tokens, verb_start, verb_end, ExpectedPart::Verb, resolver)?
                else {
                    continue;
                };
                if verb_end == tokens.len() {
                    let candidate = ClausePlan {
                        subject: subject.clone(),
                        verb,
                        object: None,
                        obliques: Vec::new(),
                    };
                    if !parses.contains(&candidate) {
                        parses.push(candidate);
                    }
                    continue;
                }
                if tokens[verb_end].form == "that" && verb_end + 1 < tokens.len() {
                    let nested = parse_clause(&tokens[verb_end + 1..], depth + 1, resolver)?;
                    for clause in nested {
                        let candidate = ClausePlan {
                            subject: subject.clone(),
                            verb: verb.clone(),
                            object: Some(ObjectPlan::Clause(Box::new(clause))),
                            obliques: Vec::new(),
                        };
                        if !parses.contains(&candidate) {
                            parses.push(candidate);
                        }
                    }
                    continue;
                }
                for (object, obliques) in parse_arguments(tokens, verb_end, resolver)? {
                    let candidate = ClausePlan {
                        subject: subject.clone(),
                        verb: verb.clone(),
                        object,
                        obliques,
                    };
                    if !parses.contains(&candidate) {
                        parses.push(candidate);
                    }
                }
            }
        }
    }
    Ok(parses)
}

fn resolve_subject_relative<R: Read + Seek>(
    tokens: &[Token],
    start: usize,
    end: usize,
    resolver: &mut Resolver<'_, R>,
) -> Result<Vec<PhrasePlan>, LoweringError> {
    let mut subjects = Vec::new();
    for marker in start + 1..end.saturating_sub(1) {
        if tokens[marker].form != "that" {
            continue;
        }
        let Some(head) = resolve_phrase(tokens, start, marker, ExpectedPart::Noun, resolver)?
        else {
            continue;
        };
        let relative_tokens = &tokens[marker + 1..end];
        for relative_clause in parse_relative_predicate(relative_tokens, resolver)? {
            let mut subject = head.clone();
            subject.surface = phrase_surface(tokens, start, end);
            subject.span = tokens[start].span.start..tokens[end - 1].span.end;
            subject.relative_clause = Some(Box::new(relative_clause));
            if !subjects.contains(&subject) {
                subjects.push(subject);
            }
        }
    }
    Ok(subjects)
}

/// Parse a relative predicate whose subject is omitted because it is shared with
/// the noun phrase head. The local codec carries the embedded form in `la … ko`.
fn parse_relative_predicate<R: Read + Seek>(
    tokens: &[Token],
    resolver: &mut Resolver<'_, R>,
) -> Result<Vec<RelativeClausePlan>, LoweringError> {
    let mut clauses = Vec::new();
    if tokens.is_empty() {
        return Ok(clauses);
    }
    for verb_end in 1..=tokens.len() {
        let Some(verb) = resolve_phrase(tokens, 0, verb_end, ExpectedPart::Verb, resolver)? else {
            continue;
        };
        if verb_end == tokens.len() {
            let clause = RelativeClausePlan {
                verb,
                object: None,
                obliques: Vec::new(),
            };
            if !clauses.contains(&clause) {
                clauses.push(clause);
            }
            continue;
        }
        for (object, obliques) in parse_arguments(tokens, verb_end, resolver)? {
            let object = match object {
                Some(ObjectPlan::Phrase(phrase)) => Some(phrase),
                None => None,
                Some(ObjectPlan::Clause(_)) => continue,
            };
            let clause = RelativeClausePlan {
                verb: verb.clone(),
                object,
                obliques,
            };
            if !clauses.contains(&clause) {
                clauses.push(clause);
            }
        }
    }
    Ok(clauses)
}

/// Parse the direct object followed by zero or more case-marked phrase fields.
/// The complete tail is tried as one exact object first, so dictionary compounds
/// containing a preposition keep their authored lexical identity.
fn parse_arguments<R: Read + Seek>(
    tokens: &[Token],
    start: usize,
    resolver: &mut Resolver<'_, R>,
) -> Result<Vec<(Option<ObjectPlan>, Vec<ObliquePlan>)>, LoweringError> {
    let mut parses = Vec::new();
    if let Some(object) = resolve_phrase(tokens, start, tokens.len(), ExpectedPart::Noun, resolver)?
    {
        parses.push((Some(ObjectPlan::Phrase(object)), Vec::new()));
    }

    let mut position = start;
    let mut object = None;
    let mut obliques = Vec::new();
    while position < tokens.len() {
        let Some((consumed, case_word)) = preposition_at(tokens, position) else {
            // A phrase before the first preposition is the direct object. Any
            // words after a later phrase boundary must themselves begin a case.
            let next =
                (position + 1..tokens.len()).find(|&index| preposition_at(tokens, index).is_some());
            let end = next.unwrap_or(tokens.len());
            if object.is_some() || !obliques.is_empty() {
                break;
            }
            let Some(phrase) = resolve_phrase(tokens, position, end, ExpectedPart::Noun, resolver)?
            else {
                break;
            };
            object = Some(ObjectPlan::Phrase(phrase));
            position = end;
            continue;
        };
        let phrase_start = position + consumed;
        let end = (phrase_start..tokens.len())
            .find(|&index| preposition_at(tokens, index).is_some())
            .unwrap_or(tokens.len());
        if phrase_start >= end {
            break;
        }
        let Some(phrase) = resolve_phrase(tokens, phrase_start, end, ExpectedPart::Noun, resolver)?
        else {
            break;
        };
        obliques.push(ObliquePlan { case_word, phrase });
        position = end;
    }
    if position == tokens.len() && (!obliques.is_empty() || object.is_some()) {
        parses.push((object, obliques));
    }
    Ok(parses)
}

/// English prepositions to their exact authored Pyac case-word identities.
/// The assignments follow the source/way/destination case grid in
/// `docs/pyac-vliw-dictionary.md`; no case identity is guessed at encode time.
fn preposition_at(tokens: &[Token], start: usize) -> Option<(usize, u16)> {
    let first = tokens.get(start)?.form.as_str();
    let second = tokens.get(start + 1).map(|token| token.form.as_str());
    let pair = match (first, second) {
        ("out", Some("of")) => Some((2, 0x4957)), // elative: Pyac `twah`
        ("off", Some("of")) => Some((2, 0x415f)), // delative: Pyac `lwih`
        ("from", Some("under")) => Some((2, 0x4127)), // ablative: Pyac `pwih`
        ("according", Some("to")) => Some((2, 0x4937)), // evidential: Pyac `nwah`
        _ => None,
    };
    if pair.is_some() {
        return pair;
    }
    let case_word = match first {
        "of" => 0x215e,            // genitive
        "from" => 0x313e,          // source
        "to" => 0x243e,            // destination
        "at" => 0x265e,            // space-way: Pyac `ga`
        "in" | "inside" => 0x495f, // perlative: Pyac `lwah` (interior-way)
        "on" | "along" => 0x495f,  // perlative: Pyac `lwah` (surface-way)
        "into" => 0x4157,          // illative: Pyac `twih`
        "under" => 0x495f,         // perlative: Pyac `lwah` (under-way)
        "beneath" => 0x5c8f,       // subessive: Pyac `bveh`
        "since" => 0x8257,         // antessive: Pyac `tsiih`
        "during" => 0x480f,        // temporal: Pyac `myah`
        "until" => 0x4e4f,         // temporal destination: Pyac `srah`
        "with" => 0x490f,          // comitative: Pyac `mwah`
        "for" => 0x207e,           // dative: Pyac `yi`
        "among" => 0x453e,         // associative: Pyac `sai`
        "by" => 0x287e,            // instrumental: Pyac `yu`
        _ => return None,
    };
    Some((1, case_word))
}

#[derive(Clone, Copy)]
enum ExpectedPart {
    Noun,
    Verb,
}

fn resolve_phrase<R: Read + Seek>(
    tokens: &[Token],
    start: usize,
    end: usize,
    expected: ExpectedPart,
    resolver: &mut Resolver<'_, R>,
) -> Result<Option<PhrasePlan>, LoweringError> {
    if start >= end || end > tokens.len() {
        return Ok(None);
    }
    if let Some(phrase) = resolve_atomic_phrase(tokens, start, end, expected, resolver)? {
        return Ok(Some(phrase));
    }
    let exact_surface = phrase_surface(tokens, start, end);
    if !matches!(resolver.lookup(&exact_surface)?, CachedResolution::Unknown) {
        // An existing ambiguous or differently tagged exact entry is evidence;
        // do not hide it by reinterpreting its words as a coordination.
        return Ok(None);
    }
    if !matches!(expected, ExpectedPart::Noun) {
        return Ok(None);
    }

    // English **and**, Pyac conjunction key `wa`: preserve each noun's dictionary
    // identity and emit the conjunction as a separate grammar word in the field.
    for index in start + 1..end.saturating_sub(1) {
        if tokens[index].form != "and" {
            continue;
        }
        let conjunction_word = pyac_vliw_core::word_code::encode("wa")
            .map_err(|_| LoweringError::InvalidPyacWord("wa".to_owned()))?;
        let (Some(left), Some(right)) = (
            resolve_atomic_phrase(tokens, start, index, expected, resolver)?,
            resolve_atomic_phrase(tokens, index + 1, end, expected, resolver)?,
        ) else {
            continue;
        };
        return Ok(Some(PhrasePlan {
            surface: tokens[start..end]
                .iter()
                .map(|token| token.form.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            span: tokens[start].span.start..tokens[end - 1].span.end,
            key: left.key,
            conjunction_word: Some(conjunction_word),
            conjunct_key: Some(right.key),
            relative_clause: None,
        }));
    }
    Ok(None)
}

fn resolve_atomic_phrase<R: Read + Seek>(
    tokens: &[Token],
    start: usize,
    end: usize,
    expected: ExpectedPart,
    resolver: &mut Resolver<'_, R>,
) -> Result<Option<PhrasePlan>, LoweringError> {
    if start >= end || end > tokens.len() {
        return Ok(None);
    }
    let content_start = if matches!(tokens[start].form.as_str(), "a" | "an" | "the") {
        start + 1
    } else {
        start
    };
    if content_start >= end {
        return Ok(None);
    }
    let surface = phrase_surface(tokens, content_start, end);
    let CachedResolution::Unique { key, pos } = resolver.lookup(&surface)? else {
        return Ok(None);
    };
    if match expected {
        ExpectedPart::Noun => !pos.noun,
        ExpectedPart::Verb => !pos.verb,
    } {
        return Ok(None);
    }
    Ok(Some(PhrasePlan {
        surface,
        span: tokens[start].span.start..tokens[end - 1].span.end,
        key,
        conjunction_word: None,
        conjunct_key: None,
        relative_clause: None,
    }))
}

fn phrase_surface(tokens: &[Token], start: usize, end: usize) -> String {
    tokens[start..end]
        .iter()
        .map(|token| token.form.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn sentence_diagnostics<R: Read + Seek>(
    tokens: &[Token],
    resolver: &mut Resolver<'_, R>,
) -> Result<Vec<FormDiagnostic>, LoweringError> {
    let mut diagnostics = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token.form.as_str(), "a" | "an" | "the" | "that" | "and")
            || preposition_at(tokens, index).is_some()
        {
            continue;
        }
        let (status, candidate_keys) = match resolver.lookup(&token.form)? {
            CachedResolution::Unknown => (FormStatus::Unknown, Vec::new()),
            CachedResolution::Ambiguous(keys) => (FormStatus::Ambiguous, keys),
            CachedResolution::Unique { key, pos } if !pos.noun && !pos.verb => {
                (FormStatus::Unsupported, vec![key])
            }
            CachedResolution::Unique { .. } => continue,
        };
        diagnostics.push(FormDiagnostic {
            surface: token.form.clone(),
            source_span: token.span.clone(),
            status,
            candidate_keys,
        });
    }
    Ok(diagnostics)
}

fn render_clause(plan: &ClausePlan) -> Result<String, LoweringError> {
    let mut output = String::new();
    append_phrase(&mut output, &plan.subject)?;
    output.push_str(" na ");
    if let Some(object) = &plan.object {
        match object {
            ObjectPlan::Phrase(phrase) => {
                append_phrase(&mut output, phrase)?;
                output.push_str(" ka ");
            }
            ObjectPlan::Clause(clause) => {
                output.push_str("la ");
                output.push_str(&render_clause(clause)?);
                output.push_str(" ko ka ");
            }
        }
    }
    for oblique in &plan.obliques {
        append_phrase(&mut output, &oblique.phrase)?;
        output.push(' ');
        append_case(&mut output, oblique.case_word)?;
        output.push(' ');
    }
    append_key(&mut output, &plan.verb.key)?;
    output.push_str(" li");
    Ok(output)
}

fn append_phrase(output: &mut String, phrase: &PhrasePlan) -> Result<(), LoweringError> {
    append_key(output, &phrase.key)?;
    match (phrase.conjunction_word, &phrase.conjunct_key) {
        (Some(conjunction), Some(conjunct)) => {
            output.push(' ');
            append_key(output, &[conjunction])?;
            output.push(' ');
            append_key(output, conjunct)?;
        }
        (None, None) => {}
        _ => {
            return Err(LoweringError::Codec(
                "incomplete coordinated phrase structure".to_owned(),
            ));
        }
    }
    if let Some(relative_clause) = &phrase.relative_clause {
        output.push_str(" la ");
        render_relative_clause(output, relative_clause)?;
        output.push_str(" ko");
    }
    Ok(())
}

fn render_relative_clause(
    output: &mut String,
    relative_clause: &RelativeClausePlan,
) -> Result<(), LoweringError> {
    if let Some(object) = &relative_clause.object {
        append_phrase(output, object)?;
        output.push_str(" ka ");
    }
    for oblique in &relative_clause.obliques {
        append_phrase(output, &oblique.phrase)?;
        output.push(' ');
        append_case(output, oblique.case_word)?;
        output.push(' ');
    }
    append_phrase(output, &relative_clause.verb)?;
    output.push_str(" li");
    Ok(())
}

fn append_case(output: &mut String, case_word: u16) -> Result<(), LoweringError> {
    let mut buffer = [0u8; 5];
    let length = pyac_vliw_core::word_code::decode_tone_approximation(case_word, &mut buffer)
        .map_err(|_| LoweringError::InvalidPyacWord(format!("case 0x{case_word:04x}")))?;
    output.push_str(
        std::str::from_utf8(&buffer[..length])
            .map_err(|_| LoweringError::InvalidPyacWord(format!("case 0x{case_word:04x}")))?,
    );
    Ok(())
}

fn append_key(output: &mut String, key: &[u16]) -> Result<(), LoweringError> {
    let spelling =
        spell_key(key).ok_or_else(|| LoweringError::InvalidPyacWord(format!("{key:?}")))?;
    output.push_str(&spelling);
    Ok(())
}

fn spell_key(key: &[u16]) -> Option<String> {
    let mut spelling = String::new();
    for word in key {
        let mut buffer = [0u8; 5];
        let length =
            pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut buffer).ok()?;
        if !spelling.is_empty() {
            spelling.push(' ');
        }
        spelling.push_str(std::str::from_utf8(&buffer[..length]).ok()?);
    }
    Some(spelling)
}

fn encode_pyac_sentence(text: &str) -> Result<Vec<[u16; crate::WORDS_PER_CODELET]>, LoweringError> {
    let word_count = text.split_whitespace().count();
    let capacity = (word_count + crate::WORDS_PER_CODELET - 2) / (crate::WORDS_PER_CODELET - 1) + 1;
    let mut encoded = vec![[0u32; crate::WORDS_PER_CODELET]; capacity];
    let count = pyac_vliw_core::text_encode::encode_sentence(text, &mut encoded)
        .map_err(|error| LoweringError::Codec(format!("{error:?}")))?;
    encoded[..count]
        .iter()
        .map(|codelet| {
            let mut result = [0u16; crate::WORDS_PER_CODELET];
            for (target, source) in result.iter_mut().zip(codelet) {
                *target = u16::try_from(*source)
                    .map_err(|_| LoweringError::Codec("encoded word exceeds 16 bits".to_owned()))?;
            }
            Ok(result)
        })
        .collect()
}

fn expose_clause(plan: &ClausePlan) -> LoweredClause {
    let object = plan.object.as_ref().and_then(|object| match object {
        ObjectPlan::Phrase(_) => None,
        ObjectPlan::Clause(clause) => Some(Box::new(expose_clause(clause))),
    });
    LoweredClause {
        subject: expose_phrase(&plan.subject),
        verb: expose_phrase(&plan.verb),
        obliques: plan
            .obliques
            .iter()
            .map(|oblique| LoweredOblique {
                case_word: oblique.case_word,
                phrase: expose_phrase(&oblique.phrase),
            })
            .collect(),
        object: plan.object.as_ref().and_then(|object| match object {
            ObjectPlan::Phrase(phrase) => Some(expose_phrase(phrase)),
            ObjectPlan::Clause(_) => None,
        }),
        object_clause: object,
    }
}

fn expose_phrase(phrase: &PhrasePlan) -> LoweredPhrase {
    LoweredPhrase {
        surface: phrase.surface.clone(),
        source_span: phrase.span.clone(),
        key: phrase.key.clone(),
        conjunction_word: phrase.conjunction_word,
        conjunct_key: phrase.conjunct_key.clone(),
        relative_clause: phrase
            .relative_clause
            .as_deref()
            .map(expose_relative_clause)
            .map(Box::new),
    }
}

fn expose_relative_clause(clause: &RelativeClausePlan) -> LoweredRelativeClause {
    LoweredRelativeClause {
        verb: expose_phrase(&clause.verb),
        object: clause.object.as_ref().map(expose_phrase),
        obliques: clause
            .obliques
            .iter()
            .map(|oblique| LoweredOblique {
                case_word: oblique.case_word,
                phrase: expose_phrase(&oblique.phrase),
            })
            .collect(),
    }
}
