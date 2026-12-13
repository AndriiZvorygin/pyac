# Vocabulary proposal — `failure` (non-moral operation-failure sense)

*Student research: vocab-failure-c128, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md`. Methodological templates: C127's `layout.md`
(measure grounding first; compound-surface search method; compound-only grounding
pattern — confirmed a **fourth** time here; stale-survey correction), C123's
`wave.md` (ALREADY-EXISTS-yet-bare-token-un-grounded), the C124/C125 GAP precedents
(measure every companion token), and C126's `record.md` (semantic-field breadth
search).*

## English surface

**failure** — the non-moral failure sense: an operation that did not succeed (a
computation/data failure, not a moral/behavioral one). Blocks
`return_layout_failure_pack_hex` in the VLIW scheduler-probe code; concept #6 in
the duty-file queue.

## Goal definition (from real code sites)

- `return_layout_failure_pack_hex`
  (`crates/pyac/src/bin/pyac_dictionary/probes/codelets/scheduler.rs:332`; called
  from `probes/dispatch.rs:214-215`): builds the scheduler probe's codelet
  sequence, locates the terminal return sentence `[NAME, OUTPUT, NOMINATIVE,
  RETURN]`, duplicates it (`excess_return`) or removes it (deficient return),
  encodes the codelets into a pack, runs the CPU programlet executor
  (`implement_scheduled_probe`), **expects the executor to fail** with `klok hwit`
  (excess) / `pret hwit` (deficient), and returns the pack bytes as hex. The
  `failure` here is **the expected non-success of the executor on a malformed
  return-layout — the operation (programlet execution) did not succeed.**
- Corroborating sense-site (measured, not gate-flagged here): the runtime's
  failure-result constructor `pub const fn failure(error: u32, consumed_codelets:
  u32)` (`crates/pyac-vliw-core/src/semantics_runtime.rs:96`;
  `canonical_signature.rs:129`) builds a *non-success* result from an error code —
  the same non-moral sense. The `failure` token also appears in two test names
  (`mixed_pack_failure_reports_the_original_codelet_index`,
  `pipelined_failure_cancels_other_in_flight_actions`).

**Goal definition:** *an operation that did not succeed — a computational/
operational failure (the executor returns an error result because the codelet
layout is malformed), not a moral/behavioral failure (no agent fault, no ethical
dimension).*

## Code sites (measured)

Gate re-run 2026-12-12 (C127, `cargo test --release -q --test naming_gate --
--ignored`): 856 function names, 315 violations, 632 ungrounded word tokens —
matches the task file's counts.

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/bin/pyac_dictionary/probes/codelets/scheduler.rs:332` | `return_layout_failure_pack_hex` | layout, failure, pack, hex |

Call sites a rename must follow: `probes/dispatch.rs:214-215`.

**Companion-token grounding (measured — C124/C125 multi-token lesson):**
`return` is the **only** grounded token in the blocked identifier (via `fi`,
unique "return"). `layout`, `failure`, `pack`, `hex` are all un-grounded; so are
`failures`, the identifier forms `return-layout-failure-pack-hex` /
`returnLayoutFailurePackHex` and `layout-failure` / `layoutFailure`, and the
failure-family compounds `failure-mode`/`failureMode`, `operation-failure`/
`operationFailure`, `data-failure`/`dataFailure`, `computation-failure`/
`computationFailure`, `write-failure`/`writeFailure`, `verification-failure`/
`verificationFailure`. Companion notes (separate queued concepts, recorded so the
next student does not re-run them): `layout` — C127 ALREADY-EXISTS (`hfam hsuf` /
`data-arrangement-format`); `pack` — 17 entries, all physical container/group
senses, C71-BLOCKED (concept #7); `hex` — `hse2m` grounds "hexadecimal" (measured
grounded), the bare "hex" does not.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes;
concept-word set: 64,515 unique translations). Rendering note (from C123): the
search `text` field renders keys with a leading `su`; the authored glyph spellings
below are authoritative for `lookup-entry`.

1. **Measure grounding FIRST:** `grounding kwon failure failures layout pack hex
   return` → only `return` grounded (1/6). `grounding kwon failed-event
   failedEvent act-of-failure actOfFailure functional-loss functionalLoss
   computer-error computerError minimum-performance-failure
   minimumPerformanceFailure failure-to-act failureToAct` → **all grounded** (the
   compound forms). `grounding kwon failure-mode failureMode operation-failure
   operationFailure data-failure dataFailure computation-failure
   computationFailure write-failure writeFailure verification-failure
   verificationFailure return-layout-failure-pack-hex returnLayoutFailurePackHex
   layout-failure layoutFailure` → all un-grounded. `grounding kwon hexadecimal
   hse2m` → `hexadecimal` grounded; `hse2m` (a Pyac key, not an English word) not.

