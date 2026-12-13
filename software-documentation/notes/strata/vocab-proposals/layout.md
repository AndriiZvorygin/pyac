# Vocabulary proposal — `layout` (storage-arrangement sense)

*Student research: vocab-layout-c127, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md`. Methodological templates: C123's `wave.md` (measure
grounding first; the ALREADY-EXISTS-yet-bare-token-un-grounded pattern), the
C124/C125 GAP precedents (measure every companion token; grounding-as-data), and
C126's `record.md` (breadth searches; compound-form grounding pattern — confirmed
a third time here).*

## English surface

**layout** — the storage-arrangement sense: how data or instructions are arranged
in storage (memory/code layout). Blocks `return_layout_failure_pack_hex` in the
VLIW/dictionary probe code; a second gate-flagged identifier carries `layout` in
the same sense.

## Goal definition (from real code sites)

- `return_layout_failure_pack_hex`
  (`crates/pyac/src/bin/pyac_dictionary/probes/codelets/scheduler.rs:332`; called
  from `probes/dispatch.rs:214-215`): builds the scheduler probe's codelet
  sequence, locates the terminal return sentence `[NAME, OUTPUT, NOMINATIVE,
  RETURN]`, and either duplicates it (`excess_return`) or removes it (deficient
  return); encodes the codelets into a pack, runs the CPU programlet executor
  (`implement_scheduled_probe`), expects `klok hwit` (excess) / `pret hwit`
  (deficient), and returns the pack bytes as hex. The `layout` here is **the
  arrangement of codelets (instructions) in the encoded pack — the position of
  the return sentence in the codelet sequence**.
- `profile_sentence_matches_the_pyash_vliw_word_layout`
  (`crates/pyac/src/dictionary/data_arrangement_format.rs:363`): asserts an
  encoded profile sentence matches the expected Pyash VLIW word layout exactly —
  the arrangement of words/bytes in the encoded sentence. The owning module is
  named `data_arrangement_format` and cites `hfam hsuf` (below).

**Goal definition:** *the arrangement of data or instructions in storage — the
position/sequence of codelets in the encoded pack and of words in the encoded
sentence.* That is the CS memory/code-layout sense — not a plan/design of a
layout, not the act of laying out.

## Code sites (measured)

Gate re-run 2026-12-12 (`cargo test --release -q --test naming_gate -- --ignored`):
checked 856 function names, 315 violations, 632 ungrounded word tokens — matches
the task file's counts.

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/bin/pyac_dictionary/probes/codelets/scheduler.rs:332` | `return_layout_failure_pack_hex` | layout, failure, pack, hex |
| `crates/pyac/src/dictionary/data_arrangement_format.rs:363` | `profile_sentence_matches_the_pyash_vliw_word_layout` | profile, matches, pyash, vliw, layout |

Call sites a rename must follow: `probes/dispatch.rs:214-215`.

