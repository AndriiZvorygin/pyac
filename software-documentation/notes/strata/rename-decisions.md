# Rename decision tally

Established word replacements from rename commits. Use this to avoid re-inventing
and to see what patterns are already working.

## Established replacements

| ungrounded word | grounded replacement | example commit | definition |
|----------------|---------------------|----------------|------------|
| `spell` | `spelling` | `ce07904`, `1488078`, `5d66cf0`, `cc88f10`, `ac2a0e8` | "forming words with letters according to the principles underlying accepted usage" (key 26741) |
| `entry` | `dictionaryEntry` | `30482f2`, `7087507`, `9fa64cd`, `920372d`, `371f3a9`, `5f7fa06`, `70ce05a` | "the entry in a dictionary of information about a word" (compound gloss `dictionary-entry`) |
| `char` | `letter` | `9d1867d` | "a symbol in an alphabet" (key `prih`) |
| `choose` | `opt` | `2dff40c` | "select as an alternative over another" |
| `append` | `addenda` | `22831ea` | (plural of `addendum`; the dictionary uses this for the append operation) |
| `link` | `reference` | `6d84d7e` | (WordNet link becomes WordNet reference) |
| `gloss` (paired) | `translation` | `5f56a41` | (paired gloss → paired translation) |
| `categorize` | `group` | `5f7fa06` | (categorize_entry → group_dictionaryEntry) |
| `summary` | `tell` | `371f3a9` | (entry_summary → tell_dictionaryEntry) |
| `canonicalize` | `form` | `70ce05a` | (canonicalize_entry → form_dictionaryEntry) |
| `write` | `place` | `6ef1367` | (write_entry → place_dictionaryEntry) |
| `scan` | `read` | `7d03088` | (scan_unindexed_entry_starts → read_dictionaryEntry_without_index) |
| `parse` (entry) | `read` | `f00ba8c` | (parse_entry → read_dictionaryEntry) |
| `render` | `read` | `f0b0ed6` | (render_entry → read_dictionaryEntry) |
| `validate` | `order` | `ff2c928` | (validate_entry → order_dictionaryEntry) |
| `identity` (error) | `name` | `1c62306` | (error_identity_name → error_name) |
| `source` (entry) | `base` | `1aaf7d1` | (entry_source → dictionaryEntry_base) |
| `marker` (key) | `identifier` | `f11f8cb` | (entry_marker_key → read_dictionaryEntry_identifier) |
| `codelets` | `word` (contextual) | `11b40cc` | (entry_codelets_at → read_dictionaryEntry_word_at) |

## Patterns observed

1. **`spell` family is saturated.** Multiple commits used `spelling` for functions
   that produce text from codes. The convention is `X_spelling` where X is what's
   being spelled: `key_spelling`, `sentence_spelling`, `lookup_spelling`,
   `word_spelling`. Use this pattern for remaining `spell_*` functions.

2. **`entry` family is done.** All 28+ renames used `dictionaryEntry` (the compound
   gloss) for the word `entry` alone. The gate skips `dictionaryEntry` because it's
   a valid compound. No more `entry` violations should remain in the family.

3. **`read` is the universal verb** for anything that extracts or decodes:
   `parse_entry` → `read_dictionaryEntry`, `render_entry` → `read_dictionaryEntry`,
   `scan_*` → `read_*`. Use `read` when the function returns data from a source.

4. **`write` → `place`** when putting data into a structure, not when creating
   output text.

5. **Compound glosses are camelCase:** `dictionary-entry` → `dictionaryEntry`,
   `code-compiler` → `codeCompiler`, `english-language` → `englishLanguage`.
   Split on `_` first, then check each part.

## Bulk-replacement candidates (verified grounded 2026-12-09)

These replacement words pass `grounding`. They are candidates for bulk rename.
**Caveat:** a violation only clears when *every* `_`-separated word in the name is
grounded, so a bulk rename of one word in a multi-word name does not clear it
unless the other words are also replaced. Fit (the "render trap": grounded but
semantically wrong) is confirmed in the Round-2 name-alignment pass, not here.