2. `search-dictionaryEntry kwon/reference.pyac en "failure"` → **5 matches**;
   `lookup-entry` run on each key:

   | Key | Unique translation | Definition | WordNet / SUMO | Glyph |
   |---|---|---|---|---|
   | `slap syek` | act-of-failure | "an act that fails" | n:00067456-n / SubjectiveAssessmentAttribute | `kwon/sl.pya:2681` |
   | `slap kcif` | **failed-event** | **"an event that does not accomplish its intended purpose"** | n:07332364-n / **ProcessFailure** (superclass-of) + SubjectiveAssessmentAttribute (equivalent-to) | `kwon/sl.pya:2475` |
   | `djon jyat` | debt-failure | "inability to discharge all your debts as they come due" | n:14502017-n / Attribute | — |
   | `hpat slap` | unsuccessful-person | "a person with a record of failing" | n:10292761-n / SocialRole | — |
   | `djat twot` | functional-loss | "loss of ability to function normally" (故障) | n:14083145-n / DiseaseOrSyndrome | `kwon/dj.pya:2064` |

   None carries bare "failure" as a unique translation (all five carry it only as
   a plain/lexical form), and none is a CS/data sense. But **`slap kcif` /
   `failed-event` carries the non-moral operation-failure sense**: "an event that
   does not accomplish its intended purpose", SUMO superclass-of **ProcessFailure**
   — the operational, non-moral failure. That is the code site's sense: the
   executor run on a malformed return-layout is an event/operation that did not
   accomplish its intended purpose.

3. **Compound-surface searches (C127 lesson):** all **0 matches** —
   operation-failure, data-failure, computation-failure, write-failure,
   verification-failure, system-failure, computer-failure, machine-failure,
   task-failure, execution-failure, hardware-failure, engine-failure. No
   CS-specific "failure" compound exists in the volume.

4. **Semantic-field breadth searches (C126 lesson):** error (6), malfunction (0),
   breakdown (3), non-success (0), unsuccessful (0), fail (10), failing (2),
   misfire (1), setback (1). Nearest non-moral operation senses — none carries the
   bare `failure` token or a CS/data-failure sense:
   - `kyut croc` (computer-error, grounded): "(computer science) the occurrence of
     an incorrect result produced by a computer" — the CS **error** sense (an
     incorrect result), adjacent to but distinct from failure (an operation that
     did not succeed).
   - `rwun hfut` (minimum-performance-failure, grounded): "failure to reach a
     minimum required performance" — a performance-shortfall sense.
   - `slap` (failure-to-act, grounded): "fail to do something; leave something
     undone" — verb, behavioral.
   - `slap hfuk` (misfire, grounded): "fail to fire or detonate" — physical verb.
   - `slap tsup` (mental-breakdown): health sense.

**Old-survey correction (`needed-vocabulary.md` A6):** the survey said failure had
"moral/behavioral senses only". Measured reality: of the five failure-surface
entries, `slap kcif` (failed-event, ProcessFailure) and `djat twot`
(functional-loss, 故障) are **non-moral** (operational / machine); only `hpat slap`
(unsuccessful-person) is person/behavioral-framed. The survey's conclusion is
stale; C124's "trust measurement over stale lists" and C127's "old surveys go
stale" lessons apply.

## Gate question: does anything ground the bare token `failure`?

**No — measured.** The gate builds its concept-word set from unique translations
only. `failure` and `failures` are un-grounded; the compound forms `failed-event`
/ `failedEvent`, `act-of-failure` / `actOfFailure`, `functional-loss` /
`functionalLoss`, `failure-to-act` / `failureToAct` are grounded (via `slap kcif`,
`slap syek`, `djat twot`, `slap`). So the non-moral operation-failure concept
grounds its **compound** forms, not the bare token — the C123 `wave-dispatch` /
C126 `record-entry` / C127 `data-arrangement-format` pattern, **confirmed a fourth
time**. `return_layout_failure_pack_hex` fails on `layout` + `failure` + `pack` +
`hex` (all measured), so grounding bare `failure` alone would not clear it either.

## External grounding

