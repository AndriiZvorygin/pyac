//! Score the branch-and-nesting complexity of Rust procedures.
//!
//! **complexity**, Pyac key `hze2t` (the profile file, `kwon/hze2t.pya`): this
//! tool measures one deterministic property of a procedure — how deeply its
//! control flow nests and how many branch points it has. It does not measure
//! how hard the code is to understand, which is a judgement and not something a
//! program can settle.
//!
//! The shape follows GNU `complexity`, which scores C as "a path-through-the-code
//! count, amplifying line counts by logic level nesting". `complexity` cannot
//! parse Rust, so this reimplements the measurement here. Calibration against the
//! installed tool (`complexity --scores`) established two things worth stating
//! because both were guessed wrong first:
//!
//! - its reporting column is `Score | ln-ct | nc-lns`, and on trivial input the
//!   Score saturates at 1 for every procedure. The figures that look like scores
//!   in a small file are the line count.
//! - nesting, not branch count, is what moves a procedure up its range. A 36-line
//!   procedure with two if/else ladders, a switch, and two loops scores 3, while
//!   any three-line procedure scores 1.
//!
//! So this reports branches, nesting depth, and statement count separately, and a
//! composite that weights depth. No claim is made that the composite equals GNU's
//! Score on Rust, because nothing can make it: the tool does not read Rust.
//!
//! Two figures are printed for a tree of changes, because they answer different
//! questions:
//!
//! - **per-procedure complexity** — the maximum over procedures. A single deeply
//!   nested function is where defects live.
//! - **variety** — the spread of those scores across every changed procedure. Two
//!   changes with the same mean and the same maximum can differ entirely: one
//!   concentrates complexity in one function, the other spreads it over twenty.
//!
//! ## usage
//!
//! ```text
//! pyac-complexity <file.rs> [file.rs...]
//! pyac-complexity --summary <file.rs> [file.rs...]
//! ```

use std::collections::BTreeMap;

/// Weight applied per nesting level, following GNU `complexity`'s default
/// `--nesting-penalty`.
const NESTING_PENALTY: usize = 3;

/// The measurement for one procedure.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProcedureComplexity {
    name: String,
    path: String,
    line: usize,
    branches: usize,
    nesting_depth: usize,
    statement_lines: usize,
}

impl ProcedureComplexity {
    /// The composite score: nesting weighted, branches added flat.
    fn tell_of_part(&self) -> usize {
        NESTING_PENALTY * self.nesting_depth + self.branches
    }
}

/// Remove comments and string/char literals so a keyword inside text is not
/// mistaken for control flow.
fn form_word_line(line: &str) -> String {
    let characters: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '/' && characters.get(index + 1) == Some(&'/') {
            break;
        }
        if character == '"' {
            out.push_str("\"\"");
            index += 1;
            while index < characters.len() {
                if characters[index] == '\\' {
                    index += 2;
                    continue;
                }
                if characters[index] == '"' {
                    break;
                }
                index += 1;
            }
            index += 1;
            continue;
        }
        out.push(character);
        index += 1;
    }
    out
}

