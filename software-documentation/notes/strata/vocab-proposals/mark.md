# Vocabulary proposal — `mark` (annotate/flag sense: to mark an item)

*Student research: vocab-mark-c130, 2026-12-12. Two-tier evidence rule in
`task-file-vocab.md`. Templates: C127 `layout.md` (measure grounding first;
stale-survey correction), C128 `failure.md` (compound-only grounding; compound
searches can be empty — run both), C129 `pack.md` (true GAP vs
compound-only-grounded; sole-carrier census), C123 `wave.md`
(ALREADY-EXISTS-yet-bare-token-un-grounded), C124/C125 (measure every companion
token; trust measurement over stale lists).*

## English surface

**mark** — the annotate/flag sense: **to mark an item** (a dictionary entry) by
attaching a marker to it. It blocks `mark_unique_glosses`, the migration tool
that flags entries whose English gloss is unique. Concept #8 in the duty-file
queue (after wave/atomic/violation/record/layout/failure/pack).

## Goal definition (from real code sites)

- `mark_unique_glosses`
  (`crates/pyac/src/bin/pyac_dictionary/mark_unique_glosses.rs:21`; CLI command
  `mark-unique-glosses` at `crates/pyac/src/bin/pyac-dictionary.rs:173`, mod at
  `:25`): assembles and parses the dictionary source, builds a map of English
  surface → entries, finds entries whose English gloss is used by only one
  entry, and **adds an `nwuk ryan` (unique-translation) row to each**, then
  re-apportions and writes the result back. Module doc: *"Mark entries with
  unique English glosses as having unique translations … so that every entry
  with a unique English gloss will have an explicit `nwuk ryan` row."* The
  `mark` here is **to annotate/flag a dictionary entry (an item) by attaching a
  unique-translation marker to it** — to mark entries as having a property
  (unique translation).

**Goal definition:** *to annotate/flag an item (a dictionary entry) by attaching
a marker (a unique-translation row) to it — to mark entries as having a
property.* That is the annotate/flag/label sense of "mark" — **not** a physical
mark, **not** a target/aim, **not** a stigma/brand, **not** the act-of-signing.

## Code sites (measured)

Gate context (task file; C127/C128/C129 re-runs match): 856 function names
checked, 315 violations, 632 un-grounded word tokens.

| Site | Identifier | Ungrounded tokens (gate) |
|---|---|---|
| `crates/pyac/src/bin/pyac_dictionary/mark_unique_glosses.rs:21` | `mark_unique_glosses` | mark, glosses |

Only `unique` is grounded in the blocked identifier (via `nwuk`); `mark` and
`glosses` are un-grounded.

**Carrier census (measured — C129 lesson: census per concept, not assumed).**
The gate (`crates/pyac/tests/naming_gate.rs`) scans `crates/pyac/src` only
(`:211`), extracts `fn <name>` patterns (`:45`), skips `test_`-prefixed fns and
`main` (`:186-189`), and splits names on `_` to check each token against the
concept-word set. Exactly **two** function names in the whole tree carry `mark`
as an underscore token:

1. `mark_unique_glosses` (`crates/pyac/src/bin/pyac_dictionary/mark_unique_glosses.rs:21`)
   — **the only gate-checked carrier.** Co-carried: `mark` + `glosses` both
   un-grounded (`unique` grounded). **Not a sole carrier.**
2. `projection_effects_mark_current_loop_index_as_a_disjoint_output_lane`
   (`crates/pyac-vliw-core/src/semantics_runtime/tests/programlet_effects.rs:164`)
   — a test fn in `pyac-vliw-core`, **outside the gate's scan scope** (the gate
   scans `crates/pyac/src` only). Not a gate-checked carrier.

So: **1 gate-checked carrier, 0 sole carriers, 1 non-gate occurrence.** Unlike
`pack` (C129: 7 sole carriers + 2 co-carriers), `mark`'s only gate carrier is
**co-carried** with `glosses`. A vocabulary-only fix for `mark` alone would NOT
clear `mark_unique_glosses` — it also fails on `glosses` (a separate
plural-surface concept, Group C).