**Companion-token grounding (measured — C124/C125 multi-token lesson):**
`return` is the **only** grounded token in the blocked identifier (via `fi`,
unique "return", "The act of returning."). `layout`, `failure`, `pack`, `hex`
are all un-grounded; so are `failures`, `packs`, `layout-failure`/`layoutFailure`,
and `return-layout-failure-pack-hex`/`returnLayoutFailurePackHex`. Companion
notes (separate queued concepts, recorded so the next student does not re-run
them): `failure` — 5 entries, all compound uniques, no bare token (#6); `pack` —
17 entries, all physical container/group senses, no data-bundle sense;
`word-definitions.md` records C71 BLOCKED (concept #7); `hex` — `hse2m` grounds
"hexadecimal", the bare "hex" is not.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes;
concept-word set: 64,515 unique translations). Rendering note (from C123): the
search `text` field renders keys with a leading `su`; the authored glyph
spellings below are authoritative for `lookup-entry`.

1. **Measure grounding FIRST:** `grounding kwon layout layout-failure
   layoutFailure failure pack packs return hex` → only `return` grounded (1/8).
   `grounding kwon layout-plan layoutPlan layout-act layoutAct
   return-layout-failure-pack-hex returnLayoutFailurePackHex failures packs` →
   the four compound layout forms grounded; identifier forms and plurals not.
   `grounding kwon data-arrangement-format dataArrangementFormat format formats
   data-format` → `data-arrangement-format`/`dataArrangementFormat` **grounded**;
   `format`, `formats`, `data-format` not.

2. `search-dictionaryEntry kwon/reference.pyac en "layout"` → **2 matches**;
   `lookup-entry` run on each key:

   | Key | Unique translation | Definition | WordNet / SUMO | Glyph |
   |---|---|---|---|---|
   | `myin hsuf` | layout-plan | "a plan or design of something that is laid out" (plain forms: layout, 规划/guī huà) | n:05845595-n / Abstract | `kwon/my.pya:4127` |
   | `tcas hfam` | layout-act | "the act of laying out (as by making plans for something)" (plain form: layout) | n:01012843-n / InternalChange | `kwon/tc.pya:1737` |

   Neither carries bare "layout" as a unique translation, and neither is the
   storage-arrangement sense: one is the plan/design sense, the other the act
   sense. Both ground only their compound forms (measured ✓).

3. **The storage-arrangement concept is carried under a different surface.**
   `search-dictionaryEntry ... en "format"` → 3 matches; `lookup-entry` on each:

   | Key | Unique translation | Definition | WordNet / SUMO | Glyph |
   |---|---|---|---|---|
   | `hfam hsuf` | **data-arrangement-format** | **"determine the arrangement of (data) for storage and display (in computer science)"** (plain form: format) | v:00702102-v / **Writing** | `kwon/hf.pya:2836` |
   | `trat hvin` | format-printed-matter | "set (printed matter) into a specific format" | — | — |
   | `kcec tsen` | disk-sector-division | "divide (a disk) into marked sectors so that it may store data" | — | — |

   `hfam hsuf` is the CS-scoped storage-arrangement carrier — its definition says
   "(in computer science)" and "arrangement of (data) for storage". The module
   `data_arrangement_format.rs` is named after this entry and cites it verbatim
   at `:153-156` and `:165-168` ("**data-arrangement-format**, Pyac identifier
   `hfam hsuf` … *'determine the arrangement of (data) for storage and display
   (in computer science)'*"), and its functions are already renamed onto the
   grounded form: `encode_sentence_with_dataArrangementFormat`,
   `encode_sentence_with_quote_dataArrangementFormat`.

   **Precedent (C58, `teacher-handoff.md`):** the rename loop chose `layout`
   (sole ungrounded token in 2 names, both in `data_arrangement_format.rs`) and
   renamed `encode_sentence_with_quote_layout` + `encode_sentence_with_layout` +
   4 call sites onto the grounded `dataArrangementFormat` form via `hfam hsuf`
   — a citation-alignment rename (gate 431 → 429, signed off). C58 rejected
   `layout-plan`/`layout-act`/`placement` as render traps.

4. Compound-surface searches (all 0 matches): memory-layout, data-layout,
   code-layout, storage-layout, word-layout, page-layout, site-layout,
   floor-layout, layout-of-data. The only layout-bearing entries in the volume
   are the two in (2); the only data-arrangement entry is `hfam hsuf`.

5. **Semantic-field breadth searches** (C126 lesson): arrangement (6), structure
   (6), configuration (2), organization (5), placement (1), ordering (2),
   positioning (1), disposition (3), spatial (1), memory (3), storage (4).
   Nearest arrangement-type senses — none carries storage arrangement or the
   bare `layout` token: `mwun tcas` (placement — "the spatial property of the way
   in which something is placed"), `myin hrom` (orderly-arrangement — "an orderly
   arrangement"; plain form array, 列阵 battle-array), `rwuc hlas` (lineal —
   "logical or comprehensible arrangement of separate elements"), `rwoc slis`
   (serialise — "putting things in a sequential arrangement"), `plit hxik`
   (construction-manner — "the arrangement of its parts"), `nyit hruk`
   (organizing-structure), `kcot kyut` (computer-memory — the device, not its
   arrangement), `hdak hsoc` (storage — "depositing in a warehouse", physical).

**Search-mechanics note (new lesson):** `search-dictionaryEntry` matches complete
surface strings only — `en "arrang"` → 0; `en "arrangement"` misses `hfam hsuf`
even though its unique is `data-arrangement-format`; the exact compound query
finds it. Component-word breadth searches cannot surface compound-only carriers.
When a concept seems missing: search the compound surface itself, search related
surfaces that may carry it (`format` here), and consult the records
(`word-definitions.md`, `teacher-handoff.md`) for prior concept decisions.

**Old-survey correction (`needed-vocabulary.md` A5):** the survey said layout had
"spatial/physical senses only". Measured reality: the two layout entries are
plan/design (`layout-plan`) and act (`layout-act`) senses — not spatial/physical
— and the CS storage-arrangement concept exists via `hfam hsuf` /
`data-arrangement-format`. The survey's conclusion ("gap for memory/code
layout") is stale; C124's "trust measurement over stale lists" lesson applies.

## Gate question: does anything ground the bare token `layout`?

**No — measured.** The gate builds its concept-word set from unique translations
only and matches each `_`-split token against a complete unique translation (or
its hyphen-removed CamelCase gloss). Measured: `layout` un-grounded;
`layout-plan`/`layoutPlan` and `layout-act`/`layoutAct` grounded (via
`myin hsuf` / `tcas hfam`); `data-arrangement-format`/`dataArrangementFormat`
grounded (via `hfam hsuf`). So the storage-arrangement concept grounds its
**compound** forms, not the bare token — the C123 `wave-dispatch`/`waveDispatch`
and C126 `record-entry`/`recordEntry` pattern, confirmed a third time.
`return_layout_failure_pack_hex` fails on `layout` **and** `failure` **and**
`pack` **and** `hex` (all measured), so grounding bare `layout` alone would not
clear it either.

## External grounding

Not required — two-tier rule: existing entry, so its own source links are the
grounding. `hfam hsuf` carries WordNet v:00702102-v (exact-sense, Open English
WordNet 2025) and SUMO Writing (subsumed-by), recorded at `kwon/hf.pya:2836-2842`;
per rule 2, sense ids are citations, not keys. (Corroborating context only — the
concept is not missing: Wikipedia's *Data structure alignment* article, redirect
target for "Memory layout", defines "the way data is arranged and accessed in
computer memory".)

## Metaphor analysis

No physical→digital bridge is needed: `hfam hsuf`'s definition is explicitly
CS-scoped ("in computer science") — the storage-arrangement sense is attested
as-is, not as a metaphor. The two layout-surface entries are plan/design and act
senses (Abstract/InternalChange); the arrangement-family entries found by breadth
search are spatial (placement), military/ordering (orderly-arrangement/列阵), or
abstract (lineal, serialise). No entry attests a digital use of a physical layout
sense because none is needed — the CS carrier exists directly.

## Candidate compounds

None. The new-compound path was considered and rejected:

- The concept is not missing — `hfam hsuf` / `data-arrangement-format` carries
  it (CS-scoped definition) — so the full-verification path for a new compound is
  not needed (C126 precedent).
- Rule 4: never invent Pyac spellings or compounds — a human decision. No
  verified Pyac roots exist for a *noun* "layout" compound, so the
  full-verification path could not be executed honestly anyway.
- Do not propose new compounds lightly: the grounded compound form already gives
  the rename loop a path (`dataArrangementFormat`).

## Rejected alternatives

- **`myin hsuf` (layout-plan)**: plan/design sense; grounds only
  layout-plan/layoutPlan; not storage arrangement. C58 rejected it as a render
  trap.
- **`tcas hfam` (layout-act)**: act sense; grounds only layout-act/layoutAct.
  C58 rejected it as a render trap.
- **`mwun tcas` (placement)**: spatial property of placement — physical/spatial;
  grounds "placement", not "layout". C58 rejected it as a render trap.
- **`myin hrom` (orderly-arrangement)**: array/battle-array sense (列阵; SUMO
  Reserving/Collection); grounds "orderly-arrangement"; not data-in-storage.
- **`rwuc hlas` (lineal), `rwoc slis` (serialise), `plit hxik`
  (construction-manner), `nyit hruk` (organizing-structure)**: arrangement-adjacent
  senses in the wrong domain (logical order, sequential act, construction,
  classification); none grounds "layout".
- **`kcot kyut` (computer-memory)**: the memory device, not its arrangement;
  grounds "computer-memory".
- **`hdak hsoc` (storage)**: warehouse-depositing act, physical.
- **`hse2m` (hexadecimal)**: grounds "hexadecimal", not the token "hex" (a
  `hex`-side note for the pack/hex neighbors of this identifier).
- **Grounding bare "layout" alone**: would not clear
  `return_layout_failure_pack_hex` anyway — the gate also flags failure, pack,
  hex (measured). A vocabulary-only layout addition leaves the identifier
  blocked.

## Verdict

**ALREADY-EXISTS.**

1. **The concept has an existing grounded entry.** The storage-arrangement sense
   is carried by `hfam hsuf`, unique translation `data-arrangement-format`,
   definition "determine the arrangement of (data) for storage and display (in
   computer science)" (WordNet v:00702102-v, SUMO Writing). The module
   `data_arrangement_format.rs` is named after it and cites it verbatim; the
   rename loop (C58, signed off) already renamed two `layout` identifiers in that
   module onto the grounded `dataArrangementFormat` form via this entry,
   rejecting layout-plan/layout-act/placement as render traps.
2. **Gate question answered (measured).** `hfam hsuf` grounds the compound forms
   `data-arrangement-format` / `dataArrangementFormat`, not the bare token
   `layout` — the C123/C126 compound-form grounding pattern, confirmed a third
   time. The two literal "layout"-surface entries ground only their own compounds
   and carry plan/design and act senses, not storage arrangement.
3. **No vocabulary action is needed for `layout`.** Clearing
   `return_layout_failure_pack_hex` is an identifier-side decision (human /
   rename loop): the identifier fails on `layout` + `failure` + `pack` + `hex`
   (all measured; `return` is the only grounded token, via `fi`), so a
   vocabulary-only layout addition would not clear it regardless. A rename would
   have to build on grounded components (`dataArrangementFormat` form, `return`,
   and whatever clears failure/pack/hex — failure is concept #6, pack is
   C71-BLOCKED concept #7). Recorded here, not chased.
4. **Form caveat, recorded for a human re-decision.** `hfam hsuf` is the verb
   carrier ("determine the arrangement of…", WordNet v-form) for a noun concept;
   `word-definitions.md` calls it "*format*, a different word" (in the pack
   context). If a human judges a verb carrier insufficient for the noun token
   `layout`, that is a new-sense decision under rule 4 (human) — but the repo's
   own C58 precedent and the module's verbatim citation say the concept is
   carried, and no new evidence overturns it.
5. **Not PROPOSABLE / not GAP.** The concept is not missing (so not GAP), and no
   new compound is proposed (rule 4; none needed).
6. **Do not re-chase.** No new "layout" entry, no bare-layout sense, and no
   metaphor search is needed. The second gate-flagged identifier
   `profile_sentence_matches_the_pyash_vliw_word_layout`
   (`data_arrangement_format.rs:363`) carries `layout` in the same sense — a
   layout-concept decision touches both. (Method lesson: see the
   search-mechanics note above.)