# Vocabulary research — task file

*Created 2026-12-12. This is the duty file for vocabulary-research students.
Read it before every dispatch. The naming gate sits at 315 violations (rename-
driven approach exhausted: C113/C115/C117). The remaining lever is vocabulary
itself — but only under the evidence rules the human set on 2026-12-12.*

## The evidence rules (HUMAN-MANDATED — do not violate)

**Two tiers — pick the right one:**

- **EXISTING words/senses → the old eyeballing method.** Search glosses, read
  the definitions, judge fit. No citation paperwork required for research on
  what the dictionary already contains.
- **NEW compounds → full verification.** Creating a new compound requires the
  full treatment: complete entry verification, citations, and grounding for
  every component.

1. **Physical-to-digital metaphors are ACCEPTABLE.** A word with a physical
   sense may be used digitally if that use is documented. Do NOT reject a
   physical sense merely because the repo use is digital.
2. **Never suggest a term without checking dictionary availability.** Search
   the reference dictionary first; report what actually exists. An unavailable
   term is a finding, not a proposal.
3. **Grounding must be real, not repo-internal invention** — for NEW senses or
   compounds: an encyclopedia, dictionary, or published article with a
   verifiable citation. Existing entries already carry their own grounding;
   don't re-litigate it during eyeball research.
4. **Never invent Pyac spellings or compounds.** That is a human decision.
   Proposals name the CONCEPT and the EVIDENCE; the human chooses the word.
5. **Never narrow an atom** to a compound-specific sense (AGENTS.md rule;
   the `citations` gate enforces it).
6. **Check what already exists before researching.** Several "missing"
   concepts may already have entries — e.g. `hzat hfat` carries the unique
   translation `wave-dispatch` (defined: "at each scheduled wave, a dispatcher
   decides whether to send out ready orders or wait and combine them with
   later orders"; grounded in OR Spectrum 43 (2021), DOI
   10.1007/s00291-020-00607-8). Search before declaring a gap.

## Proposal format (one concept per dispatch)

For the assigned concept, produce a proposal doc under
`software-documentation/notes/strata/vocab-proposals/<concept>.md` with:

| section | content |
|---|---|
| English surface | the word investigated |
| Goal definition | the exact sense the code needs (from real code sites) |
| Code sites | identifiers + files that would benefit (measured, not guessed) |
| Dictionary search | exact CLI commands run + results (keys found, definitions, unique translations, source links) |
| External grounding | REQUIRED only when proposing a NEW compound or sense; for existing entries, cite the entry's own source links |
| Metaphor analysis | if physical→digital: the shared property + whether the dictionary entry already attests the digital use |
| Candidate compounds | ONLY when creating a new compound: verified available roots, each component's definition quoted |
| Rejected alternatives | words checked and why they don't fit |
| Verdict | PROPOSABLE / ALREADY-EXISTS / UNRESOLVED / GAP — with reasons |

An UNRESOLVED verdict with evidence is a SUCCESS — it stops the next student
from re-chasing the same dead end.

## Tools (Rust only — no ad-hoc scripts)

- `cargo run --release --bin pyac-dictionary -- lookup-entry kwon/reference.pyac "<pyac spelling>"`
- `cargo run --release --bin pyac-dictionary -- search-dictionaryEntry kwon/reference.pyac en "<term>"`
- `kwon/*.pya` glyph source is the authored ground truth.
- External sources: web search/fetch of encyclopedias, dictionaries, published
  articles. Cite precisely; quote the supporting passage.

## What C123 proved (fold this in)

C123 researched `wave` → verdict **ALREADY-EXISTS** (`hzat hfat` /
`wave-dispatch`). Lessons:

- **The gate's concept-word set is unique translations only.** Each `_`-split
  token must match a complete unique translation or a hyphen-removed CamelCase
  gloss. The gate's own `grounding` command is the measurement tool — use it
  before researching (`wave` ✗, `waves` ✗, `wave-dispatch` ✓, `waveDispatch` ✓).