**Companion-token grounding (measured — C124/C125 multi-token lesson):**
`unique` is the only grounded token in the blocked identifier (via `nwuk`,
consistent with C125). `mark`, `marks`, `gloss`, `glosses` are all un-grounded;
the identifier fails on `mark` + `glosses`.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes;
concept-word set: 64,515 unique translations). Rendering note (C123): the
search `text` field renders keys with a leading `su`; the authored glyph
spellings are authoritative for `lookup-entry`. Encoding note: some glyph-source
spellings differ from the search rendering (`tyec hye7t` is authored `tyec
hyeit` at `kwon/ty.pya:2423`; `tsa7k tyif` is authored `tsaik tyif` at
`kwon/ts.pya:918`) — a digit/letter encoding difference; the `lookup-entry`
keys below are authoritative.

1. **Measure grounding FIRST:** `grounding kwon mark marks gloss glosses
   unique` → `mark` ✗, `marks` ✗, `gloss` ✗, `glosses` ✗, `unique` ✓. Then
   `grounding kwon make-a-mark makeAMark tagging-label taggingLabel
   visible-marking annotating annotation added-comment secern visible-mark
   distinguishing-mark make-conspicuous indicate signature-mark signatureMark
   underscoring-mark labeled pronounced identifying-mark concept-sense
   conceptSense translation translations` → **every mark-family compound
   GROUNDED** (make-a-mark, tagging-label, visible-marking, annotating,
   added-comment, secern, visible-mark, distinguishing-mark, make-conspicuous,
   indicate, signature-mark, underscoring-mark, labeled, pronounced,
   identifying-mark, concept-sense, translation); `annotation` ✗, `translations`
   ✗, `nwuk` ✗ (a Pyac key, not an English word). So the bare tokens
   `mark`/`gloss`/`glosses` are un-grounded while every compound form is
   grounded — the **compound-only grounding pattern, confirmed a fifth time**
   (C123 wave-dispatch, C126 record-entry, C127 data-arrangement-format, C128
   failed-event, and now tagging-label/make-a-mark).

2. `search-dictionaryEntry kwon/reference.pyac en "mark"` → **24 matches**;
   `lookup-entry` run on the annotate/flag-relevant keys:

   | Key | Unique | Definition | WordNet / SUMO | Glyph |
   |---|---|---|---|---|
   | `tyec hye7t` | **tagging-label** | **"attach a tag or label to"** | v:01591414-v / ContentDevelopment | `kwon/ty.pya:2423` |
   | `htis tyec` | **make-a-mark** | **"make or leave a mark on"** | v:00509113-v / ContentDevelopment | `kwon/ht.pya:9388` |

   **The annotate/flag sense is carried by two verb entries:**
   - `tyec hye7t` (**tagging-label**): "attach a tag or label to" (WordNet
     v:01591414-v, SUMO ContentDevelopment). Its lexical forms are **label,
     mark, tag** — it literally carries "mark" as a plain form. This is the
     annotate/flag sense: attaching a tag/label to an item.
   - `htis tyec` (**make-a-mark**): "make or leave a mark on" (WordNet
     v:00509113-v, SUMO ContentDevelopment). Its lexical form is **mark**. The
     general mark verb.

   Neither carries bare "mark" as a unique translation (each carries "mark"
   only as a plain/lexical form); both ground only their compounds
   (tagging-label/taggingLabel, make-a-mark/makeAMark — measured ✓).

3. **Semantic-field breadth searches (C126 lesson):** annotate (2), annotation
   (2), flag (6), label (7), note (11), tag (8), indicate (5), denote (3),
   identify (4), distinguish (4), designate (5), comment (4), gloss (6), marking
   (3), marked (2), stamp (8), brand (7), seal (8), imprint (2), inscribe (3),
   register (7), characterize (2), specify (5), catalog (2), point out (3), jot
   (2). **No entry beyond the two carriers carries the annotate/flag verb
   sense.** The nearest adjacents are each a different concept — noun/act senses
   (`plus tfap` annotating "the act of adding notes", `tsa7k tyif` added-comment,
   `htis bzin` visible-marking), verbs in the wrong sense (`dluk krip` secern
   "mark as different", `vlot dren` make-conspicuous, `txif dren` indicate "state
   or express briefly", `hcuk dlut` call-attention), stigmatization (`myot nyak`
   infamous-mark, `clam nyak` formal-brand), or physical/character senses
   (`vlan hm6f` affix-seal, `hkim txa2p` revealing-stamp). All
   stamp/brand/seal/imprint/inscribe/register/characterize/specify/catalog senses
   are physical/noun/commercial. See Rejected alternatives.

