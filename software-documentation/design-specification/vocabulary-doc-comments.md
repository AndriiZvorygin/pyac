# Vocabulary Doc Comment Convention

## The Rule

Every Rust function that implements a vocabulary operation must carry a doc comment
(`///`) that names the Pyac compound it implements, with its dictionary identifier
spelling and definition.

## Format

```rust
/// **english-concept**, Pyac identifier `pyac-spelling` (citation):
/// *"dictionary definition"*. One-sentence description of what this function does.
pub fn function_name(...) -> ... {
```

### Components

1. **English concept** in bold: the grounded word or compound that names the operation
2. **Pyac identifier spelling** in backticks: the actual Pyac word(s) that are the
   dictionary key (e.g. `jlin`, `hkom tyac`, `psec bwit`)
3. **Citation** in parentheses: source reference (e.g. `Open English WordNet 2025
   \`n:06364852-n\``, `pyash dict from pyac "hkom tyac"`)
4. **Dictionary definition** in italics: the unique translation or definition from
   the volume
5. **One-sentence description**: what this specific function does (not a restatement
   of the definition)

## Examples

### Single-word concept

```rust
/// **spelling**, Pyac identifier `jlin` (Open English WordNet 2025
/// `n:06364852-n`): *"forming words with letters according to the principles
/// underlying accepted usage"*. Decodes a Pyac identifier (array of u16 word codes)
/// into its space-separated spelling string.
pub fn key_spelling(key: &[u16]) -> String {
```

### Compound concept

```rust
/// **dictionary-entry**, Pyac compound `kwon tyac` (`pyash dict from pyac
/// "kwon tyac"`): *"the entry in a dictionary of information about a word"*.
/// Reads the full dictionary entry for one identifier.
pub fn read_dictionaryEntry(identifier: &Identifier) -> Result<Entry, ReadError> {
```

### Operation with verb

```rust
/// **examine**, Pyac identifier `hzi7n` (`pyash dict from pyac hzi7n`):
/// *"consider in detail and subject to analysis"*. Runs the diagnostic checks
/// and returns the verification report.
pub fn examine(volume: &Volume) -> Report {
```

## Why

1. **Vocabulary grounding**: The doc comment is the only place where the Pyac
   identifier appears next to the English name. Without it, a reader sees
   `key_spelling` but cannot tell which dictionary entry it implements.

2. **API documentation**: Rust's `///` comments compile to rustdoc. When you run
   `cargo doc`, the Pyac identifier and definition appear in the generated HTML,
   making the API self-documenting.

3. **Disambiguation**: A word may have multiple senses in the dictionary. The doc
   comment pins down which sense this function implements by carrying the unique
   translation and citation.

4. **Audit trail**: The doc comment is the evidence that the function name was
   chosen from grounded vocabulary. A function with no doc comment naming its
   Pyac compound is a function whose vocabulary grounding is unverified.

## Where it goes

- **First use in the file**: The doc comment goes on the first function that uses
  the concept, not on every occurrence. Subsequent functions in the same file may
  reference it without repeating the full grounding.

- **Not on test helpers**: Test functions that exercise a concept do not need their
  own grounding comment. The function under test carries it.

- **Not on internal helpers**: Private helper functions that are implementation
  details do not need grounding comments unless they themselves implement a
  vocabulary concept.

## Verification

To verify that a function's doc comment is grounded:

```sh
cargo run --release --bin pyac-dictionary -- grounding kwon <concept-word>
```

If the verdict is `grounded`, the doc comment is valid. If `un-grounded`, the
function name or the doc comment's concept word needs to change.

## Related

- [`signature-naming-convention.md`](signature-naming-convention.md): The rule
  that function names must be the Pyash English version of their Pyac operation
  signature, not a bare verb.
- [`AGENTS.md`](../../../AGENTS.md): The trap about `render` being chosen by eye
  and now being `decode` (`hkom tyac`).
- [`rename-decisions.md`](../notes/strata/rename-decisions.md): The tally of
  established word replacements for the vocabulary rename loop.