| ungrounded word | grounded replacement(s) | tokens | verdict |
|----------------|------------------------|-------:|---------|
| `execute` | `implement` | 29 | **done** (B5, `b559ddb`) — grounded, 0 existing uses; documented computing sense "carry out a process or program, as on a computer or a machine" (OEWN v:02569242-v); `legal-execution` was the wrong-sense trap |
| `record` | `note` | 10 | **done** (B3, `69f6f9d`) — `note` has 0 existing uses; fits dictionary records/entries |
| `source` | ~~`base`~~ | 16 | **rejected** — `base` is a render-trap: its entry senses are "(obsolete) low in height; short", "to lay the foundation of", "something from which other things extend; a foundation", "(numeration system) base". None is the source/provenance sense the `source_*` functions carry. No clean replacement found; needs a new dictionary entry or a gate skip, not a rename. |
| `pack` | `cluster` / `group` | 23 | **done** (B8, `6c51ba5`) — 14 renamed, 9 skipped (byte/value/hex packers, not codelet groups); `cluster` = "grouping of similar things" fits codelet bundles; gate 578→575 |
| `header` | `top` | 12 | **rejected** (B9 render-trap) — all 13 header funcs are front-matter metadata (`hyif hwus`), header rows, or QuoteHeader descriptors; none fits "top"; needs a dictionary entry or gate skip |
| `sequence` | `order` | — | `order` already has 6 uses |
| `signature` | ~~`form`~~ | 23 | **blocked** — `form` over-used (10); no clean replacement |
| `volume` | `tome` | — | |
| `typed` | `specified` | — | **done** (B1, `2378bad`) |
| `decodes` | `decode` (lemma) | 10 | **done** (B7, `6f27180`) — 10 funcs; exact grounded singular (no inflection); no collisions; gate 580→578 |

## Guards against oversimplification (collision of meaning)

A bulk rename must not fold two distinct concepts into one word. `parse` → `read`
was rejected: `read` is already the universal verb for `scan`/`render`/`parse`
(entries above), so renaming `parse_*` → `read_*` would collapse "parsing" into
"reading" and oversimplify the names. Before bulk-replacing word W → T:

1. **Check T is not already a catch-all.** If T is the established target of
   several other source words (e.g. `read`), do not add W to it. Find a more
   specific grounded word for W. Measured 2026-12-09 — existing `fn` uses of the
   candidate target inside `crates/pyac/src`: `form` 10, `specified` 10, `order`
   6, `group` 4, `base` 1, `note` 0, `top` 0, `cluster` 0, `assigned` 0,
   `labeled` 0. Treat five or more as over-used and do not fold another concept
   into it.
2. **Check for name collisions.** After the rename, no two functions in the same
   scope may share a name, and the rename must not create a name that already
   exists for a different operation. `cargo build --release --all-targets` catches
   same-module duplicates; grep for the new name across the crate to catch
   cross-module ones.