4. **Compound-surface searches (C127/C128 lesson — run both; these can be
   empty):** all **0 matches** — mark-gloss, annotated-gloss, flagged-item,
   mark-as, unique-mark, translation-mark, gloss-mark. No CS-specific
   "mark"/"gloss"/"flag" compound exists. The carrier was found via the PLAIN
   "mark" surface + semantic-field breadth (C128's lesson: compound searches can
   be empty; plain + breadth finds the carrier).

**Old-survey corrections (`needed-vocabulary.md`):**
- **A8:** the survey said mark — "indicate/note/label all mismatched senses".
  **Partially stale.** `indicate` (`txif dren`, "state or express briefly") and
  `note` (noun senses only) genuinely don't fit the annotate/flag verb sense —
  survey correct there. But **`label` does fit**: `tyec hye7t` (tagging-label,
  "attach a tag or label to") is a verb carrying the annotate/flag sense, and it
  carries "mark" as a lexical form. The survey missed it. C124's "trust
  measurement over stale lists" and C127's "old surveys go stale" apply.
- **Group C (line 59):** the survey said "`glosses` (gloss itself IS grounded)".
  **Wrong.** Measured: both `gloss` and `glosses` are un-grounded (no entry
  carries either as a unique translation). The parenthetical is stale.

## Gate question: does anything ground the bare token `mark`?

**No — measured.** The gate builds its concept-word set from unique translations
only. `mark`/`marks` are un-grounded; the annotate/flag sense grounds only its
compound forms `tagging-label`/`taggingLabel` and `make-a-mark`/`makeAMark`
(via `tyec hye7t` / `htis tyec`). So the concept grounds its **compound** forms,
not the bare token — the C123/C126/C127/C128 pattern, **confirmed a fifth time**.
`mark_unique_glosses` fails on `mark` + `glosses` (both measured un-grounded;
`unique` the only grounded token, via `nwuk`), so grounding bare `mark` alone
would not clear it either.

## External grounding

Not required — two-tier rule: existing entry, so its own source links are the
grounding. `tyec hye7t` carries WordNet v:01591414-v (exact-sense, Open English
WordNet 2025) + SUMO ContentDevelopment (subsumed-by), at `kwon/ty.pya:2423`;
`htis tyec` carries WordNet v:00509113-v + SUMO ContentDevelopment, at
`kwon/ht.pya:9388`. Per rule 2, sense ids are citations, not keys.

## Metaphor analysis

No physical→digital bridge is needed for the primary carrier: `tyec hye7t`
(tagging-label) "attach a tag or label to" is already an **abstract labeling
sense** (SUMO ContentDevelopment), applying directly to marking entries
(attaching a unique-translation tag). The secondary carrier `htis tyec`
(make-a-mark) "make or leave a mark on" is more physical, but rule 1 accepts the
physical→digital use (leaving a unique-translation row on an entry), and the
entry carries its own grounding (rule 3). No new metaphor is coined.

## Candidate compounds

**None — the new-compound path was considered and rejected.**

- The concept is not missing — `tyec hye7t` (tagging-label) and `htis tyec`
  (make-a-mark) carry the annotate/flag sense — so the full-verification path
  for a new compound is not needed (C126/C127/C128 precedent).
- Rule 4: never invent Pyac spellings or compounds — a human decision. No new
  compound is proposed.
- Do not propose new compounds lightly: the grounded compound forms
  (`tagging-label`/`taggingLabel`, `make-a-mark`/`makeAMark`) already give the
  rename loop a path.

## Rejected alternatives