/// Split a line into identifier-like words, so `if` can be told from `iffy`.
fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for character in line.chars() {
        if character.is_alphanumeric() || character == '_' {
            current.push(character);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Count branches, nesting depth, and statement lines in a procedure body.
///
/// Nesting is counted by walking the braces character by character. An earlier
/// version tried to reason per line — subtracting a leading `}` before adding
/// the line's own `{` — and under-counted wherever a line both closes and opens
/// (`.ok_or_else(|| {`, a closure on a line that also ends one). Counting the
/// characters in order has no such case, and matches a naive brace walk exactly.
fn tell_of_word_line(body: &[String]) -> (usize, usize, usize) {
    let mut branches = 0;
    let mut statement_lines = 0;
    let mut depth: usize = 0;
    let mut max_depth = 0;

    // The signature line opens the procedure; its brace is not a nest inside it.
    let mut lines = body.iter();
    let Some(_signature) = lines.next() else {
        return (0, 0, 0);
    };

    for raw in lines {
        let line = form_word_line(raw);
        let stripped = line.trim();
        if stripped.is_empty() {
            continue;
        }

        let braces_only = stripped.chars().all(|c| c == '{' || c == '}' || c == ';');
        if !braces_only {
            statement_lines += 1;
            for word in words(stripped) {
                if matches!(
                    word.as_str(),
                    "if" | "else" | "match" | "for" | "while" | "loop"
                ) {
                    branches += 1;
                }
            }
            branches += stripped.matches("=>").count();
            branches += stripped.matches("&&").count() + stripped.matches("||").count();
        }

        for character in line.chars() {
            match character {
                '{' => {
                    depth += 1;
                    max_depth = max_depth.max(depth);
                }
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }

    (branches, max_depth, statement_lines)
}

/// Is this line the start of a procedure, and if so what is it called?
fn procedure_name(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    for qualifier in ["pub(crate)", "pub(super)", "pub", "const", "async", "unsafe"] {
        if let Some(rest) = trimmed.strip_prefix(qualifier) {
            let rest = rest.trim_start();
            if let Some(name) = procedure_name(rest) {
                return Some(name);
            }
        }
    }
    let rest = trimmed.strip_prefix("fn ")?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

/// Every procedure in one file.
fn read_word_line(path: &str, source: &str) -> Vec<ProcedureComplexity> {
    let mut procedures = Vec::new();
    let mut current: Option<(String, usize, Vec<String>)> = None;
    let mut depth: isize = 0;
    let mut opened = false;

    for (index, line) in source.lines().enumerate() {
        if current.is_none()
            && let Some(name) = procedure_name(line) {
                current = Some((name, index + 1, Vec::new()));
                depth = 0;
                opened = false;
            }
        if current.is_none() {
            continue;
        }
        let entry = current.as_mut().expect("procedure was just opened");
        entry.2.push(line.to_owned());
        depth += line.matches('{').count() as isize - line.matches('}').count() as isize;
        if line.contains('{') {
            opened = true;
        }
        if opened && depth <= 0 {
            let (name, start, body) = current.take().expect("procedure was just opened");
            let (branches, nesting_depth, statement_lines) = tell_of_word_line(&body);
            procedures.push(ProcedureComplexity {
                name,
                path: path.to_owned(),
                line: start,
                branches,
                nesting_depth,
                statement_lines,
            });
        }
    }
    procedures
}

/// The spread of complexity across all changed procedures.
///
/// Two changes can share a mean and differ completely: one dense function against
/// the same total spread over twenty. The variety figure is what distinguishes
/// them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ComplexityVariety {
    procedure_count: usize,
    mean: f64,
    max: usize,
    median: usize,
    /// How far the top decile sits above the median — concentration.
    concentration: f64,
}

fn tell_of_group_part(composites: &[usize]) -> ComplexityVariety {
    let mut scores = composites.to_vec();
    scores.sort_unstable();
    let procedure_count = scores.len();
    if procedure_count == 0 {
        return ComplexityVariety {
            procedure_count: 0,
            mean: 0.0,
            max: 0,
            median: 0,
            concentration: 0.0,
        };
    }
    let total: usize = scores.iter().sum();
    let mean = total as f64 / procedure_count as f64;
    let median = scores[procedure_count / 2];
    let top_index = ((procedure_count as f64) * 0.9) as usize;
    let top = scores[top_index.min(procedure_count - 1)];
    let concentration = if median == 0 {
        top as f64
    } else {
        top as f64 / median as f64
    };
    ComplexityVariety {
        procedure_count,
        mean,
        max: scores[procedure_count - 1],
        median,
        concentration,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let summary_only = arguments.first().is_some_and(|first| first == "--summary");
    let paths: Vec<&String> = arguments
        .iter()
        .filter(|argument| *argument != "--summary")
        .collect();
    if paths.is_empty() {
        return Err("usage: pyac-complexity [--summary] <file.rs>...".into());
    }

    let mut procedures = Vec::new();
    let mut lines_by_path: BTreeMap<String, usize> = BTreeMap::new();
    for path in paths {
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("{path}: {error}"))?;
        lines_by_path.insert((*path).clone(), source.lines().count());
        procedures.extend(read_word_line(path, &source));
    }

    if procedures.is_empty() {
        println!("no procedures scored");
        return Ok(());
    }

    procedures.sort_by(|left, right| right.tell_of_part().cmp(&left.tell_of_part()));

    if !summary_only {
        println!(
            "{:>11} {:>5} {:>6} {:>5}  name  (file:line)",
            "nest+branch", "depth", "branch", "stmts"
        );
        for procedure in &procedures {
            println!(
                "{:>11} {:>5} {:>6} {:>5}  {}  ({}:{})",
                procedure.tell_of_part(),
                procedure.nesting_depth,
                procedure.branches,
                procedure.statement_lines,
                procedure.name,
                procedure.path,
                procedure.line
            );
        }
        println!();
    }

    let composites: Vec<usize> = procedures.iter().map(|p| p.tell_of_part()).collect();
    let variety = tell_of_group_part(&composites);
    let total_lines: usize = lines_by_path.values().sum();
    let mean_depth =
        procedures.iter().map(|p| p.nesting_depth).sum::<usize>() as f64
            / procedures.len() as f64;

    println!("procedures             {}", variety.procedure_count);
    println!("total lines            {total_lines}");
    println!("mean depth             {mean_depth:.1}");
    println!(
        "max depth              {}",
        procedures.iter().map(|p| p.nesting_depth).max().unwrap_or(0)
    );
    println!("mean composite         {:.1}", variety.mean);
    println!("median composite       {}", variety.median);
    println!("highest composite      {}", variety.max);
    println!(
        "concentration          {:.2}   (top decile / median; high means one) ",
        variety.concentration
    );
    println!("                        (procedure carries the complexity)");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nesting_ranks_above_a_flat_procedure_of_the_same_length() {
        let flat = "fn flat() {\n    x;\n    x;\n    x;\n}\n";
        let nested = "fn nested() {\n    if a {\n        if b {\n            if c {\n                x;\n            }\n        }\n    }\n}\n";

        let flat_procedures = read_word_line("flat.rs", flat);
        let nested_procedures = read_word_line("nested.rs", nested);

        assert_eq!(flat_procedures.len(), 1);
        assert_eq!(nested_procedures.len(), 1);
        assert_eq!(
            flat_procedures[0].nesting_depth, 0,
            "a procedure with no block of its own has no nesting"
        );
        assert_eq!(nested_procedures[0].nesting_depth, 3);
        assert!(
            nested_procedures[0].tell_of_part() > flat_procedures[0].tell_of_part(),
            "nesting is what this metric weights, not length"
        );
    }

    #[test]
    fn a_keyword_inside_a_string_or_comment_is_not_control_flow() {
        let source = "fn example() {\n    // if this comment counted we would be wrong\n    let text = \"if while for\";\n    x;\n}\n";

        let procedures = read_word_line("example.rs", source);

        assert_eq!(procedures[0].branches, 0);
    }

    #[test]
    fn every_procedure_is_scored_even_when_the_file_has_several() {
        let source = "fn first() {\n    x;\n}\n\nfn second() {\n    if a {\n        x;\n    }\n}\n";

        let procedures = read_word_line("pair.rs", source);

        let names: Vec<&str> = procedures.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["first", "second"]);
        assert_eq!(procedures[0].branches, 0);
        assert_eq!(procedures[1].branches, 1);
    }

    #[test]
    fn variety_separates_unitOne_dense_procedure_from_many_simple_ones() {
        // Same mean, different shape: [0, 0, 0, 12] and [3, 3, 3, 3].
        let concentrated = tell_of_group_part(&[0, 0, 0, 12]);
        let spread = tell_of_group_part(&[3, 3, 3, 3]);

        assert!((concentrated.mean - spread.mean).abs() < f64::EPSILON);
        assert_eq!(concentrated.max, 12);
        assert_eq!(spread.max, 3);
        assert!(
            concentrated.concentration > spread.concentration,
            "the concentrated tree must report a higher concentration: \
             {concentrated:?} vs {spread:?}"
        );
    }

    #[test]
    fn a_qualified_name_still_yields_the_procedure_name() {
        assert_eq!(procedure_name("pub(crate) fn hidden() {").as_deref(), Some("hidden"));
        assert_eq!(procedure_name("    pub fn visible() {").as_deref(), Some("visible"));
        assert_eq!(procedure_name("fn plain() {").as_deref(), Some("plain"));
        assert_eq!(procedure_name("let x = 1;"), None);
    }
}
