//! Text to codelets: the front half of the PyAC pipeline.
//!
//! Ported from `~/pyac/lwonprom`:
//!
//! - `program/parser.c`   `first_word_derive`   — word boundary by glyph shape
//! - `program/analyst.c`  `derive_first_word`   — the same, copying the word out
//! - `program/encoding.c` `process_full_word`   — classify a derived word
//! - `program/encoding.c` `neo_phrase_encode`   — place it in the phrase
//! - `program/encoding.c` `neo_independentClause_encoding` — the clause loop
//! - `program/sort.c`     `tablet_word_write` / `tablet_grammar_write`
//!
//! The shape of the thing: scan glyphs into a word, derive that word's length
//! from its glyph pattern, encode it to an HNUC, then append it to the codelet
//! being built. A case word or a mood sets the boundary bit for its slot; every
//! other word leaves it clear. Which appender is used decides that, so the
//! classification ladder is the heart of it.
//!
//! Codelet layout mirrors the C: slot 0 is the summary word carrying the
//! boundary bitmap and the completion bit, slots 1..=15 are payload.
//!
//! The crate is `no_std` with no allocator, so this writes into a caller-supplied
//! codelet buffer and returns how many codelets it filled — the same discipline
//! as `decode_sentence`.

use super::word_code;

#[path = "text_encode/builder.rs"]
mod builder;
#[path = "text_encode/errors.rs"]
mod errors;
#[path = "text_encode/glyph.rs"]
mod glyph;
#[path = "text_encode/literals.rs"]
mod literals;
#[path = "text_encode/numbers.rs"]
mod numbers;
#[path = "text_encode/words.rs"]
mod words;

pub use errors::{CODELET_PAYLOAD, CODELET_WIDTH, ParseError};
pub use glyph::{first_word_length, is_letter};
pub use numbers::NumberFormat;
use numbers::number_digit;
pub use words::CASE_WORDS as GRAMMATICAL_CASE_WORDS;
pub use words::{is_case, is_grammar, MOOD_WORDS, DEPENDENT_CLAUSE_WORDS, NUMBER_QUANTITY_WORDS};

use builder::Builder;
use literals::{
    FLOAT_WORD, SIGN_WORD, encode_json_text, encode_zi_text, parse_tyeh_text, parse_zi_frame,
    peek_word, read_decimal, vector_header, vector_width,
};
use words::{
    CASE_WORDS, NAME_WORD, NOMINATIVE_WORD, NUMBER_QUOTE, NUMBER_WORD, VECTOR_WORD,
    WORD_QUOTE, WordClass, classify,
};

// A type prefix ends in `ve <name>`; a literal vector ends in `ve <decimal count>`.
fn vector_type_word(letters: &[u8], first: u32, mut cursor: usize) -> bool {
    let mut current = first;
    loop {
        if current == VECTOR_WORD {
            while cursor < letters.len() && letters[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            return letters
                .get(cursor)
                .is_some_and(|glyph| is_letter(*glyph) && !glyph.is_ascii_digit());
        }
        if current != SIGN_WORD && current != FLOAT_WORD && vector_width(current).is_none() {
            return false;
        }
        let Some((next, after_next)) = peek_word(letters, cursor) else {
            return false;
        };
        current = next;
        cursor = after_next;
    }
}

/// Encode one PyAC sentence into `codelets`, returning how many were filled.
///
/// The leading-word conventions keep the scan forward-only: `do` introduces a
/// numeric literal and `gi` introduces a name, so neither has to look backwards to
/// find what it applies to. A case word closes the field before it and a mood
/// closes the sentence; both set their slot's boundary bit.
///
/// Uses [`NumberFormat::DEFAULT`]. For the historical C encoding, see
/// [`encode_sentence_with`].
pub fn encode_sentence(
    text: &str,
    codelets: &mut [[u32; CODELET_WIDTH]],
) -> Result<usize, ParseError> {
    encode_sentence_with(text, codelets, NumberFormat::DEFAULT)
}

/// Encode a multiline glyph Pyac program, with one sentence per nonempty line.
///
/// This is a convenience wrapper around [`encode_sentence`]: each line is
/// encoded into the remaining caller-provided codelet buffer, and the total
/// number of codelets is returned. It allocates nothing, so the same source
/// representation can feed host tests and the `no_std` runtime.
pub fn encode_program(
    text: &str,
    codelets: &mut [[u32; CODELET_WIDTH]],
) -> Result<usize, ParseError> {
    let mut used = 0;
    for sentence in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        used += encode_sentence(sentence, &mut codelets[used..])?;
    }
    if used == 0 {
        return Err(ParseError::Empty);
    }
    Ok(used)
}