- **Noun/act senses, not the annotate/flag verb:** `htis bzin` (visible-marking,
  "the act of making a visible mark on a surface"), `plus tfap` (annotating, "the
  act of adding notes" — "notes" ≠ unique translations), `tsa7k tyif`
  (added-comment, the comment itself), `bzin jrac` (visible-mark), `hdic bzin`
  (distinguishing-mark).
- **Verbs in the wrong sense:** `dluk krip` (secern, "mark as different" —
  differentiate/classify), `vlot dren` (make-conspicuous — prominence), `txif
  dren` (indicate, "state or express briefly"), `hcuk dlut` (call-attention —
  pointing out), `myot nyak`/`clam nyak` (infamous-mark/formal-brand — negative
  stigmatization), `vlan hm6f` (affix-seal), `hkim txa2p` (revealing-stamp).
- **`srim` (signature-mark)**: "to sign with one's signature" — the
  operation-signature concept (grounds `signature-mark`/`signatureMark`, used
  widely in code identifiers), but its sense is signing, not annotate/flag.
- **Adjectives:** `vlot tfak` (pronounced), `tyec pwic` (identifying-mark).
- **Remaining mark-surface entries** (of 24): currency, impression, target,
  punctuation, trait, scar, ceremony, rank, peak, nock, definition, damage,
  cross. None is the annotate/flag verb.
- **Grounding bare "mark" alone**: would not clear `mark_unique_glosses` anyway
  — the gate also flags `glosses` (measured). A vocabulary-only mark addition
  leaves the identifier blocked.

## Verdict

**ALREADY-EXISTS.**

1. **The concept has an existing grounded entry.** The annotate/flag sense is
   carried by `tyec hye7t`, unique translation `tagging-label`, definition
   "attach a tag or label to" (WordNet v:01591414-v, SUMO ContentDevelopment),
   which carries "mark" as a lexical form (with label, tag); and by `htis tyec`,
   unique translation `make-a-mark`, definition "make or leave a mark on"
   (WordNet v:00509113-v, SUMO ContentDevelopment). Both are exactly the code
   site's sense: marking entries by attaching a unique-translation marker.
2. **Gate question answered (measured).** `tyec hye7t` and `htis tyec` ground
   the compound forms `tagging-label`/`taggingLabel` and `make-a-mark`/
   `makeAMark`, not the bare token `mark` — the C123/C126/C127/C128 compound-
   form grounding pattern, **confirmed a fifth time**. The bare `mark`/`marks`
   and `gloss`/`glosses` are un-grounded.
3. **No vocabulary action is needed for `mark`.** Clearing
   `mark_unique_glosses` is an identifier-side decision (human / rename loop):
   the identifier fails on `mark` + `glosses` (both measured un-grounded;
   `unique` the only grounded token, via `nwuk`), so a vocabulary-only mark
   addition would not clear it regardless. A rename would have to build on
   grounded components (`taggingLabel`/`makeAMark` form + whatever clears
   `glosses` — a separate plural-surface concept, Group C). Recorded here, not
   chased.
4. **Census (measured).** 1 gate-checked carrier (`mark_unique_glosses`,
   co-carried with `glosses`); 0 sole carriers; 1 non-gate occurrence
   (`projection_effects_mark_...`, a `pyac-vliw-core` test fn outside the gate's
   `crates/pyac/src` scan). Unlike pack (C129: 7 sole carriers), mark's only
   carrier is co-carried — grounding `mark` alone clears nothing.
5. **Old survey A8 corrected (partially).** `needed-vocabulary.md` said mark's
   "indicate/note/label" senses all mismatched; measured, `indicate` and `note`
   indeed don't fit the annotate/flag verb sense, but **`label` does** —
   `tyec hye7t` (tagging-label) is a verb carrying it. The survey is stale on
   label. Also, the Group C claim "gloss itself IS grounded" is wrong (gloss and
   glosses both un-grounded).
6. **Not PROPOSABLE / not GAP / not UNRESOLVED.** The concept is not missing (so
   not GAP — it is **compound-only-grounded**, like C123/C126/C127/C128, not a
   true gap like C129 pack), no new compound is proposed (rule 4; none needed),
   and research resolved the question definitively (so not UNRESOLVED).
7. **Do not re-chase.** No new "mark" entry, no bare-mark sense, and no metaphor
   search is needed. The annotate/flag sense is carried. A mark-concept decision
   touches `mark_unique_glosses` (the only gate-checked mark carrier; it is
   co-carried, not sole). (Method lesson: the old survey's "label mismatched"
   was stale — verify against the current dictionary.)