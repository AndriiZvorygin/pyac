# Pyash English Rendering: Case-Type-Value Pattern

## Overview

This document explains how the dictionary volume is rendered into **Pyash English** — a structured, grammatical format that uses English keywords while following English word order conventions. This enables agents who don't know Pyac syntax to read and understand dictionary entries.

## The Core Pattern: `<case-marker> <type> <value>`

In Pyash English, grammatical phrases follow the pattern:

```
<case-marker> <type> <value>
```

Where:
- **case-marker**: indicates the grammatical case/role (subject, object, etc.)
- **type**: what kind of thing it is (word, number, text, etc.) — these are noun classes like "text", "number", "character", "word"
- **value**: the actual content/value

This follows **English prepositional word order** where case markers and prepositions come BEFORE their objects, unlike Pyac which uses postpositional patterns.

## JSON Representation of Sentences

When representing Pyash English sentences in JSON for agent interfaces, use this structure:

```json
{
  "as": {
    "text": "en"
  },
  "ob": {
    "text": "dictionary entry"
  },
  "be": "translation",
  "mood": "ya"
}
```

This represents the sentence: `as text "en" ob text "dictionary entry" be translation ya`

Key principles:
- **Top-level keys** are actual case markers (`as`, `ob`) and verbs (`be`)
- **Case marker values** are objects containing type (noun class) as key and value as the value
- **Verb values** are directly mapped to their noun class (e.g., `"be": "translation"`)
- **Mood** is a separate top-level field (e.g., `"mood": "ya"`) — it's distinct from the verb
- **No invented fields** like "forms", "type": "ryan", etc. — only use actual grammatical components

The mood (`ya`, `ksuh`, etc.) is always separate from the verb and gets its own top-level key.

## Glyph Pyac vs English Rendering Correspondence

### Entry Header Declaration

**Glyph Source:**
```
vi na tlat kwon ksuh
^^ ^^ ^^^^^^^^^ ^^^^
|  |     |       |
|  |     |       declarative-mood (ksuh)
|  |     COMPOUND WORD: "dictionary entry" (tlatkwon)
|  nominative-case (na)
key (vi)
```

**Important:** In Pyac, spaces are not meaningful! `tlat kwon` and `tlatkwon` are the same thing. The compound `tlatkwon` means "dictionary entry" — this is what's being declared in the entry header.

**English Rendering:**
```
su vi be dictionary-entry def
^^ ^^ ^^ ^^^^^^^^^^^^^^^ ^^^
|  |  |         |         |
|  |  |         |         declarative-mood (looked up from ksuh)
|  |  |         compound-word-english-equivalent (looked up from tlatkwon)
|  |  copula (hardcoded as "be")
|  key
case-marker (looked up from na -> "su")
```

**Note:** The renderer currently looks up `tlat` and `kwon` separately and renders them as "word dictionary", which is incorrect. Since `tlat kwon` is a compound word meaning "dictionary entry", it should be treated as one unit and rendered accordingly. This needs to be fixed in the renderer!

### Lexical Forms

**Glyph Source:**
```
zi.kyit.en.kyit.zi swih zi.kyit.hello_.kyit.zi ka ryan li
 ^^^^^^^^ ^^^^ ^^^^ ^^^^^^^^^^^ ^^^ ^^^^ ^^
 language  as   text    value      ob  translation end
```

**English Rendering:**
```
as text "en" ob text "hello_" be translation ya
 ^^^ ^^^^ ^^^^ ^^ ^^^^ ^^^^^^^ ^^^ ^^^^^^^^^ ^^^
 |   |    |    |  |   |       |   |         |
case type value case type value copula noun     end-marker
(as)  (text)("en")(ob)(text)("hello_")(be)(translation)(ya)
```

### Definitions

**Glyph Source:**
```
zi.kyit.en.kyit.zi swih zi.kyit.<DEFINITION>.kyit.zi ka do zron pwoh pcat nyif li
```

**English Rendering (BEFORE FIX - WRONG):**
```
as text "en" ob text "<DEF>" number zero by-index be definition ya
                         ^^^^^ ^^^^ ^^^^^^^
                         type  value case   ← postpositional (wrong!)
```

**English Rendering (AFTER FIX - CORRECT):**
```
as text "en" ob text "<DEF>" by-index number zero be definition ya
                            ^^^^^^^^ ^^^^^ ^^^^
                            case    type  value  ← prepositional (correct!)
```

## Key Grammar Terms and Their Mappings

The renderer looks up Pyac grammar words in the dictionary to get their English unique translations:

| Pyac Word | Unique Translation | Meaning | Notes |
|-----------|-------------------|---------|-------|
| `na` | `su` | subject case | Changed from "nom" to use full English term |
| `ka` | `ob` | object/accusative case | |
| `swih` | `as` | essive case | Used as preposition |
| `vi` | `be` | verb affix/copula | Changed from "verb-affx" to standard English term |
| `tlatkwon` | `dictionary-entry` | dictionary entry | **Compound word!** (tlat + kwon, spaces not meaningful) |
| `ksuh` | `def` | declarative mood | |
| `ryan` | `translation` | noun/complement | |
| `nwuk` | `unique` | uniqueness marker | |
| `li` | `ya` | end marker | |
| `pwoh` | `by-index` | sequence way case | Case marker for definition indices |
| `do` | `number` | type marker | For numeric values |
| `zron` | `zero` | value marker | Numeric value zero |

**Important Note on Compounds:** In Pyac, spaces are not meaningful. `tlatkwon` and `tlat kwon` are the same word. The compound `tlatkwon` means "dictionary entry" — this is what appears in entry headers to declare that we're defining a dictionary entry.

## Rendering Logic

The renderer (`crates/pyac/src/bin/pyac_dictionary/render_english.rs`):

1. **Builds a lookup table** mapping Pyac words to their English unique translations
2. **For each entry**, renders different line types:
   - Entry header (declaration)
   - Lexical forms
   - Unique forms  
   - Source links
   - Definitions (source glosses)
3. **Looks up grammar markers** from the dictionary instead of hardcoding them
4. **Arranges components** in `<case> <type> <value>` order following English grammar

## Recent Improvements

### Commit 5947c7e: Fixed Definition Word Order
Changed definition rendering from postpositional to prepositional:
- **Before:** `number zero by-index` (wrong - case after type/value)
- **After:** `by-index number zero` (correct - case before type/value)

### Commit ab90468: Updated na Unique Translation
Changed `na` (nominative case) unique from "nom" to "su":
- Uses full English term "subject" concept rather than abbreviation
- Renderer now looks up `na` instead of hardcoding "su"

### Commit ed23e1d: Updated vi Unique Translation  
Changed `vi` (verb affix) unique from "verb-affx" to "be":
- Uses standard English grammar term "be" (copula) rather than technical jargon

## Why This Matters

1. **Readability**: Agents who don't know Pyac can read dictionary entries
2. **Consistency**: Follows English grammar conventions (prepositional word order)
3. **Maintainability**: Grammar terms are looked up from dictionary, not hardcoded
4. **Round-trip fidelity**: The structured format preserves enough information for parsing back

## Usage

To render the dictionary into Pyash English:

```bash
cargo run --release --bin pyac-dictionary -- render-english kwon/reference.pyac
```

This outputs sharded files (`kwon/en/en_01.pya` through `en_05.pya`) containing all 64,621 entries in readable Pyash English format.

## Related Documentation

- `software-documentation/design-specification/pyac-vliw-dictionary.md` - Volume format specification
- `software-documentation/design-specification/27-pyash-vliw-isa.md` - Instruction set architecture
- `AGENTS.md` - Repository orientation and rules

## Pyac Key Parsing for Lookups

The `lookup-entry` command uses proper Pyac parsing (not string matching) to convert text keys into word codes:

### Implementation

Located in `crates/pyac/src/bin/pyac_dictionary/lookup_entry.rs`:

1. **Word Boundary Detection**: Uses `first_word_length()` from the glyph parser (based on lwonprom) to detect where words begin and end based on glyph shape (vowel/consonant patterns)
2. **Word Encoding**: Encodes each detected word using `word_code::encode()`
3. **Dictionary Lookup**: Looks up the resulting word codes directly in the dictionary index

### Why This Matters

- **Spaces are not meaningful in Pyac**: Both `"tlatkwon"` and `"tlat kwon"` parse to the same word codes
- **No string matching**: The implementation doesn't do naive text comparison or normalization
- **Proper Pyac semantics**: Uses the phonotactic rules encoded in the glyph parser

### Testing

Tests in `crates/pyac/tests/dictionary_gates/lookup.rs` prevent regressions:

- `glyph_parser_detects_compound_word_boundaries` - Verifies word boundary detection works
- `word_code_encodes_individual_words` - Verifies individual word encoding
- `spaces_not_meaningful_in_pyac_keys` - Verifies spaces don't affect parsing
- `lookup_entry_uses_proper_parsing` - Smoke test for required components

Run with: `cargo test --release --test dictionary_gates lookup`

### Example

```rust
// Parse "tlatkwon" into word codes
let text = b"tlatkwon";
let first_len = first_word_length(text)?;  // Returns 4 for "tlat"
let second_len = first_word_length(&text[first_len..])?;  // Returns 4 for "kwon"

// Encode each word
let tlat_code = word_code::encode("tlat")?;
let kwon_code = word_code::encode("kwon")?;

// Look up [tlat_code, kwon_code] in the dictionary
```

This ensures that compound words like `tlatkwon` (meaning "dictionary entry") are parsed correctly regardless of how they're written with or without spaces.

## Related Documentation

- [`software-documentation/design-specification/pyac-grammar-reference.md`](pyac-grammar-reference.md) — Compositional case grid, type markers, mood words, and the full 12-context × 3-axis table