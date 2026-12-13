# Vocabulary proposal — `violation` (data-constraint breach sense)

*Student research: vocab-violation-c125, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md`. Methodological template: C123's `wave.md` (measure
grounding first) and C124's `atomic.md` (GAP precedent, grounding-as-data).*

## English surface

**violation** — the data-constraint sense: an entry with multiple/duplicate/missing
unique translations (a constraint breach). Blocks `analyze_violations`,
`fix_unique_violations`, `apply_unique_violations`.

## Goal definition (from real code sites)

- `analyze_violations` (`crates/pyac/src/bin/pyac_dictionary/fix_unique_violations.rs:27`):
  scans the dictionary volume for three classes of unique-translation constraint
  breach and reports them: (1) entries with multiple unique translations ("should
  have at most one"), (2) duplicate unique translations across entries ("should be
  unique"), (3) entries without unique translations ("should have one for
  disambiguation").
- `fix_unique_violations` (`fix_unique_violations.rs:16`): dispatch — `--apply`
  routes to `apply_fixes` (`fix_unique_violations.rs:134`), otherwise analyzes.
- `apply_unique_violations` (`crates/pyac/src/bin/pyac_dictionary/apply_unique_violations.rs:13`):
  applies fixes for the same three breach classes (keep the first unique
  translation, add disambiguation for duplicates, promote the first lexical
  translation for missing ones).
- Dispatched from `crates/pyac/src/bin/pyac-dictionary.rs:179` as the
  `fix-unique-violations` command.

**Goal definition:** *a breach of the dictionary's unique-translation data
constraint: an entry carrying multiple unique translations, two entries sharing one
unique translation, or an entry carrying none.* That is the formal/data
constraint-violation sense — not the moral/legal/behavioral sense of "violation".

## Code sites (measured)

Output of `cargo test --release -q --test naming_gate -- --ignored` (checked 856
function names, 315 violations, 632 ungrounded tokens):

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/bin/pyac_dictionary/apply_unique_violations.rs:13` | `apply_unique_violations` | apply, violations |
| `crates/pyac/src/bin/pyac_dictionary/fix_unique_violations.rs:16` | `fix_unique_violations` | fix, violations |
| `crates/pyac/src/bin/pyac_dictionary/fix_unique_violations.rs:27` | `analyze_violations` | analyze, violations |
| `crates/pyac/src/bin/pyac_dictionary/fix_unique_violations.rs:134` | `apply_fixes` (the `--apply` path) | apply, fixes |

Companion-token grounding (measured with the gate's `grounding` command, below):
`unique` is the only grounded token in this family (via `nwuk`, unique translation
"unique", WordNet s:00507765-s, "radically distinctive and without equal").
`analyze`, `fix`, `apply`, `translations` are all un-grounded. (`translations` is
not a token of these three identifiers, but it blocks the related
`fix-unique-translations` command family, measured here for the record.)

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes):

1. **Measure grounding FIRST** (C123/C124 lesson):
   - `grounding kwon violation violations unique-violations uniqueViolations` →
     **0/4 grounded** — all four un-grounded. The old survey's "all moral/legal"
     result still holds for grounding.
   - `grounding kwon analyze fix unique apply translations` → only `unique`
     grounded; `analyze`, `fix`, `apply`, `translations` un-grounded.

2. `search-dictionaryEntry kwon/reference.pyac en "violation"` → 4 matches;
   `lookup-entry` run on each key (glyph spellings confirmed in `kwon/`):

| Key | Unique translation | Definition | "violation" role | WordNet |
|---|---|---|---|---|
| `zlak tyot` (zl.pya:363) | agreement-disregard | an act that disregards an agreement or a right | plain lexical form | n:00772032-n |
| `txic` (tx.pya:2761) | incursive | a crime less serious than a felony | plain lexical form | n:00771759-n, s:01633742-s, v:01128786-v |
| `txic hsen` (tx.pya:2858) | unauthorized-property-entry | entry to another's property without right or permission | plain lexical form | n:00734781-n |
| `hruc hdis` (hr.pya:11696) | irreverence | a disrespectful act | plain lexical form | n:00747530-n |