3. **Try conjugations and the lemma before giving up.** A bare word may be
   ungrounded while a related form is grounded. `parse` is ungrounded, but
   `parser` is a complete unique translation (`pyac dict from en parser`,
   Open English WordNet 2025 `n:06589545-n`, "a computer program that divides
   code up into functional components"). When `grounding kwon <word>` says
   un-grounded, try the noun/verb conjugations (`-er`, `-ing`, `-ed`, plural) and
   search the entry's translations for the lemma. A grounded conjugation is a
   legitimate replacement; a catch-all is not.

## Grounding rules (learned from C1 and C2)

Two rules govern adding a word to the vocabulary. Both were learned the hard way.

1. **A compound may only be built from root words, never grammar words.** The
   gate splits an identifier on `_` and matches each part, so a compound can look
   like a legal name — but a grammar part makes the entry invalid. Root-vs-grammar
   is decidable from the entry itself: grammar entries carry an explicit
   `(grammar)` definition prefix and a grammatical unique translation.

   | atom | definition | unique translation | kind |
   |------|-----------|--------------------|------|
   | `cyoh` | `"(grammar) A word form expressing smallness…"` | `diminut` | **grammar — not compound-eligible** |
   | `cyon` | `"very small"` | `bantam` | root (adjective) |
   | `hkom` | `"a coding system used for transmitting messages requiring brevity or secrecy"` | `code-system` | root (noun) |

   C1 built `hkom cyoh` (*code* + *diminutive*). It passed the gate (575→567) and
   was then reverted (`24a5a28`, reverted by `ac67a36`): the compound was
   grammatically invalid. **If every candidate compound component is a grammar
   word, do not build the compound.**

2. **No coinage. Every grounded English word must be attested.** A word absent
   from Wiktionary (or Wikipedia, etc.) is not one we may invent — there are
   enough real English words that something close enough in meaning exists. If a
   concept has no attested name, find an attested synonym rather than minting one.

Two grounding paths, both now demonstrated:

- **Re-point an existing entry's unique translation.** No new word and no
  compound, so neither rule above bites. This is what C2 did for `probe`: the
  entry `trop hxaf` ("examine physically with or as if with a probe") took
  `probe` as its unique translation, and the 20 `probe`-bearing function names
  became grounded (1110→1090 ungrounded tokens). Commit `8c721d1`.
- **Author a root-word compound** anchored on an attested external definition.
  That is the path `codelet` would need, and it is blocked on attestation.

Words with **no grounded replacement found** (vocabulary gaps — need a new
dictionary entry or a gate skip, not a rename): `codelet`, `frame`, `relation`,
`synsets`, `operation`, `offsets`, and the type names `u16` / `f32` / `float` /
`float64`. Conjugation/lemma probe 2026-12-09 (`grounding kwon <form>`):

- `probe` (20): **grounded 2026-12-09** (C2, `8c721d1`) by re-pointing the
  existing entry `trop hxaf`. `probes` and `probing` remain un-grounded — the
  gate does exact word matching with no lemma handling, so inflections stay
  ungrounded.
- `parse` (16): only `parser` is grounded; `parse`, `parsing`, `parsed` are all
  un-grounded. There is no grounded *verb* for parsing, so `parse_*` functions
  have no clean replacement; `parser` is a noun and does not fit a verb name.
- `numeric` (17): `numeral` IS grounded, but it is a noun while `numeric` is an
  adjective — candidate only if the fit holds function by function.
- `text` (16): `textual` IS grounded, but it is an adjective while `text` is a
  noun — candidate only if the fit holds function by function.

**`codelet` is blocked, not merely missing.** Wiktionary and Wikipedia both 404
for it, so under the no-coinage rule it needs an attested synonym. Measured
against the ISA's own description (`27-pyash-vliw-isa.md:190-193`: "sixteen
16-bit words … an encoding unit, not a bundle of parallel operations"), the
criteria are *fixed-width, indivisible, a container/unit, holds an encoded
payload*. That rules candidates in and out:

- `frame`, `cell`, `unit` — fit the criteria; closest real-English candidates.
- `bundle`, `packet` — **ruled out**: both carry a "set of parallel things"
  reading the spec explicitly rejects.
- `snippet`, `fragment` — **ruled out**: they imply partial content where a
  codelet is whole.

Needs a human decision, including whether the ISA's own term `codelet` (used
throughout `27-pyash-vliw-isa.md` and `crates/pyac-vliw-core/`) stays as an
ungrounded domain term with a gate skip, or is renamed to the attested synonym
everywhere.

## Words that are NOT grounded (do not use)

These words failed `grounding` checks in multiple runs and have no dictionary
concept:

- `parse`, `codelet`, `numeric`, `pack`, `execute`, `source`, `storage`, `text`,
  `canonical`, `wide`, `typed`, `signature` (bare forms)
- `char`, `character`, `symbol`, `mark`, `sign`, `token` (bare forms)
- `float`, `value`, `number`, `vector` (in some contexts)
- `follow`, `tour` (grounded but wrong concept for iteration)
- `benchmark` (grounded but wrong sense)
- `glyph` (grounded but means "glyptic art", not a character)

## When no grounded word exists

If after 5 candidates no grounded word matches the function's purpose, the task
instruction is to **report FAILED and move on**. Do not use a grounded-but-wrong
word (the "render trap": legal but semantically wrong). The vocabulary gap is a
real finding; report it, don't paper over it.
