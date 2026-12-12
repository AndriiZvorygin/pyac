---
name: pyac-vocabulary
description: Work with the Pyac dictionary — its glyph source files, compiled volume, and VLIW word/quote/vector encoding. Use when adding an entry, changing source parsing, touching the volume format, or debugging a round trip.
---

# Working with the Pyac vocabulary

> **This is plain Markdown, not a harness plugin.** The frontmatter above is
> optional metadata for tools that read it; nothing here depends on a particular
> agent harness. Read it directly, or point any agent at `skills/README.md`.
> The repository is the source of truth; the skill is a reading path through it.

The vocabulary is a **67 MiB volume** (`dictionary/reference.pyac`) compiled from
glyph source files in `dictionary/`. It is stored as a regular Git binary blob,
below GitHub's 100 MiB per-file limit. Keep future versions out of Git LFS; older
commits may still contain historical LFS pointers. Rust is normative, and the glyph
files are the authored build input.

## The three invariants

1. **A word's identity is its spelling.** A WordNet sense id (`n:06321935-n`), a
   SUMO concept, or an English surface is a *citation*, never a key. Sense ids
   renumber between releases; the volume already holds ids from two generations.
   Never build a lookup keyed on a sense id.
2. **The volume is a build artifact.** It is reproducible from the glyph files and is
   the gate on every change: `compile` must reproduce it byte for byte.
3. **Decode is algorithmic.** Words come from the word codec (`word_code`), record
   kinds from semantic predicates and field cases, text from quote extents. If your change needs a
   lookup table, it is wrong — that is why the language-name field stays an ISO
   code inside a text quote, not a vocabulary word.

## Glyph source

The checked-in `.pya` tree is the source of truth. Each entry is declared once;
ownerless rows follow until the next declaration. The source tree round-trips the
whole volume byte-identically:

```sh
# glyph form
cargo run --release --bin pyac-dictionary -- apportion-to-glyph dictionary/reference.pyac /tmp/dictionary-parts
cargo run --release --bin pyac-dictionary -- compile-from-glyph /tmp/dictionary-parts /tmp/r.pyac
cmp /tmp/r.pyac dictionary/reference.pyac
```

## The commands you will use

```sh
# regenerate the volume from glyph files, then verify
cargo run --release --bin pyac-dictionary -- compile-from-glyph dictionary /tmp/v.pyac
cargo run --release --bin pyac-dictionary -- verify  /tmp/v.pyac

# regenerate glyph files after editing the volume
cargo run --release --bin pyac-dictionary -- apportion-to-glyph dictionary/reference.pyac dictionary

# what the volume says
cargo run --release --bin pyac-dictionary -- search-dictionaryEntry dictionary/reference.pyac fr "…"
cargo run --release --bin pyac-dictionary -- entry   dictionary/reference.pyac 0x253e

# the volume back to source, and back again: both byte-identical
cargo run --release --bin pyac-dictionary -- decode-to-glyph dictionary/reference.pyac /tmp/back.pya
cargo run --release --bin pyac-dictionary -- compile-from-glyph /tmp/back.pya /tmp/back.pyac
```

There is no JSON form of the dictionary: the source *is* the intermediate form.

The dictionary gates **skip** when no volume is present, so a clean clone is
green. Point them at the real volume to run the strong checks:

```sh
PYAC_REFERENCE_VOLUME=dictionary/reference.pyac cargo test --release
```

## The record grammar

A declaration opens an entry; ownerless data rows follow. A declaration uses
`tlat kwon`; each data row ends with the predicate that names its type:

```
<key> na tlat kwon ksuh
<language text> swih <surface text> ka ryan li
<alternate Pyac key vector> ka tlat hfam li
wo <grammatical-form word> ka hgaf hfam li
```

The supported row predicates and fields are:

| predicate | fields | record |
| --- | --- | --- |
| `ryan` | language text `swih`, surface text `ka` | translation |
| `tlat hfam` | alternate Pyac key vector `ka` | word form |
| `hgaf hfam` | typed word root `wo <root>` with accusative `ka` | grammatical-form link; indexed as a Pyac spelling |
| `rwoc hl6n` | dataset, release, identifier, relation | source link or key reference |
| `pcat nyif` | source gloss fields or `la … ko` clause | definition |
| `hxik pfun` | component key vector `so` | component |
| `cwas twot` | task key vector `mwah` | task |
| `nyak srim` | Pyash signature clause in `so`; optional Rust source path in `yu` | operation signature |
| `tlic ksik` | output noun class followed by `swih tlic ksik` inside the signature clause | operation result |

