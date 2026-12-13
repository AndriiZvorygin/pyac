# Vocabulary proposal — `record` (data-capture verb sense)

*Student research: vocab-record-c126, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md`. Methodological templates: C123's `wave.md` (measure
grounding first; the ALREADY-EXISTS-yet-bare-token-un-grounded pattern) and the
C124/C125 GAP precedents (measure every companion token; grounding-as-data).*

## English surface

**record** — the data-capture verb sense: to capture/preserve information (to
record a dependency). Blocks `record_dependency_waves` in the VLIW core.

## Goal definition (from real code sites)

The code needs the verb sense "capture/preserve information" — not the noun
sense "a recording object", not the legal/moral sense:

- Trait `DependencyActionExecutor::record_dependency_waves`
  (`crates/pyac-vliw-core/src/semantics_runtime/dependency_execution.rs:48-50`):
  "Report the normalized graph's static topological depth for worker diagnostics.
  Completion-driven execution may use fewer host barriers." Signature:
  `fn record_dependency_waves(&mut self, _wave_count: usize)`.
- Call site (`dependency_execution.rs:356-374`): `build_dependency_waves` computes
  the graph's ready-wave count; `executor.record_dependency_waves(wave_count)`
  hands that static depth to the executor before dispatch begins.
- Probe impl (`crates/pyac/src/bin/pyac_dictionary/probes/dispatch.rs:497`):
  `self.wave_count = wave_count;` — captures the count into probe state.
- CUDA impl (`crates/gpu/worker/src/gpu/cuda.rs:1603`):
  `self.cuda_wave_count = wave_count;` — captures into the device executor.

**Goal definition:** *capture and preserve the dependency graph's static
topological depth (ready-wave count) in the executor's state so worker diagnostics
can report it.* That is the data-capture verb sense — to make a record of / to
capture information — not the noun sense and not the legal/moral sense.

## Code sites (measured)

Gate scan scope — `crates/pyac/src`. Output of
`cargo test --release -q --test naming_gate -- --ignored`, re-run 2026-12-12
(checked 856 function names, 315 violations, 632 ungrounded word tokens):

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/bin/pyac_dictionary/probes/dispatch.rs:497` | `record_dependency_waves` (`ProbeDependencyExecutor`) | record, dependency, waves |

Same identifier family outside the gate scan scope (a rename must follow):

- `crates/pyac-vliw-core/src/semantics_runtime/dependency_execution.rs:50` — trait
  default (no-op) + doc; call site at `:374`
- `crates/gpu/worker/src/gpu/cuda.rs:1603` —
  `CudaDependencyWaveExecutor::record_dependency_waves`

Companion-token note: two further gate-flagged identifiers carry the `records`
token in the **noun** sense (data record — profile record sentences in the volume;
a distinct concept, recorded so a bare-`records` decision accounts for them):

- `crates/pyac/src/dictionary/legal_record.rs:94` — `profile_records_v9`
  (ungrounded: profile, records)
- `crates/pyac/src/dictionary/specified_beginning.rs:198` — `read_profile_records`
  (ungrounded: profile, records)

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes):

1. **Measure grounding FIRST** (C123/C124 lesson — the gate's own measurement
   tool). `cargo run --release -q --bin pyac-dictionary -- grounding kwon record
   records dependency dependencies waves record-dependency-waves
   recordDependencyWaves`:

   | Token | Verdict |
   |---|---|
   | record | un-grounded |
   | records | un-grounded |
   | dependency | un-grounded |
   | dependencies | un-grounded |
   | waves | un-grounded |
   | record-dependency-waves | un-grounded |
   | recordDependencyWaves | un-grounded |

   **0/7 grounded** (concept-word set: 64,515 unique translations). C123's
   measurement (`record` ✗) is verified, and extended: every companion token of
   the blocked identifier is un-grounded today. Two more measurements:
   `grounding kwon record-entry recordEntry` → **both grounded** (via `dwut syak`,
   below); `grounding kwon entry entries` → both un-grounded.