- **A concept can be ALREADY-EXISTS yet still fail the gate**: `hzat hfat`
  grounds the compound form, not the bare `wave` token. The fix is then
  identifier-side (rename onto grounded components), a human decision — record
  it, don't chase it.
- **Check what exists before researching** — several survey "gaps" may be
  stale. Measure current grounding first.
- **Two-tier rule works**: no citation paperwork needed for existing senses;
  the entry's own source links suffice (verify they resolve).

## What C124 proved (fold this in)

C124 researched `atomic` → verdict **GAP** (all-or-nothing sense confirmed
missing; 3 keys all plain-form-only; metaphor route 0 matches). Lessons:

- **GAP verdicts are valuable** — they stop the next student from re-chasing.
  Record do-not-re-chase evidence (keys checked, searches run, why nothing fits).
- **Trust measurement over stale lists**: `write` was measured un-grounded by
  the gate's own grounding command, despite appearing on earlier survey
  "grounded" lists. Measure current state before trusting any survey.
- **Multi-token identifiers can't be cleared by one concept**: `atomic_write`
  fails on BOTH `atomic` and `write`. A vocabulary-only fix for one token
  doesn't clear the identifier unless every token is grounded. Record this
  per concept — it changes which concepts are worth researching.
- **Published grounding as data, not proposal**: when a concept is missing but
  published CS usage exists (e.g. Wikipedia Linearizability for atomicity),
  record the citation for a future human decision — do NOT propose a compound
  without verified roots (rule 4).

## What C125 proved (fold this in)

C125 researched `violation` → verdict **GAP** (data-constraint breach sense
missing; 4 keys all legal/moral; metaphor route across 8 surfaces found no
data-constraint sense). Lessons:

- **The cross-cutting pattern is now confirmed twice** (C124 `write`, C125
  `analyze`/`fix`/`apply`): identifiers fail on MULTIPLE ungrounded tokens, so
  a vocabulary-only fix for one token clears nothing. Always measure every
  companion token — it changes whether the concept is worth researching at all.
- **`unique` IS grounded** (via `nwuk`, WordNet s:00507765-s) — the only
  grounded token in the violation family. Grounding status is per-token; don't
  assume a family shares it.
- **Metaphor routes need breadth**: C125 searched 8 surfaces (constraint,
  breach, infraction, transgression, contravention, offense, uniqueness,
  data-constraint) before concluding GAP. Near-misses (go-against,
  promise-breach) are normative/legal about human promises, not data-model
  constraints — record why they don't fit.
- **Published grounding as data**: PostgreSQL Class-23 "Integrity Constraint
  Violation" (unique_violation 23505 etc.) recorded for a future human
  decision — the repo's identifiers mirror that usage exactly.

## What C126 proved (fold this in)

C126 researched `record` → verdict **ALREADY-EXISTS** (data-capture verb sense
is `dwut syak` / `record-entry` "make a record of"; breadth searches added
`pfif dwut` / `detailed-record`). Lessons:

- **The compound-form grounding pattern is now confirmed twice** (C123
  `wave-dispatch`, C126 `record-entry`): an entry grounds its COMPOUND
  unique-translation form (`recordEntry`), not the bare token (`record`).
  Identifier-side fixes mean renaming onto the grounded compound form — a
  human/rename-loop decision, recorded not chased.
- **Breadth searches find the verb sense**: searching capture/preserve/log/
  register/inscribe/transcribe/document/archive/commit/note/store surfaced
  `pfif dwut` beyond the direct "record" search. Search the semantic field,
  not just the surface.