The signature clause writes each argument's typed Pyac words followed by its
case suffix. An output noun class, when present, is followed by `swih tlic ksik`
before the operation verb and mood. A leading `wo` quotes a typed run when its
words include grammar; it is framing syntax and is removed by the decoder. A
case word belongs only in the suffix, never inside a noun class. Do not add
separate argument-label, argument-description, or result rows: the clause names
each dispatch input and output.

Case words: `na` nominative, `ka` accusative, `swih` essive, `so` source, `ma`
destination, `yu` instrumental, `mwah` comitative. Data rows end in `li`.

Mirror grammar and lexical form links: the grammar token's entry has a
`tlat hfam` row targeting the lexical key with `ka`; the lexical entry has
`wo <token> ka hgaf hfam li` back to the token. Both forms are indexed, so a
lookup by either Pyac spelling can find the other entry and its source citations.
When a runtime grammar token is added, identify its lexical root from the local
dictionary concept and mirror both rows. Update the complete runtime grammar
inventory gate in `crates/pyac/tests/dictionary_gates/glyph.rs`; it covers
sentence cases, moods, clause markers, and runtime number/type/structure
markers. Source-gloss citation positions use the Sequence way case `pwoh`; the
codec has no synthetic `c3` case.

The broader grammar-atom inventory uses the same trailing-underscore marker as
`pyac_linker::is_grammar`. Audit new candidates with
`cargo run --release -p pyac --example link_grammar_roots -- audit dictionary`.
For a generated source pass, use `apply` with a separate output directory,
review the glyph diff, compile it, then apportion the volume and check the
source round-trip before copying the shards into `dictionary/`. The script
preserves existing explicit links and reports any grammar atom without a
resolved root rather than writing a partial source set.

Grammar versus root is decided **algorithmically by glyph shape**, not by an
enumeration: 2-3 glyphs are short grammar, 4-5 glyphs ending in `h` are long
grammar, 4-5 glyphs starting with `h` are short root, anything else is a long
root. This is the legacy C `code_ACC_type` rule, reproduced in Rust as
`pyac_vliw_core::word_code::classify`; the `pyac::word_category` module
delegates to it. The trailing-underscore marker is a separate convention that
marks an *English gloss* as a grammatical lexeme for linking; the shape rule
classifies the *Pyac spelling* at the codec level. See
`software-documentation/design-specification/27-pyash-vliw-isa.md` section 4.1.2.

## Values

**Text** is a quote headed by `0x0e1d` and followed by a UTF-16 unit count and
payload. The legacy source form is `zi.kyit.<payload>.kyit.zi`; a literal
`.kyit.zi` inside it uses its existing backslash escape. New source may use the
readable `tyeh "..."` spelling with JSON-style escapes. Both source forms encode
the same quote; `tyeh` adds no binary word. Text of **15 or more UTF-16 units**
spills into *raw continuation codelets* where all sixteen slots are payload (no
summary word).

**Numbers are not `zi` frames.** They are decimal digit words after a width word:
`do` 16-bit, `po` 8-bit, `pu` 32-bit, `tl6h` 64-bit; `tc6h` marks signed, `fyih`
marks float. `dohyiktyut` is **twelve** (decimal), not eight (base 6).

**Vectors** are `ve <count> <lanes…>`: `ve` is uint16, `pu ve` uint32,
`tc6h pu ve` int32, `fyih pu ve` float32. A wide lane is little-endian, low word
first. Two, three, four, eight and sixteen lanes use a fixed-thickness header;
other lengths carry an explicit count.

**A key that spells a grammar word** (`li`, `na`, `ve`, `pu`, …) is word-quoted:
`wo` emits no word and marks the next root as data, so key `na` is
`wo na na` — key, then the closing `na`.

## Unique translations: atoms vs compounds

**Atoms carry the general sense; compounds carry the specific sense.** One
concept-sense names one meaning. Two entries citing the same exact-sense is a
duplicate entry, full stop.

### The algorithm for resolving citation conflicts

When the `citations` gate reports two entries sharing a WordNet sense:

1. **Identify which entry is the atom and which is the compound** (one's words
   are a contiguous run inside the other's).
2. **The atom keeps the citation.** It owns the general concept.
3. **The compound loses the citation.** Its specific meaning is a different
   concept. Either it has its own distinct WordNet sense (find and use it), or
   it has no exact-sense link at all. Never let a compound claim its atom's
   sense.
4. **Unrelated collisions** (neither is built from the other) are always data
   errors — fix by correcting or removing the wrong citation.

### Worked examples

| Atom | Compound | Shared Sense | Resolution |
|------|----------|-------------|------------|
| `dran` ("administration") | `dwat dran` ("medication administration") | n:00696243-n | Atom keeps; compound removes citation |
| `hpuk` ("published written work") | `plun hpuk` ("blue book") | n:06422547-n | Atom keeps; compound removes citation |
| `hcas` ("house") | `hbet dran` ("gambling-house management") | n:08398027-n | Unrelated collision — compound had wrong citation entirely; replaced with SUMO link |

### Why this matters

Repeated violations have required manual audit passes and caused compile
failures when incorrect citations were removed without checking atindex
references in definitions. Always check whether any definition references the
source link by index before removing a citation row. If it does, replace the
citation with an equivalent non-WordNet link (e.g., SUMO) rather than deleting
the row outright.

## Traps that have already cost time

- **A payload word can look like a vocabulary word.** The codec is total over
  glyph shapes, so `0x0068` spells `hciEm`; inside a text quote it is `h`.
  Never classify a word without its quote extent.
- **Boundary polarity.** The writer marks boundaries *positively* in a sentence's
  final codelet and *negatively* in earlier ones (`slot_is_boundary`).
- **`wo` is a key quote only where a key begins with a grammar word.** It does not
  change the key's spelling.
- **A key is data.** It never carries a boundary, whatever its class; only the
  closing `na` closes the name.
- **Glyph rows are VLIW sentences.** Keep values, cases, predicates, and moods in
  their authored order; the codec handles codelet packing.
- **`ve` runs are decimal.** `10590` is a number, not hex; `0x`-prefixed is hex.
- **`cargo test` does not build benches or examples.** Run
  `cargo build --release --all-targets` and `cargo bench -p pyac --no-run`.

## Searching for and adding a compound

Search existing translations and definitions before choosing compound atoms:

```sh
pyac dict search for en "computer address"
pyac dict search for en "email address"
```

Search results show exact phrase matches and per-term candidates with their
linked glosses. This is lexical evidence; it does not infer ontology relations.

Add a compound using canonical atoms, an English form, at least one versioned
concept link, and an exact linked source gloss:

```sh
pyac dict add compound from pyac "atom atom" as en "surface" \
  link wordnet "release" "n:12345678-n" exact-sense \
  gloss en wordnet "release" "n:12345678-n" "exact source gloss"
```

Repeat `form`, `link`, and `gloss` cases to add aliases and citations. The Rust
CLI verifies each atom has a canonical entry, chooses the numbered glyph layer,
inserts the new entry in canonical order, and regenerates the volume and index.
It checks that recompiling the generated glyph source reproduces both proposed
artifacts byte-for-byte before writing them.

## Where the rules live

| question | file |
|---|---|
| which identifier names the naming gate accepts, and which reflex words are blocked | `skills/pyac-vocabulary/gate-safe-names.md` |
| the instruction set, word classes, quote framing | `software-documentation/design-specification/27-pyash-vliw-isa.md` |
| the volume format, record kinds, indexes | `software-documentation/design-specification/pyac-vliw-dictionary.md` |
| the pack + catalog pair | `software-documentation/design-specification/pyac-vliw-database.md` |
| decoding and dispatch | `software-documentation/design-specification/pyash-vliw-decode-and-dispatch.md` |
| where the vocabulary's evidence comes from | `dictionary/SOURCES.md` |
| the word codec and glyph packing | `crates/pyac-vliw-core/src/semantics_runtime/word_code.rs` |
| the record encoder | `crates/pyac/src/dictionary/wire.rs` |
| the record decoder | `crates/pyac/src/dictionary/decode.rs` |
| the tablet parser (glyph text → codelets) | `crates/pyac-vliw-core/src/semantics_runtime/text_encode.rs` |
| Pyac grammar: cases, type markers, compositional case grid | `software-documentation/design-specification/pyac-grammar-reference.md` |