Not required — two-tier rule: existing entry, so its own source links are the
grounding. `slap kcif` carries WordNet n:07332364-n (exact-sense, Open English
WordNet 2025) and SUMO ProcessFailure (superclass-of) + SubjectiveAssessmentAttribute
(equivalent-to), recorded at `kwon/sl.pya:2475-2481`; per rule 2, sense ids are
citations, not keys.

## Metaphor analysis

No physical→digital bridge is needed: `slap kcif` / `failed-event` is already the
general operational-failure sense ("an event that does not accomplish its intended
purpose", ProcessFailure) — it applies to a computation directly (a computation is
an event/process), not as a metaphor. The other failure-surface entries are
financial (debt-failure), person (unsuccessful-person), or machine-health
(functional-loss); none is needed.

## Candidate compounds

None. The new-compound path was considered and rejected:

- The concept is not missing — `slap kcif` / `failed-event` carries the non-moral
  operation-failure sense — so the full-verification path for a new compound is not
  needed (C126/C127 precedent).
- Rule 4: never invent Pyac spellings or compounds — a human decision. No new
  compound is proposed.
- Do not propose new compounds lightly: the grounded compound form
  (`failed-event`/`failedEvent`) already gives the rename loop a path.

## Rejected alternatives

- **`slap syek` (act-of-failure)**: "an act that fails" — act framing; grounds only
  act-of-failure/actOfFailure; not the operation/event sense. (Non-moral, but
  `failed-event` is the better carrier.)
- **`djon jyat` (debt-failure)**: financial/bankruptcy sense; not operational.
- **`hpat slap` (unsuccessful-person)**: person/behavioral sense ("a person with a
  record of failing") — the moral/behavioral framing the old survey described; not
  the operation sense.
- **`djat twot` (functional-loss)**: "loss of ability to function normally" (故障)
  — machine/health failure (DiseaseOrSyndrome), adjacent but about loss of
  function, not "operation did not succeed".
- **`kyut croc` (computer-error)**: the CS **error** sense (incorrect result), a
  different concept from failure (operation did not succeed); grounds
  "computer-error".
- **`rwun hfut` (minimum-performance-failure)**: performance-shortfall sense; not
  the general operation-failure.
- **`slap` (failure-to-act), `slap hfuk` (misfire)**: verb/physical senses; not the
  noun operation-failure.
- **Grounding bare "failure" alone**: would not clear
  `return_layout_failure_pack_hex` anyway — the gate also flags layout, pack, hex
  (measured). A vocabulary-only failure addition leaves the identifier blocked.

## Verdict

**ALREADY-EXISTS.**

1. **The concept has an existing grounded entry.** The non-moral operation-failure
   sense is carried by `slap kcif`, unique translation `failed-event`, definition
   "an event that does not accomplish its intended purpose" (WordNet n:07332364-n,
   SUMO ProcessFailure superclass-of). This is exactly the code site's sense: the
   executor run on a malformed return-layout is an event/operation that did not
   accomplish its intended purpose.
2. **Gate question answered (measured).** `slap kcif` grounds the compound forms
   `failed-event` / `failedEvent`, not the bare token `failure` — the C123/C126/
   C127 compound-form grounding pattern, confirmed a fourth time. The bare
   `failure`/`failures` and all failure-family compounds (operation-failure,
   data-failure, …) are un-grounded.
3. **No vocabulary action is needed for `failure`.** Clearing
   `return_layout_failure_pack_hex` is an identifier-side decision (human / rename
   loop): the identifier fails on `layout` + `failure` + `pack` + `hex` (all
   measured; `return` is the only grounded token, via `fi`), so a vocabulary-only
   failure addition would not clear it regardless. A rename would have to build on
   grounded components (`failedEvent` form, `return`, and whatever clears
   layout/pack/hex — layout is C127 ALREADY-EXISTS via `dataArrangementFormat`,
   pack is C71-BLOCKED concept #7). Recorded here, not chased.
4. **Old survey A6 corrected.** `needed-vocabulary.md` said failure had "moral/
   behavioral senses only"; measured, `slap kcif` (failed-event) and `djat twot`
   (functional-loss) are non-moral. The survey is stale.
5. **Not PROPOSABLE / not GAP.** The concept is not missing (so not GAP), and no
   new compound is proposed (rule 4; none needed).
6. **Do not re-chase.** No new "failure" entry, no bare-failure sense, and no
   metaphor search is needed. `failure` is a co-carrier in
   `return_layout_failure_pack_hex`; a failure-concept decision touches that
   identifier (and the runtime `failure` constructor noted above).