# Signature-Based Function Naming Convention

## The Rule

A Rust function name must be the **Pyash English version of its Pyac operation signature**, not a bare verb.

The signature carries:
- Argument noun classes and grammatical cases (inputs)
- Result noun classes (outputs, if any)
- The operation verb
- The mood

The function name must say all of this, rendered in English through the dictionary lookup.

## Why

A bare verb like `convert` or `examine` doesn't tell you:
- What argument cases it expects
- What noun classes it accepts
- What mood it operates in

The full signature rendering gives you the complete dispatch contract in readable English.

## Example

Given a Pyac operation signature with:
- Verb: `tyac` (convert)
- Mood: `tu` (deontic)
- Argument: accusative case (`ka`) with noun class `la`

The Pyash English name would be:
```
accusative dependent_clause_marker convert deontic
```

Not just:
```
convert
```

## Implementation

### The Naming Function

```rust
pub fn signature_to_pyash_english(
    signature: &OperationSignature,
    lookup: &HashMap<String, String>,
) -> String
```

This function:
1. Builds the signature sentence words using `signatureMark_sentence_words`
2. Looks up each Pyac word in the dictionary
3. Replaces it with its English translation (or keeps the Pyac spelling if not found)
4. Joins the parts with spaces

### The Validation Function

```rust
pub fn validate_function_name_against_signature(
    function_name: &str,
    signature: &OperationSignature,
    lookup: &HashMap<String, String>,
) -> Result<(), String>
```

This function checks that a function name contains all the expected components from its signature. It's used by the naming convention guard test to ensure compliance.

## Testing

The convention is enforced by tests in `crates/pyac/tests/vocabulary_naming.rs`:

- `function_names_are_pyash_english_signature_renderings` — verifies the naming function produces readable English
- `validate_function_name_against_signature_works` — verifies the validation function catches missing components

## Dictionary Lookup

The lookup table maps Pyac spellings to their English translations. It's built from:
1. **Unique translations** (preferred) — the disambiguating English handle
2. **Translations** — fallback if no unique translation exists

Words not found in the dictionary keep their Pyac spelling as a fallback.

## Relationship to Existing Conventions

This convention extends the existing rule that identifiers are English, not Pyac spellings. The difference is:

- **Old rule**: Use English words, put Pyac spelling in doc comments
- **New rule**: Use the full Pyash English rendering of the operation signature

Both rules work together. The new rule is more specific: it tells you *which* English words to use and in what order.

## When to Apply

Apply this convention when:
- Writing a Rust function that implements a Pyac operation
- The function has an associated `OperationSignature`
- You want the function name to be self-documenting about its dispatch contract

Don't apply it when:
- The function is a helper or utility with no Pyac signature
- The function is internal and not part of the public API

## Migration

Existing functions with bare verb names should be renamed to include their full signature rendering. This makes the code more readable and self-documenting.

The validation function can help identify which functions need renaming by checking their current names against their signatures.