/// Encode with an explicit number format.
pub fn encode_sentence_with(
    text: &str,
    codelets: &mut [[u32; CODELET_WIDTH]],
    format: NumberFormat,
) -> Result<usize, ParseError> {
    let letters = text.as_bytes();
    if letters.is_empty() {
        return Err(ParseError::Empty);
    }
    if codelets.is_empty() {
        return Err(ParseError::CodeletCapacity);
    }
    let mut builder = Builder::new(codelets);
    let mut index = 0usize;
    // Whether `do` has introduced a numeric literal that is still collecting
    // digits. A leading terminator is what makes the scan forward-only.
    let mut in_number = false;
    let mut number_digits = 0u32;
    // Whether `wo` has opened the record head. The head's payload words are
    // *values*, not grammar, even when one is itself a case or mood word: a key can
    // be `li` (realis), `na` (the nominative case), or `wo` itself, and as a key it
    // must not close a field. `na` closes the head and is the only word that ends
    // this state.
    let mut in_word = false;
    // Whether the next word begins a value: true at the sentence start and right
    // after a case word. `wo` opens the head only here — a `wo` inside a lexical run
    // is just that word. The boundary words themselves set this true; every other
    // word clears it.
    let mut at_value = true;
    // Set when a `wo` quotes the word after it: that word is data, so it must not be
    // read as the closing `na`. `wo` opening the head sets this too, which is what
    // makes `wo na na` the key `na` and then the closer.
    let mut quoted_next = false;

    while index < letters.len() {
        while index < letters.len() && !is_letter(letters[index]) {
            index += 1;
        }
        if index >= letters.len() {
            break;
        }
        let rest = &letters[index..];

        // `tyeh "..."` is the readable spelling of a text quote. The text
        // grammar word is a source-level type marker, just like the existing
        // `zi.kyit...kyit.zi` frame; both produce the same quote payload.
        if let Some((consumed, payload)) = parse_tyeh_text(rest)? {
            encode_json_text(&mut builder, payload)?;
            index += consumed;
            continue;
        }

        // A `zi.<kind>.<payload>.<kind>.zi` frame is a text value. It spans the
        // dots and any spaces inside, so it is taken whole before the word scan.
        if let Some((consumed, kind, payload)) = parse_zi_frame(rest) {
            if kind == b"kyit" {
                encode_zi_text(&mut builder, payload)?;
                index += consumed;
                continue;
            }
        }

        let Some(length) = first_word_length(rest) else {
            return Err(ParseError::BadGlyph);
        };
        if length == 0 {
            // Vowel-initial: step past the leading vowel and re-derive.
            index += 1;
            continue;
        }
        let word = core::str::from_utf8(&rest[..length]).map_err(|_| ParseError::BadGlyph)?;
        let honuc = u32::from(word_code::encode(word).map_err(|_| ParseError::Unencodable)?);
        index += length;

        // At a value position, `wo <root> na` opens the record head: the **word**
        // noun class, because a dictionary entry's key is a word. When the next
        // token after that root is another case, `wo <root> <case>` is instead a
        // typed word value. The following case disambiguates the two forms.
        //
        // `wo` quotes what follows: either the next grammar word, or the next run of
        // roots. So the head's first word is always data, whatever its class —
        // `wo na na` is the key `na` then the closer, and `wo wo na` is the key `wo`
        // then the closer. Without that, a key spelling `na` would close the head at
        // its own first word. `quoted_next` is exactly this flag; setting it here is
        // what makes the head's payload start quoted.
        //
        // This must come before the escape below: at a value position a `wo` is the
        // head unless the next field case closes a typed word value. A typed word
        // value may be a compound: consume lexical roots (and the name introducer)
        // up to its case suffix. The nominative still selects an entry head.
        if honuc == WORD_QUOTE && at_value {
            let mut end = index;
            let mut has_value_word = false;
            let mut quotes_next = true;
            let typed_word_end = loop {
                let Some((candidate, after_candidate)) = peek_word(letters, end) else {
                    break None;
                };
                if classify(candidate) == WordClass::Case && !quotes_next {
                    break (has_value_word && candidate != NOMINATIVE_WORD).then_some(end);
                }
                if candidate == WORD_QUOTE && !quotes_next {
                    quotes_next = true;
                    end = after_candidate;
                    continue;
                }
                // The first word of a type may itself be grammar: for example,
                // `wo do ka` is a numeric value in the accusative case. `wo` quotes
                // the typed value through its case suffix, so grammar words inside
                // that phrase are data unless they are the terminating case.
                has_value_word = true;
                quotes_next = false;
                end = after_candidate;
            };
            if let Some(value_end) = typed_word_end {
                builder.push(honuc, false)?;
                let mut quotes_next = true;
                while index < value_end {
                    let Some((word, after_word)) = peek_word(letters, index) else {
                        return Err(ParseError::BadGlyph);
                    };
                    if word == WORD_QUOTE && !quotes_next {
                        quotes_next = true;
                        index = after_word;
                        continue;
                    }
                    builder.push(word, false)?;
                    quotes_next = false;
                    index = after_word;
                }
                at_value = false;
                continue;
            }
            builder.push(honuc, false)?;
            in_word = true;
            quoted_next = true;
            at_value = false;
            continue;
        }

        // `wo` word-quotes the root after it: it emits **no word itself**. Outside a
        // name it suppresses the case reading of the following root; inside a name it
        // flags that root as data so a key `na` is not taken for the closer. A `wo`
        // used *as a key* is not a directive — inside a name every word is data, so
        // this check must come after the name handling below.
        if honuc == WORD_QUOTE && !in_word {
            let Some((next, after)) = peek_word(letters, index) else {
                return Err(ParseError::BadGlyph);
            };
            let boundary = matches!(classify(next), WordClass::Case | WordClass::Mood);
            builder.push(next, boundary)?;
            index = after;
            continue;
        }

        // Inside the record head (`wo … na`), every word is payload regardless of its
        // class or whether it looks like a directive. A key can be `li`, `pu`, `ve`
        // or any other grammar word, and as a key it is data. This must run before
        // the vector and number openers so a `ve` or `pu` *key* is not a directive.
        //
        // The head ends at the first boundary word, and `take_record_subject` reads
        // exactly that: the first word whose boundary flag is set. The closing `na`
        // is that word, so it alone takes the boundary here; a key word that happens
        // to be a case or mood word stays data.
        //
        // The `wo` that opened the head already set `quoted_next`, so the first key
        // word is data even when it spells `na` — that is why `wo na na` is the key
        // `na` and then the closer. A `wo` *as* a key is written `wo wo`, and the
        // second is the data word.
        if in_word && honuc == WORD_QUOTE && !quoted_next {
            quoted_next = true;
            continue;
        }

        if in_word {
            // A key word is *data*: it never carries a boundary, whatever its class.
            // Only the closing `na` closes the head. A `wo` here is the escape, which
            // exists so a key that spells a case word is not mistaken for one; the
            // `quoted_next` flag records it for the closer check.
            let closes = honuc == NOMINATIVE_WORD && !quoted_next;
            builder.push(honuc, closes)?;
            quoted_next = false;
            if closes {
                in_word = false;
                at_value = true;
            }
            continue;
        }

        // `gi` opens a *value's* name only at a value position: after a case word,
        // where a name value can appear. Inside a lexical run (`prifgika` contains
        // `gi`) it is just that word.
        //
        // A record's head is `wo`, not `gi` — `gi` is the name noun class and a key
        // is a word, so the two openers are different words for different jobs. Both
        // use `in_word`, because inside either the payload is data until `na`.
        if honuc == NAME_WORD && at_value {
            builder.push(honuc, false)?;
            in_word = true;
            at_value = false;
            continue;
        }

        // A vector literal opens with `ve`, optionally typed: `ve` is uint16,
        // `pu ve` uint32, `tc6h pu ve` int32, and so on with `po`/`tl6h`. Detect
        // the optional sign/width prefix and `ve`, then emit the vector header,
        // the count when the header form needs it, and the lanes. If it is not a
        // vector opener, fall through so a bare width word still opens a number.
        if !vector_type_word(letters, honuc, index)
            && (honuc == VECTOR_WORD
                || honuc == SIGN_WORD
                || honuc == FLOAT_WORD
                || vector_width(honuc).is_some())
        {
            let mut cursor = index;
            // sort: 4 uint, 5 int, 6 float.
            let mut sort = 4u32;
            let mut scalar_bytes = 2u32;
            let mut current = honuc;
            let mut is_vector = false;
            loop {
                if current == SIGN_WORD && sort == 4 {
                    sort = 5;
                    match peek_word(letters, cursor) {
                        Some((next, after)) => {
                            current = next;
                            cursor = after;
                        }
                        None => break,
                    }
                } else if current == FLOAT_WORD && sort == 4 {
                    sort = 6;
                    match peek_word(letters, cursor) {
                        Some((next, after)) => {
                            current = next;
                            cursor = after;
                        }
                        None => break,
                    }
                } else if current == VECTOR_WORD {
                    is_vector = true;
                    break;
                } else if let Some(bytes) = vector_width(current) {
                    scalar_bytes = bytes;
                    match peek_word(letters, cursor) {
                        Some((next, after)) if next == VECTOR_WORD => {
                            cursor = after;
                            is_vector = true;
                            break;
                        }
                        _ => break,
                    }
                } else {
                    break;
                }
            }
            if is_vector {
                let count = read_decimal(letters, &mut cursor)? as usize;
                let (header, explicit) = vector_header(count, scalar_bytes, sort);
                builder.push(header, false)?;
                if explicit {
                    builder.push(count as u32, false)?;
                }
                for _ in 0..count {
                    let lane = read_decimal(letters, &mut cursor)?;
                    // A wide lane is little-endian, low word first, matching
                    // `encode_value` in the dictionary writer.
                    let lane_words = (scalar_bytes / 2) as usize;
                    for word in 0..lane_words.max(1) {
                        let shift = (word as u32) * 16;
                        builder.push((lane >> shift) & 0xffff, false)?;
                    }
                }
                index = cursor;
                continue;
            }
        }

        // `do` (16-bit) opens a numeric literal, and `po`/`pu`/`tl6h` type it at
        // another width. Everything numeric after the opener belongs to that
        // literal, so the digits arrive already in written order.
        // In a typed-name field, `do gi <name>` instead marks a numeric local;
        // the explicit name marker makes that form unambiguous with a literal.
        if honuc == NUMBER_WORD
            && peek_word(letters, index).is_some_and(|(next, _)| next == NAME_WORD)
        {
            builder.push(honuc, false)?;
            at_value = false;
            continue;
        }
        let quantity_word = honuc == NUMBER_WORD || NUMBER_QUANTITY_WORDS.contains(&honuc);
        if quantity_word {
            // A width word that is not `do` also names the type on the codelet.
            if honuc != NUMBER_WORD {
                builder.push(honuc, false)?;
            }
            in_number = true;
            number_digits = 0;
            builder.push(NUMBER_QUOTE, false)?;
            builder.push(0, false)?; // placeholder value, filled as digits arrive
            continue;
        }

        if in_number {
            if let Some(digit) = number_digit(honuc) {
                if digit >= format.base {
                    return Err(ParseError::Unencodable);
                }
                builder.accumulate_number(digit, format, &mut number_digits)?;
                continue;
            }
            in_number = false;
        }

        // A typed `this` argument reference is a five-word value:
        // `this genitive <case-role> genitive <type>`. The case spelling inside
        // the reference names the argument role; it is not a sentence boundary.
        // Keep this syntax generic for any assigned case and the supported scalar
        // number/boolean types.
        if honuc == super::THIS_WORD {
            let mut reference = [honuc; 5];
            let mut cursor = index;
            let mut complete = true;
            for word in &mut reference[1..] {
                let Some((next, after)) = peek_word(letters, cursor) else {
                    complete = false;
                    break;
                };
                *word = next;
                cursor = after;
            }
            if complete
                && reference[1] == super::GENITIVE_CASE
                && CASE_WORDS.contains(&reference[2])
                && reference[3] == super::GENITIVE_CASE
                && matches!(reference[4], super::NUMBER_TYPE | super::BOOLEAN_TYPE)
            {
                for word in reference {
                    builder.push(word, false)?;
                }
                index = cursor;
                at_value = false;
                continue;
            }
        }

        // `fe` is a return mood only as the terminal word. It also occurs as
        // lexical dictionary vocabulary, so it must not enter the generic
        // grammar classifier used by dictionary key rendering.
        if honuc == super::MOOD_RETURN && !letters[index..].iter().any(|byte| is_letter(*byte)) {
            builder.push(honuc, true)?;
            at_value = true;
            continue;
        }

        match classify(honuc) {
            WordClass::Case | WordClass::Mood => {
                builder.push(honuc, true)?;
                // A case word closes a field, so a value follows it.
                at_value = true;
            }
            WordClass::DependentClause => {
                // A clause marker sets no boundary: a clause is a sub-sentence, not
                // a field. Its body starts a value, so `la` opens a value position
                // just as a case word does — otherwise a name at the start of a body
                // would not open, and a key spelling a mood word would be read as
                // that mood. `ko` closes the body and the next word resumes at a
                // value position for the same reason.
                builder.push(honuc, false)?;
                at_value = true;
            }
            _ => {
                builder.push(honuc, false)?;
                at_value = false;
            }
        }
    }

    Ok(builder.finish())
}

#[cfg(test)]
#[path = "text_encode/tests.rs"]
mod tests;