**None of the 4 carries "violation" as a unique translation** — every one is a
plain `ryan` form, which grounds nothing (C123's gate mechanics). All 4 senses are
moral/legal/behavioral (SUMO: NormativeAttribute ×2, Trespassing,
SubjectiveAssessmentAttribute).

3. Metaphor-route searches (violation = a constraint being broken):
   - `en "constraint"` → 3: `ryun bwit` constraining-act ("the act of constraining"
     — the imposition side, not a breach), `bwit drot` unbridled, `srit cra7t`
     motion-retarding-device.
   - `en "breach"` → 4: `slap htup` promise-breach ("a failure to perform some
     promised act or obligation", n:00069721-n), `hbop plin` dike-breach ("an
     opening (especially a gap in a dike or fortification)", n:09251708-n —
     physical), `tra2p` go-against ("act in disregard of laws, rules, contracts,
     or promises", v:02572443-v), `htif hbop` falling-out (social separation).
   - `en "infraction"` → 1: `txic` (already counted above).
   - `en "transgression"` → 3: `cwak kfan` evildoing, `hkin bwit`
     boundary-transgression ("the action of going beyond or overstepping some
     boundary or limit", n:00746160-n — spatial), `hmit crup` marine-transgression.
   - `en "contravention"` → 0; `en "data-constraint"` → 0; `en "offense"` → 3
     (military/scoring, irrelevant); `en "uniqueness"` → 1: `klaf hdun` uniqueness
     ("the quality of being one of a kind", n:04770905-n — the property side, not
     a breach).

**No entry carries a data-constraint/constraint-breach sense.** The metaphor route
has no dictionary anchor: the nearest senses are normative/legal (laws, rules,
contracts, promises) or physical/spatial (dike, boundary), never formal/system
constraints.

## External grounding

Not required (no NEW compound or sense proposed). Recorded as a finding per C124's
"grounding as data" lesson: the data-constraint-breach sense is standard published
CS usage. PostgreSQL documentation, Appendix A (Error Codes), defines "Class 23 —
Integrity Constraint Violation" with condition names `integrity_constraint_violation`
(23000), `not_null_violation` (23502), `foreign_key_violation` (23503),
`unique_violation` (23505), `check_violation` (23514), `exclusion_violation`
(23P01); its error-report text references "the name of the unique constraint that
caused a unique_violation error". The blocked identifiers mirror this published
usage exactly — `unique_violation` is PostgreSQL's name for the duplicate-unique-key
breach these tools detect and fix. Recorded for a future human decision, not as a
proposal.

## Metaphor analysis

Physical→digital bridge: "breach" (a hole in a dike/fortification, `hbop plin`) or
"transgression" (overstepping a boundary, `hkin bwit`) → formal constraint breach.
Published CS usage attests the bridge (PostgreSQL Class 23, above). But the
dictionary carries no entry with a general "rule/constraint being broken" sense in
a formal/system domain — the closest (`tra2p` go-against, `slap htup`
promise-breach) are normative/legal (SUMO NormativeAttribute) and about human
promises/laws/contracts, not data-model constraints. There is no existing entry to
extend digitally; the metaphor route would require a NEW sense, not a reuse.

## Candidate compounds

None. No new compound is proposed:

- Rule 4 (human-mandated): never invent Pyac spellings or compounds — that is a
  human decision. A proposal names the CONCEPT and the EVIDENCE; the human chooses
  the word.
- No verified Pyac roots exist for the data-constraint-breach concept, so the
  full-verification path ("every component verified individually, citations for the
  new sense") cannot be executed honestly.

## Rejected alternatives

- **The 4 "violation" entries** (`zlak tyot`, `txic`, `txic hsen`, `hruc hdis`):
  plain lexical forms, moral/legal/behavioral senses, do not ground the token.
- **`tra2p` (go-against)**: "act in disregard of laws, rules, contracts, or
  promises" — the closest textual overlap ("rules"), but normative/legal domain,
  an act of disregard rather than a data-state breach, and it does not ground
  "violation". Near miss; does not fit.
- **`slap htup` (promise-breach)**: failure to perform a promised act or
  obligation — interpersonal/legal, not data-constraint; does not ground "violation".
- **`hbop plin` (dike-breach)**: physical opening in a dike/fortification; the
  physical-breach metaphor candidate, but no formal-constraint sense and no token
  grounding.
- **`ryun bwit` (constraining-act)**: the imposition side (the act of constraining),
  not the breach side.
- **contravention / data-constraint**: no dictionary entries.

## Verdict

**GAP.**

1. **Not ALREADY-EXISTS.** No dictionary entry carries the data-constraint/
   constraint-breach sense. Measured across 9 search surfaces (`violation`,
   `constraint`, `breach`, `infraction`, `transgression`, `contravention`,
   `offense`, `uniqueness`, `data-constraint`); every hit is moral/legal/
   behavioral/physical/spatial, none fits, and the 4 "violation" keys carry the
   word only as a plain lexical form.
2. **Not PROPOSABLE.** Rule 4 — never invent Pyac spellings; no verified Pyac
   roots for this concept, so the full-verification path for a new compound cannot
   be executed honestly.
3. **It is a GAP.** The concept is confirmed missing; the grounding command shows
   `violation`/`violations` un-grounded today (0/4). Published CS grounding exists
   (PostgreSQL Class 23 integrity-constraint violations, `unique_violation`) if a
   human chooses to create a new sense — recorded as data, not a proposal.
4. **Even filling the gap would not clear the identifiers on its own.** The gate
   flags `analyze_violations` on analyze+violations, `fix_unique_violations` on
   fix+violations, `apply_unique_violations` on apply+violations (measured). Only
   `unique` is grounded in this family. A vocabulary-only "violation" addition
   leaves all three still blocked; the analyze/fix/apply tokens (and possibly an
   identifier rename) must also be addressed — identifier-side / human decision,
   recorded here, not chased.
5. **Do not re-chase.** The concept is confirmed missing; no existing entry fits;
   the metaphor route has no anchor; and the identifiers carry second ungrounded
   tokens regardless.