2. `cargo run --release -q --bin pyac-dictionary -- search-dictionaryEntry
   kwon/reference.pyac en "record"` → 9 entries carry "record" as a **plain**
   translation. `lookup-entry` run on each key (authored glyph spellings confirmed
   in `kwon/`):

   | Key | Unique translation | Definition | POS | WordNet / SUMO |
   |---|---|---|---|---|
   | `dyim hdic` | phonograph-record | "sound recording consisting of a disk with a continuous groove" | noun (object) | n:03930191-n / AudioRecording |
   | `ksik slak` | win-loss-record | "the number of wins versus losses and ties a team has had" | noun (object) | n:13618229-n / ConstantQuantity |
   | `crun dwut` | legal-record | "a document that can serve as legal evidence of a transaction" | noun (object) | n:13424816-n / Certificate |
   | `crun hdic` | record-of-accomplishments | "the sum of recognized accomplishments" | noun (object) | n:00048486-n / SubjectiveAssessmentAttribute |
   | `lwat hpuk` | record-book | "a compilation of the known facts regarding something or someone"; verb link v:02503785-v "record a charge in a police register" | noun (+ verb link) | n:06649049-n, v:02503785-v / FactualText, RegulatoryProcess |
   | `lwat hfas` | criminal-record | "a list of crimes for which an accused person has been previously convicted" | noun (object) | n:06502164-n / Text |
   | `pcat tyac` | read | "indicate a certain reading" (plain forms include record, register, show) | verb | v:00924838-v / Process |
   | `dwut syak` | **record-entry** | **"make a record of"** (plain forms: enter, put down, record) | **verb — data capture** | v:01002259-v / **Writing** |
   | `dwut hdic` | permanent-record | "anything (such as a document or a phonograph record or a photograph) providing permanent evidence of or information about past events"; verb link v:02477113-v "record in writing" | noun (+ verb link) | n:06659969-n, v:02477113-v / Text, Writing |

   **None of the 9 carries bare "record" as a unique translation** — every unique
   translation is a compound (or, for `pcat tyac`, a different word "read"). Plain
   `ryan` forms ground nothing (C123's gate mechanics). The data-capture **verb**
   sense is present exactly once: `dwut syak` / `record-entry` / "make a record of"
   (`kwon/dw.pya:2564`, unique row at `:2568`).

3. Verb-sense reinforcement via breadth searches (C125 lesson — search wide before
   concluding). Surfaces run: `capture` (9), `preserve` (4), `log` (6), `register`
   (7), `inscribe` (3), `transcribe` (4), `document` (5), `archive` (1), `commit`
   (4), `note` (11), `store` (4). Two further entries carry the capture sense:
   - `pfif dwut` (`kwon/pf.pya:2209`) — unique **detailed-record**, definition
     **"record in detail"** (`:2211`), WordNet v:01004342-v, SUMO
     ContentDevelopment. A second verb entry for the capture sense.
   - `hlo2k` — unique **logs**, definitions "a segment of the trunk of a tree when
     stripped of branches" + verb "enter into a log, as on ships and planes"
     (v:01004526-v; SUMO WoodArtifact + Writing). Logbook-keeping verb, but the
     unique translation is the plural "logs" tied primarily to the tree-trunk sense.

## Gate question: does any entry ground the bare token `record`?

**No — measured.** The gate (`crates/pyac/tests/naming_gate.rs`, sharing
`crates/pyac/src/dictionary/concept_word.rs`) builds the concept-word set from
**unique translations only** and matches each `_`-split identifier token against
(a) an exact match as a complete unique translation, or (b) a hyphen-removed
CamelCase gloss. Measured: `record`, `records` un-grounded; `record-entry`,
`recordEntry` **grounded** (via `dwut syak`). So `dwut syak` grounds the
**compound** `record-entry` (and `recordEntry`), not the bare token `record` —
exactly C123's `wave-dispatch`/`waveDispatch` pattern. The blocked identifier
fails on `record` and would still fail on `dependency` + `waves` (all measured
un-grounded), so grounding bare `record` alone would not clear it either.

## External grounding

Not required — two-tier rule: existing entry, so its own source links are the
grounding. `dwut syak` carries WordNet v:01002259-v (exact-sense, Open English
WordNet 2025) and SUMO Writing (subsumed-by); `pfif dwut` carries v:01004342-v
and SUMO ContentDevelopment. Per rule 2, sense ids are citations, not keys (they
renumber between WordNet releases); the Pyac spelling is the identity. No
external citation paperwork is needed for research on what the dictionary already
contains. (Published CS usage of "record" as an information-capture verb is
standard — event records, audit logs — but the concept is not missing, so no
grounding-as-data record is needed here, unlike C124/C125's GAP cases.)

## Metaphor analysis

No physical→digital bridge is needed. The verb sense is already abstract/
writing-based in the dictionary: `dwut syak` ("make a record of") and `pfif dwut`
("record in detail") are SUMO **Writing** / ContentDevelopment senses — the
capture-of-information sense is attested as-is, not as a metaphor carried over
from a physical sense. The noun/object senses (phonograph-record, legal-record,
permanent-record, …) are the "recording object" family; they do not carry the
verb sense and are not the grounding for `record_dependency_waves`.

## Candidate compounds

None. No new compound is proposed:

- The concept already exists (`dwut syak` / `record-entry`; reinforced by
  `pfif dwut` / `detailed-record`), so the full-verification path for a new
  compound is not needed.
- Rule 4 (human-mandated): never invent Pyac spellings or compounds — that is a
  human decision. A proposal names the CONCEPT and the EVIDENCE; the human
  chooses the word.

## Rejected alternatives

- **The 9 "record" entries** (table above): 7 noun/object senses; 1 verb whose
  unique translation is "read" (`pcat tyac`); 1 verb data-capture (`dwut syak`).
  Only `dwut syak` carries the target sense; none grounds the bare token.
- **`lwat hpuk` (record-book)**: carries verb link v:02503785-v ("record a charge
  in a police register") — an official-entry verb sense — but its unique
  translation is the noun "record-book"; does not ground "record".
- **`dwut hdic` (permanent-record)**: carries verb link v:02477113-v ("record in
  writing"), but its unique translation is the noun/object sense; does not ground
  "record".
- **`pcat tyac` (read)**: a verb, but its unique translation is "read" ("indicate
  a certain reading" — an instrument/meter sense); "record" is only a plain form.
  Does not fit the capture sense and does not ground "record".
- **`pfif dwut` (detailed-record)**: fits the capture sense ("record in detail")
  but its unique translation is the compound "detailed-record"; grounds
  "detailed-record"/"detailedRecord", not "record".
- **`hlo2k` (logs)**: the verb "enter into a log" is logbook-keeping, tied to the
  tree-trunk/logbook sense; the unique translation is the plural "logs". Not the
  target token.
- **intangible-capture** ("succeed in representing or expressing something
  intangible"): artistic-expression sense, not data capture; does not ground
  "record".
- **message-log / brief-written-record / archive / speech-transcription /
  depositary / cd-r**: noun, transcription-specific, or physical-storage senses;
  none carries the bare data-capture verb token "record".
- **Grounding bare "record" alone**: would not clear `record_dependency_waves`
  anyway — the gate also flags `dependency` and `waves` (measured). A
  vocabulary-only "record" addition leaves the identifier blocked.

## Verdict

**ALREADY-EXISTS.**

1. **The concept has an existing grounded entry.** The data-capture verb sense is
   `dwut syak`, unique translation `record-entry`, definition "make a record of"
   (WordNet v:01002259-v, SUMO Writing) — reinforced by `pfif dwut` /
   `detailed-record` / "record in detail" (v:01004342-v). That is exactly the
   sense `record_dependency_waves` needs: capture/preserve the wave count for
   diagnostics.
2. **Gate question answered (measured).** `dwut syak` grounds the compound forms
   `record-entry` / `recordEntry`, not the bare token `record` (0/7 grounded for
   record/records/dependency/dependencies/waves + both compound identifier
   forms; record-entry/recordEntry grounded). This is C123's
   `wave-dispatch`/`waveDispatch` pattern: the concept exists, the bare token does
   not ground.
3. **No vocabulary action is needed for `record`.** Clearing
   `record_dependency_waves` is an identifier-side decision (human / rename loop):
   the identifier fails on `record` AND `dependency` AND `waves` (all measured
   un-grounded), so a vocabulary-only "record" addition would not clear it
   regardless. A rename would have to build on grounded components (e.g. the
   grounded `recordEntry` compound form, or another grounded set). Recorded here,
   not chased.
4. **Not PROPOSABLE / not GAP.** The concept is not missing (so not GAP), and no
   new compound is proposed (rule 4 — human decision; and none is needed, since
   the sense exists).
5. **Do not re-chase.** The data-capture verb sense exists and is grounded as a
   compound; no new "record" entry/sense is needed for it. The remaining blockers
   (`dependency`, `waves`, and the bare-token-vs-compound gap) are identifier-side
   / separate-concept decisions. Note also that `profile_records_v9` and
   `read_profile_records` carry the `records` token in the **noun** (data-record)
   sense — a distinct concept a bare-`records` decision would also touch.