- **Watch noun/verb splits across runs**: `profile_records_v9` /
  `read_profile_records` carry `records` in the NOUN/data-record sense — a
  distinct concept a bare-`records` decision would touch. Note these for the
  `profile` concept (#12) and Group C plural work.
- **Verdict tally so far**: wave ALREADY-EXISTS, atomic GAP, violation GAP,
  record ALREADY-EXISTS. ALREADY-EXISTS → identifier-side fix; GAP → recorded
  do-not-re-chase + published grounding as data for a future human decision.

## What C127 proved (fold this in)

C127 researched `layout` → verdict **ALREADY-EXISTS** (`hfam hsuf` /
`data-arrangement-format`, CS-scoped storage arrangement). Lessons:

- **Compound-only grounding confirmed a third time** (C123 wave-dispatch,
  C126 record-entry, C127 data-arrangement-format): entries ground their
  COMPOUND unique-translation form, never the bare token.
- **Search method correction**: `search-dictionaryEntry` matches COMPLETE
  surface strings only — `en "arrangement"` misses `data-arrangement-format`.
  Future students must search compound surfaces, related surfaces (`format`),
  and the handoff records for prior concept decisions. This found the concept
  that the plain-surface search had missed.
- **Old surveys go stale**: A5 said "spatial/physical only" — wrong on both
  counts (the entries are plan/design + act; the CS concept exists via
  `hfam hsuf`). Always verify against the current dictionary.
- **Companion notes for the next dispatches**: `failure` — 5 entries, all
  compound uniques, no bare token (concept #6); `pack` — 17 entries, all
  physical senses, C71-BLOCKED (concept #7); `hex` — `hse2m` grounds
  "hexadecimal", bare "hex" does not.
- **Verdict tally**: wave ALREADY-EXISTS, atomic GAP, violation GAP, record
  ALREADY-EXISTS, layout ALREADY-EXISTS. Identifier fails on FOUR tokens
  (layout+failure+pack+hex) — vocabulary-only fixes clear nothing; the fix
  is identifier-side (human decision).

## What C128 proved (fold this in)

C128 researched `failure` → verdict **ALREADY-EXISTS** (`slap kcif` /
`failed-event`, ProcessFailure — non-moral operation failure). Lessons:

- **Compound-only grounding confirmed a FOURTH time** (C123 wave-dispatch,
  C126 record-entry, C127 data-arrangement-format, C128 failed-event):
  entries ground their COMPOUND unique-translation form, never the bare token.
- **Compound-surface searches can come up empty**: C128 ran 12 compound
  queries (operation/data/computation/write/verification/system/computer/
  machine/task/execution/hardware/engine-failure) — all 0. The carrier was
  found via the PLAIN surface search + semantic-field breadth instead. Don't
  assume compound searches always find the carrier; run both.
- **Old survey A6 corrected**: "moral/behavioral only" was stale — `slap kcif`
  (ProcessFailure) and `djat twot` (故障) are non-moral. Verify against the
  current dictionary every time.
- **Corroborating sense-sites matter**: the runtime failure-result constructor
  (`semantics_runtime.rs:96`) uses the same non-moral sense — note these as
  fit evidence beyond the primary code site.
- **Verdict tally**: wave ALREADY-EXISTS, atomic GAP, violation GAP, record
  ALREADY-EXISTS, layout ALREADY-EXISTS, failure ALREADY-EXISTS. The rename
  path for `return_layout_failure_pack_hex` is identifier-side: failedEvent +
  return + dataArrangementFormat (C127); pack is C71-BLOCKED (concept #7).

## What C129 proved (fold this in)

C129 researched `pack` → verdict **GAP** (data-pack / VLIW pack format
genuinely missing — a TRUE gap, not compound-only-grounded: no grounded form,
bare or compound). Lessons:

- **Distinguish true GAP from compound-only-grounded**: C123/C126/C127/C128
  found the concept existed but only its COMPOUND form grounded; C129 found
  NO grounded form at all. The verdict vocabulary must keep these distinct —
  they imply different fixes (identifier-side rename vs. human vocabulary
  decision).
- **Breadth is exhaustive**: 13 compound-surface queries + ~30 semantic-field
  surfaces (bundle/collection/package/cluster/wad/packet/payload/encode/
  archive/container/image/block/dump/byte/code/instruction/frame/executable/
  projection/codelet/encoded…) found no data-bundle carrier. Closest CS-
  adjacent senses (computer-message-packet, encode, computer-storage-dump,
  cluster, byte) are each a DIFFERENT concept — record why they don't fit.
- **Sole-carrier census is measured, not assumed**: 9 gate-flagged identifiers
  carry `pack` — 7 sole carriers + 2 co-carriers — confirming the survey's
  "7 sole carriers". Future students should census carriers per concept.
- **Verdict tally**: wave ALREADY-EXISTS, atomic GAP, violation GAP, record
  ALREADY-EXISTS, layout ALREADY-EXISTS, failure ALREADY-EXISTS, pack GAP.
  C71-BLOCKED stands as a legitimate vocabulary gap; only a future human
  decision (new entry/compound, or route through cluster/packer-family words)
  can clear the carriers.

## What C130 proved (fold this in)

C130 researched `mark` → verdict **ALREADY-EXISTS** (`tyec hye7t` /
`tagging-label` "attach a tag or label to" + `htis tyec` / `make-a-mark`).
Lessons:

- **Compound-only grounding confirmed a FIFTH time** (C123 wave-dispatch,
  C126 record-entry, C127 data-arrangement-format, C128 failed-event, C130
  tagging-label/make-a-mark): entries ground their COMPOUND unique-translation
  form, never the bare token.
- **Carrier census needs the gate's scan scope**: the gate scans
  `crates/pyac/src` only and skips `test_`-prefixed fns. C130 found exactly
  two fn names carrying `mark` — one gate-checked co-carrier + one
  pyac-vliw-core test fn outside the scan. Census per the gate's actual scope.
- **Survey corrections compound**: old A8 was partially stale (`label` DOES fit
  via `tyec hye7t`); needed-vocabulary Group C's "gloss itself IS grounded" is
  WRONG — `gloss` and `glosses` are both ungrounded. Correct these as you go.
- **Verdict tally**: wave ALREADY-EXISTS, atomic GAP, violation GAP, record
  ALREADY-EXISTS, layout ALREADY-EXISTS, failure ALREADY-EXISTS, pack GAP,
  mark ALREADY-EXISTS. `mark_unique_glosses` fails on `mark`+`glosses` — fix
  is identifier-side (human/rename loop), recorded not chased.

## Concept queue (in priority order)

1. `wave` — VLIW ready-wave: a batch of instructions ready for execution.
   Blocks `record_dependency_waves`, `execute_wave` (×2). Physical-wave
   metaphor candidate; check published parallel-computing usage.
2. `atomic` — all-or-nothing. Blocks `atomic_write`, `write_atomic`.
   Dictionary has nuclear/chemistry senses only; check published CS usage
   (the metaphor route).
3. `violation` — data-constraint breach. Blocks `analyze_violations`,
   `fix_unique_violations`, `apply_unique_violations`. Dictionary has
   moral/legal senses only; check published database/constraint usage.
4. `record` (verb, data-capture sense) — blocks `record_dependency_waves`.
5. `layout` (storage arrangement) — blocks `return_layout_failure_pack_hex`.
6. `failure` (non-moral) — same identifier.
7. `pack` (data bundle) — standing-blocked, 7 sole carriers; high leverage.
8. `mark`, `fix`, `apply`, `group`, `profile`, `grounding`, `verdict`,
   `rebuilt`, `form` — one at a time, in that order.

Group B (dead surfaces: `gcd`, `json`, `nonce`, `iter`, …) and Group C
(plural surfaces) come after Group A. See `needed-vocabulary.md` for the full
list — but treat its entries as UNVERIFIED search leads, not findings.

## Do NOT

- Do not edit `kwon/` (the dictionary) — proposals go to the human first.
- Do not edit `crates/` code — this is research, not renaming.
- Do not re-chase a concept already marked UNRESOLVED in
  `vocab-proposals/` unless new evidence exists.
- Do not propose a compound whose components you have not individually
  verified in the dictionary.
- Do not write `Signed-off-by:` or `teacher-tokens:` — teacher's job.
- Commit trailers: `Co-authored-by: <your model id>` + `harness: deepseek`
  (hook appends `tokens-used:`). Stage specific files only.
- Leave `scripts/strata-rename-loop.sh` and `scripts/dict-view.sh` alone.

## Gates

No code changes → no build gate needed. Your deliverable is the proposal doc
committed with the measured evidence. Keep it under 16 KB.