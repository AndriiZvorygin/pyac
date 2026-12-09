//! Glyph source file I/O for sequential collections.
//!
//! Named after `rwoc slis` ("serialise", unique translation).
//! Pyac key: `rwoc slis`. Dictionary lookup: *the act of putting things in a
//! sequential arrangement*.
//!
//! Parses and renders `.pya` files in the format:
//! ```text
//! su <name> be rwoc def
//! ob text "hello" from num 1 be text ya
//! ob number 42 from num 2 be number ya
//! prah
//! ```

use super::{Sequential, SequentialElement, SequentialPayload};
use std::fmt::Write as _;

/// Parse a sequential from glyph source text.
///
/// Expected format:
/// - Header line: `su <name> be rwoc def`
/// - Entry lines: `ob <type> "<value>" from num <ordinal> be <type> ya`
///   or for numbers: `ob number <N> from num <ordinal> be number ya`
/// - Terminator: `prah`
pub fn sequential_parser(source: &str) -> Result<Sequential, SequentialParseError> {
    let mut lines = source.lines();

    // Parse header
    let header = lines
        .next()
        .ok_or(SequentialParseError::MissingHeader)?
        .trim();

    if !header.ends_with(" be rwoc def") {
        return Err(SequentialParseError::InvalidHeader(header.to_string()));
    }

    // Extract name: "su <name> be rwoc def"
    let after_su = header
        .strip_prefix("su ")
        .ok_or_else(|| SequentialParseError::InvalidHeader(header.to_string()))?;
    let before_be = after_su
        .strip_suffix(" be rwoc def")
        .ok_or_else(|| SequentialParseError::InvalidHeader(header.to_string()))?;
    let name = before_be.trim().to_string();

    if name.is_empty() {
        return Err(SequentialParseError::EmptyName);
    }

    let mut seq = Sequential::new(name);

    // Parse entries until prah
    for (line_num, line) in lines.enumerate() {
        let trimmed = line.trim();

        if trimmed == "prah" {
            break;
        }

        if trimmed.is_empty() {
            continue;
        }

        let element = read_dictionaryEntry(trimmed)
            .ok_or_else(|| SequentialParseError::InvalidEntry(line_num + 2, trimmed.to_string()))?;

        seq.push(element.payload);
    }

    Ok(seq)
}

/// Parse a single entry line.
fn read_dictionaryEntry(line: &str) -> Option<SequentialElement> {
    // Format: ob <type> <value> from num <ordinal> be <type> ya
    // or:     ob text "..." from num N be text ya
    // or:     ob number N from num N be number ya

    let after_ob = line.strip_prefix("ob ")?;

    // Find " from num " separator
    let (payload_part, ordinal_part) = after_ob.split_once(" from num ")?;
    let ordinal_str = ordinal_part
        .split_whitespace()
        .next()?;
    let ordinal: u32 = ordinal_str.parse().ok()?;

    // Parse payload type and value
    let mut parts = payload_part.splitn(2, ' ');
    let type_tag = parts.next()?;
    let value_raw = parts.next()?;

    let payload = match type_tag {
        "text" | "filename" | "name" => {
            // Value is quoted: "..."
            let value = value_raw.trim();
            if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
                let inner = &value[1..value.len() - 1];
                match type_tag {
                    "text" => SequentialPayload::Text(inner.to_string()),
                    "filename" => SequentialPayload::Filename(inner.to_string()),
                    "name" => SequentialPayload::Name(inner.to_string()),
                    _ => unreachable!(),
                }
            } else {
                return None;
            }
        }
        "number" => {
            let n: u16 = value_raw.trim().parse().ok()?;
            SequentialPayload::Number(n)
        }
        "number32" => {
            let n: u32 = value_raw.trim().parse().ok()?;
            SequentialPayload::Number32(n)
        }
        "boolean" => {
            let b = match value_raw.trim() {
                "true" => true,
                "false" => false,
                _ => return None,
            };
            SequentialPayload::Boolean(b)
        }
        _ => return None,
    };

    Some(SequentialElement { ordinal, payload })
}

/// Render a sequential to glyph source text.
pub fn render_sequential(seq: &Sequential) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "su {} be rwoc def", seq.name());

    for elem in seq.iter() {
        match &elem.payload {
            SequentialPayload::Text(s) => {
                let _ = writeln!(
                    out,
                    "ob text \"{}\" from num {} be text ya",
                    s, elem.ordinal
                );
            }
            SequentialPayload::Filename(s) => {
                let _ = writeln!(
                    out,
                    "ob filename \"{}\" from num {} be filename ya",
                    s, elem.ordinal
                );
            }
            SequentialPayload::Name(s) => {
                let _ = writeln!(
                    out,
                    "ob name \"{}\" from num {} be name ya",
                    s, elem.ordinal
                );
            }
            SequentialPayload::Number(n) => {
                let _ = writeln!(out, "ob number {} from num {} be number ya", n, elem.ordinal);
            }
            SequentialPayload::Number32(n) => {
                let _ = writeln!(
                    out,
                    "ob number32 {} from num {} be number32 ya",
                    n, elem.ordinal
                );
            }
            SequentialPayload::Boolean(b) => {
                let _ = writeln!(
                    out,
                    "ob boolean {} from num {} be boolean ya",
                    b, elem.ordinal
                );
            }
            SequentialPayload::Map(_) => {
                // Map payloads are not yet supported in file I/O
                let _ = writeln!(
                    out,
                    "ob map \"{{...}}\" from num {} be map ya",
                    elem.ordinal
                );
            }
        }
    }

    let _ = write!(out, "prah");
    out
}

/// Errors that can occur when parsing a sequential file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequentialParseError {
    MissingHeader,
    InvalidHeader(String),
    EmptyName,
    InvalidEntry(usize, String),
}

impl std::fmt::Display for SequentialParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingHeader => write!(f, "missing header line"),
            Self::InvalidHeader(h) => write!(f, "invalid header: {}", h),
            Self::EmptyName => write!(f, "empty sequential name"),
            Self::InvalidEntry(line, content) => {
                write!(f, "invalid entry at line {}: {}", line, content)
            }
        }
    }
}

impl std::error::Error for SequentialParseError {}