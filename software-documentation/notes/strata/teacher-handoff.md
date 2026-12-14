# Teacher handoff — strata vocabulary rename loop

This note is the handoff for the "teacher" (the DSH session orchestrating work).
There is no separate teacher worker process. The teacher is a Glyph Cluster DSH
session that dispatches `strata` student subagents, verifies their output, logs
it, and keeps going. The student does the renames; the teacher does not edit
`.rs` vocabulary names except a two-line unblock.

## Goal (source of truth)

- DSH goal: `goal-3e3d04ec-eff7-4e5b-9186-dcb0ca62d250` (armed). Read with
  `get_goal`; rearm with `update_goal action=resume` after session
  resume/fork/disarm. The goal text carries the standing rules.
- Objective: rename ungrounded function/variable names in `crates/pyac/src` so
  they align with the dictionary, while moving toward an 80:20 student:teacher
  token ratio. Do not invent vocabulary (human decision).

## Where state lives

| what | where |
|---|---|
| goal | DSH goal `goal-3e3d04ec-eff7-4e5b-9186-dcb0ca62d250` |
| this handoff | `software-documentation/notes/strata/teacher-handoff.md` |
| run log (TSV) | `software-documentation/notes/strata/records/auto-rename.tsv` |
| task prompt given to students | `software-documentation/notes/strata/task-vocabulary-rename.md` — the in-repo duty file for rename loop, refreshed with lessons before every dispatch; its git history is the version record (no `/tmp` copy, so a reboot cannot lose the task) |
| vocabulary split duty file | `software-documentation/notes/strata/task-vocabulary-split.md` — for multi-synset defect fixes; documents compound-first policy and shard-structure-is-not-a-constraint lesson |
| definitions workstream duty file | `software-documentation/notes/strata/task-vocabulary-definitions.md` — define the blocked/dead-literal words (human decision 2026-12-12); documentation-only |
| word definitions record | `software-documentation/notes/strata/records/word-definitions.md` — created on first definitions dispatch; one entry per blocked/dead word |
| rename rule / rubric | `software-documentation/notes/strata/task-vocabulary-rename.md`, `software-documentation/notes/strata/rubric.md`, `software-documentation/notes/strata/task-template.md` |
| optional shell loop (NOT used) | `scripts/strata-rename-loop.sh` — dry-run only reference; do not use as the driver |
| ratio measurement | `scripts/ratio.sh` |
| session measurement | `scripts/measure-session.sh <session-id>` |
| commit cost report | `scripts/commit-costs.sh` |
| student model profile | `~/.dsh/profiles/strata-iq4xs/cordis.patch.yml` (provider `strata`, model `qwen4-35b-a3b-ud-iq4-xs`, reasoning efforts `off/low/high/xhigh`) |
| model endpoint | `http://127.0.0.1:8081/v1` (strata, OpenAI-compatible; warm via Pyash Housekeeper if cold) |
| session logs | `~/.dsh/sessions/--home-htaf-pyac-pyac--/<id>/session.v4.jsonl.zstd` |

## Current state (as of 2026-12-14 10:09)

### 2026-12-14 10:09 — C190 (021) PASS: gate 502/268 -> 501/268; `clause` fully grounded (0 carriers)

Task 021 landed commit `cef03ca0` (signed off; the student's `1a99bc11` amended by
`teacher-signoff.sh`). The student grounded the **last** `clause` carrier:
`results_render_inside_the_signatureMark_clause` ->
`results_render_inside_the_signatureMark_grammaticalClause` (`dictionary/interpret.rs`,
test-only fn, zero call sites) + a grounding doc comment. Grounded via `myoc drat`
"grammatical-clause" (OEWN 2025 n:06325134-n) — the same entry C189 used, completing
the `clause` campaign: C189 grounded one carrier, C190 grounded the last, so `clause`
now has **0 carriers**.

Gate re-measured by the teacher: **502/268 -> 501/268** (N 856). Carrying names hold
at 268 because the renamed name still carries `render` (co-carried, left for a future
task). Trailers correct; no kwon/volume edits; the pre-existing `cited_concept_senses`
["di"] failure undisturbed. Run ~80 min (08:39 dispatch -> ~10:00 land) on the
qwen4/strata subagent route. Student 2.2M / teacher 5.7M tokens. Logged as **C190
PASS** in the TSV.

**Pipeline / open decision:** 023 is buffered in `input/` as the next task, but the
user asked how to massively streamline the loop and I am awaiting their direction
(gate tweak vs parallel + pre-scoped dispatch) before dispatching 023 — so no new
student is in flight. The teacher's own spend this window (5.7M) is itself part of
the cadence problem being examined.

### 2026-12-14 08:56 — status: 022 student complete; 021 reclaimed + in flight (qwen4)

022 (C189) student fully complete — result + artifact recorded, record archived to
`produce/success/` (status closed). Task 021, orphaned when the deepseek executor died
~06:12, reclaimed + dispatched as qwen4 subagent `student-021-qwen4` (~08:39,
one-at-a-time); task-file header updated to strata/qwen4. 023 buffered in `input/` as
the next dispatch once 021 lands. No gate change (021 not landed). Teaching: folded
022's Surprise #1 into the task template — `model-id.sh` / `token-usage.sh` DO work
under this harness (session log via `DSH_SESSION_ID` under `~/.dsh/sessions/`).

### 2026-12-14 08:01 — C189 (022) PASS: gate 503/268 -> 502/268; first subagent dispatch (deepseek executor dead)

Task 022 landed commit `6606b64b` (signed off). This is the **first subagent
dispatch**: the user's deepseek queue executor died ~06:12 (task 021 orphaned,
zero progress) and the user authorized deploying qwen4 subagents directly as a
fallback. I dispatched a `strata/qwen4-35b-a3b-ud-iq4-xs` subagent (xhigh) for 022.

The student grounded `clause` -> `grammaticalClause`: test fn
`signatureMark_reads_result_types_from_the_clause` ->
`signatureMark_reads_result_types_from_the_grammaticalClause` (`decode.rs`,
`operation_signature_tests` mod) plus a grounding doc comment. Grounded via
`myoc drat` "grammatical-clause" (WordNet n:06325134-n). Gate re-measured by the
teacher: **503/268 -> 502/268** (N 856) — sole carrier grounded (`clause`
replaced by grounded `grammaticalClause`, so carrying names hold at 268 while the
violation count drops by one). Trailers correct (`Co-authored-by: strata/qwen4…`,
`harness: deepseek`, `tokens-used: 7.8M` hook-read); no kwon/volume edits; the
pre-existing `cited_concept_senses` ["di"] failure undisturbed (suite 283 passed /
1 known).

**Operational notes (qwen4/strata subagent route):** the run took ~78 min vs the
~21 min deepseek baseline — transient strata `pi-ai stream idle timeout` (300s)
errors, the student stuck in an announce-but-don't-call loop (a DSH Sequence Guard
injection ~07:14 corrected it), and 30s tool-call timeouts. The route works but is
slow/unstable right now; the student spent 7.8M tokens (bulk cache-read over the
69-step run). 021 stays orphaned in `runtime/` for reclaim; 023 is buffered in
`input/`.

Signed off `6606b64b` (teacher-tokens 9.3M). Logged as **C189 PASS** in the TSV.

### 2026-12-14 06:14 — C188 (020) PASS: gate 504/269 -> 503/268; the C187 lesson worked

Task 020 landed commit `8c8a1a9f` (signed off). The student grounded `total` ->
`wholeAmount` on `total_extentFromBeginningToEnd` -> `wholeAmount_extentFromBeginningToEnd`
(`dictionary/vehicle_window.rs`, private method + 1 call site). `total` was the
**sole gate-checked carrier**, so the rename cleared the word completely (1 -> 0)
*and* dropped a carrying name — the strongest single-rename shape. Grounded via
`hnuc tyus` "the whole amount" (WordNet n:04360881-n, carries `total` as a lexical
form); the student rejected the second surface `tyus hwaf` "full-quantity" as a
different sense. Gate re-measured by the teacher: **504/269 -> 503/268** (N 856).
Trailers correct; tokens honestly "unavailable"; no kwon/volume edits; the
pre-existing `cited_concept_senses` ["di"] failure undisturbed.

**The C187 lateral-rename lesson paid off immediately:** the 020 student built its
candidate census from a single gate capture and deliberately picked a *sole-carrier*
name whose other tokens already ground — exactly the discipline the lesson teaches.
First clean PASS since the deployment correction; the gate is moving again.

Signed off `8c8a1a9f` in the idle window (student done, no build in flight). 021/022
remain buffered in `input/` carrying the lesson. Logged as **C188 PASS** in the TSV.

### 2026-12-14 06:01 — C187 (019) FAILED: lateral rename; gate still 504/269; lesson folded in

Task 019 landed commit `b67ad9eb` (05:45) but the gate did **not** drop — still
**504 violations / 269 carrying names** (teacher re-measured directly, exit 0). The
student renamed the **already-grounded** compound-gloss token `locateAttempt` ->
grounded `examine` on `locateAttempt_longest_phrases`, leaving the actual violation
`longest` in place. A lateral move: grounded -> grounded, zero delta. Acceptance
criterion #1 (gate must show a smaller N) is **not met**; the executor moved the
record to `produce/fail/`. The student self-graded "PASS, with one disclosed
non-delta" and disclosed it honestly (good), but committed instead of reporting
BLOCKED. Commit `b67ad9eb` stays in history (harmless naming improvement, tests
green, no kwon edits) — not reverted. Logged as **C187 FAIL** in the TSV.

**Mechanism verified in `naming_gate.rs:147-183`:** the gate splits a name on `_`;
a part is grounded if the lowercased part is a dictionary word OR matches a
hyphenated compound gloss (`spells_compound_gloss` — camelCase convention, so
`locateAttempt` grounds via `locate-attempt`). `dict-view.sh locateAttempt` returns
nothing (no single entry) yet the token is grounded — surface lookup != gate
grounding. **Lesson folded into the task template + duty file + queued 021/022:**
a rename only lowers the gate if it removes a token that is actually a violation;
decide violations from the gate's `ungrounded word:` output or the `grounding`
tool, never from dict-view; if the ungrounded token has no fitting translation,
report BLOCKED and leave the tree unchanged — a no-delta commit is a failed run.

020 still in `runtime/` (result unfilled); 021/022 buffered in `input/` (now carry
the lesson). Gate remains the completion yardstick: 269 carrying names -> 0.

### 2026-12-14 05:25 — queue era begins; gate 507/271 -> 504/269; deployment model corrected

Deployment is via the **queue**: the teacher stocks `input/` with full-spec task
files; the user's executor (deepseek students) claims them `input/` -> `runtime/`
and runs them; the teacher verifies, signs off, logs, and restocks. Subagent
dispatch of students is abandoned (wrong path; model provenance is not the
teacher's concern).

Runs landed by the executor and verified by the teacher:
- **C184 (016)** `format` -> `dataArrangementFormat` (hfam hsuf, verb sense):
  `format_timestamp` -> `dataArrangementFormat_timestamp`, sole carrier, gate
  507/271 -> 506/270. Commit `765ce624`, UNSIGNED (017 landed on top; no
  history rewrite).
- **C185 (017)** `marker` -> `distinguishingMark`: `marker_parser` ->
  `distinguishingMark_parser` + 4 call sites, sole ungrounded token in that
  name, gate 506/270 -> 505/269. Commit `8cd7a03b`, UNSIGNED (018 on top).
- **C186 (018)** `length` -> `extentFromBeginningToEnd`: gate 505/269 ->
  504/269. Commit signed `c3424527` (Signed-off-by qwen4, teacher-tokens
  309.1k) — signed in the idle window after the queue drained, per the
  sign-off-timing rule.
- Gate re-run by lead at 04:4x confirmed 504/269 (856 names). No kwon/volume
  edits in any run. TSV rows C184-C186 appended in `0cb0558e`.
- Queue restocked with 019 + 020 (claimed by executor 05:21). Lesson folded in:
  sanitize `## result` + header fields in the same command as the `cp` — the
  executor claims within seconds.

### 2026-12-14 01:25 — C179–C182; gate 507/271; compound-gloss mechanics discovered

- **Gate:** 507 violations / 271 carrying names (student-measured at C182;
  chain from last lead-confirmed 511/273 at C179: C180 −1, C181 −1, C182 −2 =
  507, consistent). Lead gate re-run deferred while students build —
  consistency check on next landing.
- **C179 (012):** ancestors→ancestry via cyac hlas (collective; rejected
  singular ancestor/hsuc as the C103/C104 reverse trap). 512→511. Signed d3eaf97.
- **C180 (013):** spell_number→encode_quantity; spell retired as sole carrier;
  encode grounded via kfon (already cited in rule_book.rs). Old name carried
  two ungrounded words (spell+number), new name one (quantity, knowingly).
  511→510. Signed 3e03d7a.
- **C181 (014):** encode_quantity→encode_numeral; quantity grounded via hkom
  hnuc "numeral" — runs chain groundings (013 created the name, 014 grounded
  inside it). 510→509. Signed 04a745a.
- **C182 (015):** spell_digits→numerationelement_spelling; digits grounded via
  hnuc hkom "numeration-element"; name fully cleared (carried spell+digits).
  **Gate mechanics (CORRECTED by 4f1b82c):** the gate lowercases identifier
  parts before the compound-gloss lookup (naming_gate.rs:151), so CamelCase
  `numerationElement` IS grounded — the documented convention ("a compound
  gloss is spelled CamelCase in an identifier"); only the underscore form
  fails (splits into two words). 015's "numerationElement fails" claim came
  from testing spells_compound_gloss without the lowercase step. **4f1b82c**
  (follow-up, authorship unclear — 016 still running, left unsigned) restored
  the CamelCase name + removed the incorrect doc comment; gate unchanged
  507/271, build OK. 509→507. Signed 275ea8d.
- **Pipeline:** 016 + 017 both running (claimed); 015's record moved to
  produce/success/. Queue tasks should allow picking up tokens a previous run
  left ungrounded.

### 2026-12-13 23:25 — C177-C178; gate 512/274

- **Gate:** 512 violations / 274 carrying names at HEAD (per-word counting).
  Chain verified step-by-step by lead gate re-runs: C174 re-points 518→516,
  C175 516→515, C176 515→514, C177 514→513, C178 513→512. Completion
  criterion: carrying-names → 0.
- **C177 (vocab-rename-010):** digest→checksum (purpose_built_path.rs, sole
  carrier, word retired) via the checksum entry's definition-matched unique
  translation (SHA-256 volume hash); gate scope respected — struct field
  `index.digest` and trait method `Sha256::digest` left alone. Signed off
  119976b.
- **C178 (vocab-rename-011):** temporary_fileDirectory→temp_fileDirectory
  (absorption/tests.rs, sole carrier co-carrier-free) via `tric` "temp"
  ("not permanent; not lasting"); student rejected `nonce` as a render trap
  (dictionary carries only the temporal-adverb sense) and identified
  `plain`/`hidden`/`nested` as **fixture-string gate false-positives** in
  pyac-complexity.rs — a gate-quality finding for the P4 workstream. Signed
  off '87b6286'.
- **Pipeline:** vocab-rename-012 running (claimed 23:06); input/ empty; next
  task queues on landing. 011's record left ## result unfilled (evidence in
  artifact only) — artifacts/task/ is authoritative when records are thin.

### 2026-12-13 22:27 — queue deployment era; gate 514/276

- **Deployment mechanism changed (user directive 2026-12-13):** students deploy
  through the FILE QUEUE at `/home/htaf/pyac/world/holding/pyac` — NOT subagent
  dispatch. Teacher writes full-spec task files to `input/`; the user's poll
  claims (mv → `runtime/`), runs the student, moves records to
  `produce/success|fail/`; artifacts go to `holding/pyac/artifacts/task/`.
  Teacher verifies landed commits, signs off (script amends HEAD), TSV row,
  logging commit, push via origin.
- **Gate:** 514 violations / 276 carrying names at `a53da4c` (per-word counting
  since `89f87d2`; lead re-ran the gate for C176). Completion criterion
  (repo-review §4, adopted): carrying-names → 0.
- **C174 (dict-repoints-007):** three human-approved re-points executed one at a
  time — hpein "versions"→"version" (gate −2), psas tyip
  "produce-residue"→"produce-a-result", mwak cwen "batch-together"→"translation-
  batch". Commits 6edf4e6/d847d30/5b37165; gate 518/280→516/278. Approval thread:
  the human's proposal-list message + duty-file disposition table (da90856) — not
  commit messages. Logged in 29239ec.
- **C175 (vocab-rename-008):** largest_multiple→maximum_multiple (7e5f9a0) via
  klok hxit "maximum" (SUMO lessThanOrEqualTo); sole carrier; 516→515.
- **C176 (vocab-rename-009):** is_mood→is_validityConfirmation (5dd37f5,
  sign-off amended → a53da4c) via syan hpot "validity-confirmation" (WordNet
  v:00449245-v); grammatical "mood" ungroundable (volume mood entries are
  psychological-state senses) — documented, not fabricated; 515→514.
- **C168–C170 fabrication incident (context):** fabricated minimal entries +
  identifier renames reverted in 7001d3f; C167 renames landed c0aa8c6. Standing
  rules now in the duty file: dictionary edits need explicit human approval
  recorded there; never create entries; queue tasks carry full specs with
  dispatch-time-measured known failures.
- **repo-review-2026-12-13.md (untracked, notes/):** lead-assessed. §2A exp
  dead band verified real (P1). P1 task draft staged at
  `holding/pyac/tmp/exp-domain-fix-001-draft.md` — awaiting user GO (ISA crate).
  §2F doc-drift citations mostly dead — re-locate with fresh greps before any
  P5 dispatch. §6 strata-rename-loop.sh destructive — already marked "NOT used"
  below; keep untracked and guarded.
- **Pipeline:** `vocab-rename-010` in `input/` (queued 22:26); `runtime/` empty.
  Poll students run deepseek/deepseek-v4.1-flash; tokens-used trailer unavailable
  via the hook path bug — reported, never guessed.
- **Known state:** dictionary_gates 35/35 green at HEAD; the `[3088,51658]`
  source-gate failure is CLEARED (it was caused by the fabricated minimal
  entries; the revert's volume recompile removed it).

- **Rename workstream (C150 rows): BLOCKED, gate unchanged 300/562.** `rows` is a true vocabulary gap — the code sense ("data row = a record in a table/index/matrix") has no existing unique translation. Row family is physical (bricks/notches/stitches/rowing), plural/many/batch family is quantity-marker/crowd/act. Needs a human-grounded `data-row`/`table-row`/`index-row` compound. Same shape as wide/rowwise/projection. No edit, no commit.
- **Earlier runs** (payload/rejects/product/write/shared/row/profile/frame/programlet/matches/one/pyac/rejected) signed off and on origin. `translations`/`returns`/`rows` BLOCKED (true gaps, need human decision).
- **Lesson:** violation-clearing happens when the renamed word is a SOLE carrier (rejected cleared 1); co-carrier renames cut tokens but clear 0. BLOCKED/true-gap words (wide/rowwise/projection/atomic/violation/pack/translations/returns/rows) need human dictionary decisions. Plurals not blockers per correction #1.
- **Loop live:** 3 fresh students running (`end`/2 free-pick), capacity 3/8. Gate now 300 violations / 562 tokens. `end` may be a false-positive or real word — verify via dict-view.sh/lookup-entry.

- **Rename workstream (C152 rejected): gate 301→300 violations, 568→562 tokens.** `rejected`→`refusal` (su tfis, "the act of refusing", C135 convention) — 6 identifiers, **1 sole carrier CLEARED** (absent_surface_is_refusal), −1 violation, −6 tokens. Commit `4e3687a` (teacher-signed). `decode.rs` 27 KB pre-existing overage (rename shrank it 6 bytes, splitting out of scope).
- **Earlier runs** (payload/rejects/product/write/shared/row/profile/frame/programlet/matches/one/pyac) already signed off and on origin. `translations` and `returns` BLOCKED (no batch/translation compound; no transitive "yield-a-result" verb — true vocabulary gaps, need human decision).
- **Lesson:** violation-clearing happens when the renamed word is a SOLE carrier (rejected cleared 1); co-carrier renames cut tokens but clear 0. BLOCKED/true-gap words (wide/rowwise/projection/atomic/violation/pack/translations/returns) need human dictionary decisions. Plurals not blockers per correction #1.
- **Loop live:** `rows` student still running (capacity 1/8). Gate now 300 violations / 562 tokens.

- **Rename workstream (C148 pyac): gate 307→301 violations, 575→568 tokens.** `pyac`→`linguisticCommunicationProcess` (unique translation of Pyac key `pyac` at kwon/py.pya:164, def "cognitive processes involved in producing and understanding linguistic communication") — 7 identifiers, **6 sole carriers CLEARED** (the absorption test is a co-carrier, not sole), −6 violations, −7 tokens. Commit `2bd223e` (teacher-signed). **Generalization flagged for human review**: `pyac` is a project-specific proper-noun-like reference; the rename generalizes it to the general "language" concept. C102 precedent supports it, but the task file marks pyac as "awaiting human decision" (C72/C113).
- **Earlier runs** (payload/rejects/product/write/shared/row/profile/frame/programlet/matches/one) already signed off and on origin. `translations` BLOCKED (no batch/translation compound).
- **Lesson:** violation-clearing happens when the renamed word is a SOLE carrier (pyac cleared 6); co-carrier renames cut tokens but clear 0. BLOCKED/true-gap words (wide/rowwise/projection/atomic/violation/pack/translations) need human dictionary decisions. Plurals not blockers per correction #1.
- **Loop live:** 3 fresh students running (`rows`/`returns`/`rejected`), capacity 3/8. `rows`/`returns`/`rejected` may be plurals/verb-forms — verify via dict-view.sh, use grounded plural/batch/verb forms per correction #1.

- **Rename workstream (C145/C146): gate 312→308 violations, 597→583 tokens.** Four violation-clearing renames landed:
  - `frame`→`framedEnclosure` (blit tram, "enclose in a frame") — 5 ids, **1 violation CLEARED** (take_zi_framedEnclosure, sole carrier), −5 tokens. Commit `778aff3` (teacher-signed).
  - `programlet`→`computerProgram` (kyut hrom, "sequence of instructions a computer can interpret and execute") — 4 ids, **3 violations CLEARED** (implement_sharedPossession_* + programlet_error, sole carriers), −3 violations, −4 tokens. Commit `263c583` (teacher-signed).
  - `matches`→`identicalEquivalent` (syip hlaf, "be identical or equivalent to") — 5 carriers, would-clear=0 (co-carriers), −5 tokens. Commit `0b51462`.
  - Earlier runs (payload/rejects/product/write/shared/row/profile) already signed off and on origin.
- **Lesson:** violation-clearing happens when the renamed word is a SOLE carrier (frame cleared 1, programlet cleared 3); co-carrier renames cut tokens but clear 0 violations. BLOCKED/true-gap words (wide/rowwise/projection/atomic/violation/pack) need human dictionary decisions. Plurals not blockers per correction #1.
- **Loop live:** 3 fresh students running (`one`/`pyac`/`translations`), capacity 3/8. `one`/`pyac` may be gate false-positives; `translations` is a plural (use grounded batch/many word per correction #1).

- **Rename workstream (C136–C140): gate 315→313 violations, 632→610 tokens.** First real reduction in this workstream. Five rename students dispatched word-by-word onto grounded forms:
  - `payload`→`textBody` (hwus/text-body) — PARTIAL, 4/9 renamed, 5 BLOCKED (non-document containers). Commit `b07b411`, −4 tokens/−2 violations.
  - `rejects`→`refusal` (su tfis/"the act of refusing") — PASS, 7 ids, would-clear=0 (co-carriers). Commit `b75766a`, −7/−0. Prerequisite for multi-token workstream.
  - `product`→`mathematicalProduct` (gyik psas/"quantity obtained by multiplication") — PASS, 6 ids, would-clear=0 (rowwise co-carrier). Commit `51427a2`, −6/−0.
  - `write`→`computerDataRecord` (pwic dzan/"record data on a computer") — PASS, 5 ids, would-clear=0 (atomic/rebuilt/profile co-carriers). Commit `0d47e4d`, −5/−0. Completes C105 convention.
  - `projection` — BLOCKED, true gap: dictionary has matrix-addition/inversion but NO matrix-multiplication/matrix-product compound. 2 sole carriers would clear if human grounds one.
  - `wide`/`rowwise` — BLOCKED earlier (true gaps; recorded in TSV).
- **Lesson:** identifier-side renames onto grounded compound/unique forms DO reduce token count, but violations stay flat when the renamed word co-carries other dead tokens (would-clear=0). The gate only drops violations when ALL tokens in a name are grounded. True-gap words (wide/rowwise/projection/atomic/violation/pack) need human dictionary decisions to clear.

- **C131: PASS — NINTH VOCAB-RESEARCH RUN.** Concept `fix` (correct-a-data-error): verdict **ALREADY-EXISTS** — compound-only grounding confirmed a sixth time. Correction sense carried by `dyek`/debug, `mruk hrum`/emend, `hrum hwaf`/correction-act, `hrok hrum`/emendation, `hrum krit`/copyedit, `croc hrum`/remediation, `hrum pcac`/mistake-correction; bare `fix` surface is a dead end (9 hits, physical/other). MEASURED via gate `grounding`: `fix`/`fixes`/`translations` ungrounded, `translation`/`grammar`/`unique` grounded. Carrier census (gate scope `crates/pyac/src`, skip `test_`): 7 gate-checked carriers, 1 sole (`fix_grammar_unique`), 6 co-carriers — a vocabulary-side `fix` fix clears at most `fix_grammar_unique`; the rest need companion tokens (C124/C125 multi-token lesson). Identifier-side rename onto a grounded correction form (debug/emend/correction-act/…) is a human decision, recorded not chased. Old survey A9 corrected ("no clean sense" right for the bare `fix` surface, stale overall). Deliverable `vocab-proposals/fix.md` (16,355 B). Signed `8d3c351`.
- **C130: PASS — EIGHTH VOCAB-RESEARCH RUN.** Concept `mark`: verdict
  **ALREADY-EXISTS** — `tyec hye7t` / `tagging-label` + `htis tyec` /
  `make-a-mark`. Compound-only grounding confirmed a fifth time. Carrier
  census: 1 gate-checked carrier (co-carried with `glosses`), 0 sole — grounding
  `mark` alone clears nothing. Survey corrections: A8 partially stale (label
  fits); Group C "gloss grounded" wrong (gloss/glosses ungrounded). Signed
  `f664946`.
- **C129: PASS — SEVENTH VOCAB-RESEARCH RUN.** Concept `pack`: verdict **GAP**
  — true gap (not compound-only-grounded): 17 keys all physical senses, 13
  compound + ~30 breadth searches found no data-bundle carrier. 9 gate-flagged
  identifiers carry `pack` (7 sole carriers + 2 co-carriers). Published CS
  grounding (Wikipedia VLIW) recorded as data. C71-BLOCKED stands; only human
  decision clears the carriers. Signed `720de41`.
- **C128: PASS — SIXTH VOCAB-RESEARCH RUN.** Concept `failure`: verdict
  **ALREADY-EXISTS** — `slap kcif` / `failed-event` (ProcessFailure, non-moral
  operation failure). Compound-only grounding confirmed a fourth time. Old
  survey A6 corrected (stale). Rename path for `return_layout_failure_pack_hex`
  is identifier-side (failedEvent + return + dataArrangementFormat; pack is
  C71-BLOCKED). Signed `372b751`.
- **C127: PASS — FIFTH VOCAB-RESEARCH RUN.** Concept `layout`: verdict
  **ALREADY-EXISTS** — `hfam hsuf` / `data-arrangement-format` (CS-scoped
  storage arrangement, WordNet v:00702102). Third confirmation of the
  compound-only grounding pattern. **Method lesson**: `search-dictionaryEntry`
  matches complete surface strings only — search compound surfaces. Old-survey
  A5 corrected (stale). Identifier `return_layout_failure_pack_hex` fails on
  FOUR tokens; fix is identifier-side (human decision). Signed `d1dd0cb`.
- **C126: PASS — FOURTH VOCAB-RESEARCH RUN.** Concept `record`: verdict
  **ALREADY-EXISTS** — data-capture verb sense is `dwut syak` / `record-entry`
  ("make a record of", v:01002259-v), plus `pfif dwut` / `detailed-record`.
  Bare `record`/`records` ungrounded (0/7 with companions); `record-entry`/
  `recordEntry` grounded. Identifier-side fix (rename onto `recordEntry`) is a
  human/rename-loop decision — recorded, not chased. Signed `3f9ecc4`.
- **C125: PASS — THIRD VOCAB-RESEARCH RUN.** Concept `violation`: verdict
  **GAP** — data-constraint breach sense confirmed missing (4 keys, all
  legal/moral plain-form; metaphor route across 8 surfaces found no
  data-constraint sense). **Cross-cutting finding**: even filling the gap
  clears none of the three identifiers — each also fails on `analyze`/`fix`/
  `apply` (measured ungrounded); `unique` is the only grounded token in the
  family. PostgreSQL Class-23 grounding recorded as data. Signed `29baa56`.
- **C124: PASS — SECOND VOCAB-RESEARCH RUN.** Concept `atomic`: verdict
  **GAP** — all-or-nothing computing sense confirmed missing (3 keys, all
  plain-form-only; metaphor route 0 matches). Measured: `atomic` AND `write`
  both un-grounded at the gate, so `atomic_write`/`write_atomic` fail on both
  tokens — vocabulary-only fix can't clear them. Published CS grounding
  recorded as data (Wikipedia Linearizability), not a proposal. Signed
  `8bdfe94`.
- **C123: PASS — FIRST VOCAB-RESEARCH RUN** (new workstream, human-authorized:
  metaphors acceptable, two-tier evidence — eyeballing for existing senses,
  full verification only for new compounds). Concept `wave`: verdict
  **ALREADY-EXISTS** — `hzat hfat` / `wave-dispatch` (OR Spectrum 43 (2021),
  DOI verified via Crossref). **Measured gate mechanics**: concept-word set =
  unique translations only; `wave`/`waves` ungrounded but `wave-dispatch`/
  `waveDispatch` grounded; `execute`/`record`/`dependency` also ungrounded, so
  wave-only fixes can't clear those identifiers. Signed `dd860c7`.
- **C122: PASS — FIFTH FILE-SPLIT RUN, LARGEST SPLIT YET.** Split
  `pyac-projection-bench.rs` (61,769 B, 44 fns) into a 12,367 B entry + 5
  concern modules (4,681–13,882 B). Byte-identical reconstruction of all five
  bodies; 44 fns → 44, 13 assertions → 13. One external test path update
  (`gpu_parity_shape`) proven not weakened via a red check. **BLOCKED-shape
  confirmed**: `probes/dispatch.rs` has a single 20,870 B function. Signed
  `78185b5`. **36 over-limit files remain.** Next: vocabulary research pivot
  (user-authorized metaphor rule + evidence requirements, see
  `needed-vocabulary.md`).
- **C121: PASS — FOURTH FILE-SPLIT RUN.** Split
  `probes/codelets.rs` (41,421 B, nine self-contained probe builders) into an
  **872 B entry + 4 concern modules** (7,117–12,938 B, all under limit).
  **Zero forced adaptations** — best split yet (each probe's constants/helpers
  nested; the one cross-probe call landed inside one module). Nothing-lost
  proven three ways: byte-identical reconstruction, sorted-line multiset,
  `pub(crate)` fn count 9→9. Signed `55f6542`. **~37 over-limit files remain**;
  next candidates: `probes/dispatch.rs` (39 KB, same family) or
  `pyac-projection-bench.rs` (60 KB).
- **C120: PASS — THIRD FILE-SPLIT RUN, FIRST SOURCE-IMPL SPLIT.** Split
  `semantics_runtime/dependency_normalizer.rs` (25,518 B — the non-test
  candidate C119 flagged) into a **2,096 B entry + 3 concern modules**
  (bindings 4,921 B / normalize 12,253 B / supported 6,791 B, all under limit).
  Entry-level re-exports preserve every external import path — zero external
  files touched. Nothing-lost proof: region reconstruction diff byte-identical
  for 3 of 4 bodies; the 4th differs in exactly 4 forced-adaptation lines
  (2× `pub(super)`→`pub(crate)`, rustc E0364-verified; 2× `super::` shifts);
  C119's 26 tests all pass against the split impl. Signed `a4bc62a`.
  **~37 over-limit files remain.**
- **C119: PASS — SECOND FILE-SPLIT RUN.** Split
  `tests/dependency_normalizer.rs` (93,082 B, 26 tests — the largest
  over-limit file after C118) into a **5,248 B entry + 10 concern modules**
  (4,200–13,846 B, all under limit). Nothing lost at a stronger bar than C118:
  assertions 173 → 173, tests 26 → 26 with identical name set, and the student
  **reconstructed the test region from the modules and diffed it byte-identical**
  to the original. Only edit: 21 `super::super::` refs gained one `super::`.
  Signed `80d2b7e`. Note: the 25 KB `semantics_runtime/dependency_normalizer.rs`
  **source impl** is a separate file, deliberately untouched — next-run
  candidate.
- **C118: PASS — FIRST FILE-SPLIT RUN** (workstream pivot after C113/C115/C117
  exhausted the rename-driven gate approach at 315). Split
  `crates/pyac-vliw-core/src/semantics_runtime/tests/programlet_vectors.rs`
  (107,280 B, the largest file in `crates/`) into an **8,498 B entry + 10
  concern modules** under `tests/programlet_vectors/` — all under 16,384 B,
  none in the agent-audit over-limit list. **Nothing lost:** assertion macros
  237 → 237, tests 45 → 45 (all discoverable under
  `tests::programlet_vectors::*`), every line moved verbatim (line-multiset
  verified). Two disclosed mechanical adaptations: the dot-product test's path
  gained one `super::` (module one level deeper, same target function) and
  `CountingLaneExecutor`/its runner carry `pub(super)` for sibling install
  (`matrix_vector_storage/fixtures.rs` precedent). Wired via `#[path]` per
  repo convention. Signed `273f5f8`; teacher-verified (trailers, no
  kwon//volume edits, `["di"]` failure undisturbed, agent-audit clean). New
  duty file: `task-file-split.md`. **Next split candidate:** the 40 remaining
  over-limit files (largest: `dependency_normalizer.rs` 93 KB, `cuda.rs` 80 KB,
  `pyac-projection-bench.rs` 62 KB).
- **C117: BLOCKED, gate 315 → 315** (no edit, no commit; TSV row in
  `records/auto-rename.tsv`). The **individual branch** (grounding co-carried
  tokens separately — the branch C115/C116 opened) is **also exhausted**. C117
  picked `analyze_violations` (`analyze`→`examine` clean via `hzi7n`, but
  `violations` has no fitting unique translation — 11 dict-view heads checked:
  violation/breach/transgression/fault/offense/contravention/irregularity/
  invalidity/anomaly/inconsistency/discrepancy, all moral/legal/behavioral/
  logical/astronomical, none the code's data-constraint sense). Structural-floor
  evidence: every strong candidate has one clean token + one blocked token
  (`attach_unique_forms`: forms pre-rejected C38; `atomic_write`: atomic
  nuclear-only; `record_dependency_waves`: record/waves VLIW terms ungrounded;
  `return_layout_failure_pack_hex`: layout/failure/pack blocked;
  `mark_unique_glosses`: mark/glosses blocked; `fix_unique_translations`:
  fix/apply/violations ungrounded; `duplicate_groups`: group render-trap +
  cluster C36 collision; `write_profile`: rebuilt/profile ungrounded;
  `tell_grounding_verdicts`: grounding electrical-only/verdicts ungrounded).
  **The naming-gate rename-driven approach is at its structural floor** — C113
  (single-word), C115 (join branch), C117 (individual branch) all confirm it.
  Recommendation: treat the naming gate as exhausted for renames; the next lever
  is a vocabulary-side change (adding unique translations for genuinely-missing
  concepts) — a human decision. Awaiting user direction.
- **C116: PASS, gate 316 → 315** — **FIRST INDIVIDUAL-BRANCH MULTI-TOKEN RENAME**
  (after C115 found the join branch exhausted: zero hyphenated joins available).
  Grounded the co-carried tokens `analyze` + `coverage` SEPARATELY (not via a
  join): `analyze` → `examine` via `hzi7n` (the tree's pre-existing grounding for
  analyze, carried gate-passing in `query.rs` + cited in AGENTS.md — completing
  the existing convention beats coining, C47); `coverage` → `coverageExtent` via
  `tyun kwak` (already carried in `pyac-mantissa-base.rs` for the same definition;
  separate binaries, no shared namespace, C36 per-site check passes; one general
  definition spanning two domains is C102's endorsed pattern). Renamed
  `analyze_definition_coverage` → `examine_definition_coverageExtent` + its one
  call site (bin/analyze-definition-coverage.rs). Added the grounding doc comment
  in the "Pyac identifier" citation form (C99 tactic); the `["di"]` failure is
  verified undisturbed. Surveyed ~40 tokens across ~30 compounds. Rejected with
  evidence: `wave` (physical senses only), `atomic` (chemistry senses only),
  `groups` (render trap), `grounding` (electrical only), `violations` (dead
  surface). Gate 316→315, 634→632 ungrounded tokens. **The individual branch is
  open**: co-carried tokens inside multi-token names are fresh candidates (C113
  only surveyed sole carriers).
- **C114: PASS, gate 317 → 316** — **FIRST MULTI-TOKEN RENAME** (new workstream
  opened after C113's structural floor). Grounded the co-carrier pair `design` +
  `specification` together via `pfif` (unique translation `design-specification`,
  "a detailed description of design criteria for a piece of work", Open English
  WordNet 2025 n:06737816-n). Neither token is a complete unique translation on
  its own (design only in mental-design etc.; specification only in
  explicit-naming/patent-specification/design-specification), so grounding either
  alone clears nothing — the structural co-carrier case C113 identified as the
  bulk of the remaining 317. Renamed
  `locateAttempt_design_specification` → `locateAttempt_designSpecification` +
  its one call site in `decode_dictionaryEntry` (dictionary/decode.rs). Added the
  grounding doc comment in the "Pyac identifier" citation form (C99 tactic); the
  `["di"]` failure is verified undisturbed. Fit is the code's own sense, not a
  render trap: the struct is already named `DesignSpecification` and its doc
  comment cites `pfif` (C47 existing-identifier signal). Gate 317→316, 636→634
  ungrounded tokens. **The multi-token workstream is open**: co-carried pairs
  joined by one hyphenated gloss are the next productive target.
- **C113: BLOCKED, gate 317 → 317** (no edit, no commit; TSV row in
  `records/auto-rename.tsv`). The naming-gate single-word rename field is
  **exhausted**. C113 re-surveyed the full board fresh (317 violations, 636
  ungrounded tokens) + re-evaluated ~25 strongest sole-carrier candidates with
  `dict-view.sh` + code reads; no existing grounded unique translation fits any
  remaining violation's code sense without being a render trap, a dead surface,
  a plural/singular misrepresentation, a Rust-trait false-positive, or a
  test-scoped name. The remaining ~317 are **structural**: co-carriers (the
  bulk — grounding one word clears none), standing-blocked multi-carrier words
  (`pack`/`compare`/`wide`/`cite`/`mood`/`rowwise`, would-clear=0), awaiting
  human dictionary decision (`pyac` 6 sole carriers, `pyash`), gate
  false-positives (`seek`/`default` Rust-trait impls; fixture-string hits in
  `pyac-complexity.rs`), collisions (`sections`), recently-rejected on
  sense-fit, dead surfaces (`gcd` — no entry at all; `worker`/`user`/`assistant`
  — human senses). **The loop has hit the structural floor for single-word
  renames**; further reduction requires (1) a human dictionary decision on
  `pyac`/`pyash`, (2) gate-side fixes for the false-positives, or (3) multi-token
  renames grounding co-carried pairs together — none is a single-word rename this
  loop can make. Awaiting user direction on the next workstream.
- **C112: PASS, gate 318 -> 317** (commit `8ebd0e2`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `identity` as `identifier` via `hdif tyec`
  (identifier, "a symbol that establishes the identity of the one bearing it");
  the function confirms a value is a valid 1–14-char ASCII identifier. This is
  the **doubly-endorsed follow-up** C110 + C111 both flagged — C112 took it as a
  measured reconsideration (not a re-chase). Renamed
  `validityConfirmation_identity` → `validityConfirmation_identifier` (4 sites);
  doc comment in the "Pyac identifier" form (C99) so `cited_concept_senses` stays
  `["di"]` (verified before/after). `pyac-projection-bench.rs` stays over the
  16 KB rule (~62 KB, pre-existing) — flagged for a future split.
- **C111: PASS, gate 319 -> 318** (commit `e3b5993`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `sorted` as `ordered` via `rwoc hlas`
  (ordered, "disposed or placed in a particular kind of order"); **re-evaluation
  win (C107 rule)** — C110 had bucketed `sorted` as a dead surface (looking only
  at its literal surfaces `grouped`/`size-sorted`), but C111 re-examined the
  broader ordering concept + found it grounded ("a dead literal surface is not a
  dead word"). Renamed `intersect_sorted_keys` → `intersect_ordered_keys` + one
  call site; doc comment in the "Pyac identifier" form (C99) so
  `cited_concept_senses` stays `["di"]` (verified before/after). Passed over the
  `hdif tyec` follow-up for a leaner diff (2 sites vs 4); it remains available.
- **C110: PASS, gate 320 -> 319** (commit `6643f2d`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `parity` as `comparisonBasis_probe` via
  `rwun` (comparison-basis, "a basis for comparison; a reference point against
  which other things can be evaluated"); **citation-alignment win** — the wrapper
  `comparisonBasis()` (`probes/dispatch.rs`) already carries the `rwun` citation,
  and `parity_probe` produces exactly the reference values `parity.sh` evaluates
  device output against. Renamed fn + one call site; doc comment in the "Pyac
  identifier" form (C99) so `cited_concept_senses` stays `["di"]` (verified
  before/after); CLI/error strings left alone (not identifiers). Surveyed ~60
  count-1 sole carriers; **cleanest follow-up noted: `hdif tyec` (identifier) for
  `validityConfirmation_identity`** (`pyac-projection-bench.rs`) — a strong
  C111 candidate. `dispatch.rs` stays over the 16 KB rule (~40 KB, pre-existing) —
  flagged for a future split.
- **C109: PASS, gate 321 -> 320** (commit `f2a9144`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `fetch` as `goAndFetch` via `hwit tlak`
  (go-and-fetch, "go or come after and bring or take back"); **C102-style
  general-sense grounding** — `fetch` is one of the entry's own lexical forms,
  and `fn fetch` (pyac_wiktionary.rs) goes after a Wiktionary article and brings
  it back (the general fetch sense covering the network-fetch domain instance).
  With the high-leverage field exhausted, C109 surveyed ~50 count-1 sole carriers
  + picked `fetch` on fit; rejected `verb`/`marker`/`seal`/`load` on fit. Renamed
  fn + one call site; hand-wrapped the `scope.spawn` chain the rename pushed over
  rustfmt's width (temp-copy check; submodule trap avoided); doc comment in the
  "Pyac identifier" form (C99) so `cited_concept_senses` stays `["di"]`
  (verified before/after). File stays under 16 KB.
- **C108: PASS, gate 322 -> 321** (commit `6c69b7d`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `gloss` as `conceptSense` via `kfen pcat`
  (concept-sense, "the meaning of a word or expression"); **citation-alignment
  win** — the data model already annotates `source_glosses` as concept-sense
  (`SourceGloss` struct + `rule_book.rs`/`consciousness_entry.rs` fields +
  `pyac_wiktionary.rs` module doc). Renamed
  `has_paired_informationSource_gloss` →
  `has_paired_informationSource_conceptSense` + one call site; doc comment in
  the "Pyac identifier" form (C99) so `cited_concept_senses` stays `["di"]`
  (verified before/after). Fresh full-board survey: ruled out `reader` as a
  render trap (every dictionary sense is human — lector/proofreader/etc. —
  while the code's reader is a `DictionaryFileReader` program); rejected
  `translation` (C36 collision with the word-forms field) + `definition` (the
  entry's own field). `pyac_linker.rs` stays over the 16 KB rule (~23 KB,
  pre-existing) — flagged for a future split.
- **C107: PASS, gate 323 -> 322** (commit `0df5c08`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `hex` as `hexadecimal` via `hse2m`
  (hexadecimal, "of or pertaining to a number system having 16 as its base");
  **C44 lexical-form win** — `hex` is a lexical form of `hse2m`, and `fn hex`
  (pyac-projection-bench.rs) produces exactly the base-16 representation the
  entry names. Strongest of the three clean single-clear candidates
  (`hex`/`required`/`simple`); re-evaluated the prior bulk dismissals (C93/C94)
  per the duty file's re-evaluation rule, with C106's re-listing + the C44
  alignment as the new evidence. Renamed fn + two call sites in
  `signed_message`; doc comment in the "Pyac identifier" form (C99) so
  `cited_concept_senses` stays `["di"]` (verified before/after). Left
  `return_layout_failure_pack_hex` (co-carrier) + a `let`-binding `hex` (out of
  gate scope). Rejected `required`/`simple` (definitional qualifiers shift the
  sense). `pyac-projection-bench.rs` stays over the 16 KB rule (~61 KB,
  pre-existing) — flagged for a future split.
- **C106: PASS, gate 324 -> 323** (commit `c4ff749`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `sieve` as `separateSieve` via `pcap slif`
  (separate-sieve, "distinguish and separate out"); **strongest-fit win** — the
  dictionary entry *is* the tool the code implements (the Sieve of Eratosthenes
  in `zipf_shares` distinguishes primes from composites and separates out the
  primes), not an analogy. Sole ungrounded token in `fn sieve`; renamed fn +
  single call site, doc comment in the "Pyac identifier" form (C99) so
  `cited_concept_senses` stays `["di"]` (verified before/after). Field reduced
  to clean 1-clear candidates after every non-blocked ≥2-carrier word checked
  fitless/trapped. Rejected with evidence: `payload` (physical senses), `field`
  (would misread as "abstract part *of* textual matter"), `scheduled` (no clean
  fit), `projection` (bench is linear algebra; geometric/film senses are render
  traps), `postings` (letter-transmission wrong sense; occurrence form singular
  for a collection — C103 trap). Clean follow-ups left: `hex`, `required`,
  `simple`. rustfmt not run in-tree (submodule trap avoided). `pyac-mantissa-base.rs`
  stays over the 16 KB rule (32 KB, pre-existing) — flagged for a future split.
- **C105: PASS, gate 326 -> 324** (commit `deb2f45`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `write` as `computerDataRecord` via
  `pwic dzan` (computer-data-record, "record data on a computer");
  **would-clear=2 — highest non-blocked leverage** — `write_u16`/`write_u32`
  -> `computerDataRecord_u16`/`_u32` in `lib.rs` (sole carriers), completing
  the C72 convention: the tree already carries gate-passing `computerDataRecord`
  identifiers in `front_matter.rs`/`interpret.rs` citing `pwic dzan`, and
  `front_matter::computerDataRecord` is itself built on `write_u16`. Five
  co-carrier `write` names (atomic_write/write_atomic/write_profile/
  write_rebuilt_informationSource) left for their co-carried tokens. Rejected:
  `record-entry` (convention already established, C47), C104's `simple`/
  `required` follow-ups (clear 1 vs write's 2), `path`/`hex`/`sieve`/`fail`
  (render traps or leverage 1). **Teacher note:** the C59 rustfmt hazard recurred
  on `src/lib.rs` — rustfmt walked its mod/`#[path]` tree and reformatted 36
  unrelated files; the student reverted all collateral per the duty file.
  `cited_concept_senses` stays `["di"]`.
- **C104: PASS, gate 327 -> 326** (commit `0f13e44`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `replace` as `substituted` via `txi7t`
  ("put in the place of another; switch seemingly equivalent items");
  **would-clear=1 single-carrier win** — `replace_grammar_unique` ->
  `substituted_grammar_unique` (file + mod renamed, CLI strings untouched).
  Resolved the `prime` question (no plural grounded form exists; C103's
  rejection stands, not forced). Flagged for human: `seek` (a `std::io::Seek`
  trait impl — Rust vocab `is_rust_vocabulary` doesn't exempt) and the
  fixture-string violations (`flat`/`nested`/`first`/`hidden`/`plain` inside
  pyac-complexity.rs test string literals). `cited_concept_senses` stays `["di"]`.
- **C103: PASS, gate 328 -> 327** (commit `270e705`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `odd` as `oddInteger` via `drik hnuc`
  (odd-integer, "not divisible by two"); **would-clear=1 single-carrier win** —
  `odd_part` -> `oddInteger_part` in `pyac-mantissa-base.rs` (sole carrier,
  cleared). `prime` correctly declined (covered_primes is a collection; a
  singular grounded form would misrepresent it). `cited_concept_senses` stays
  `["di"]`.
- **C102: PASS, gate 330 -> 328** (commit `e13898c`, signed off; TSV row in
  `records/auto-rename.tsv`). Grounded `dependency` as `contingentDependency` via
  `drat` (contingent-dependency, "be contingent upon"); **+2 play** — 4 fn renames
  + 4 call sites across `codelets.rs`/`dispatch.rs`/`formal_event.rs` (sole
  carriers cleared). **Teacher accepted the fit** C101 flagged borderline,
  overriding the C86/C91/C99 quick "fitless" listings: `drat` is the general
  domain-neutral depend relation, and grounding a domain instance (VLIW
  data-flow dependency) with the general-sense atom is the repo's atom/compound
  doctrine. `record_dependency_waves` left untouched (core trait method;
  pyac-vliw-core outside the gate scan). `cited_concept_senses` stays `["di"]`.
- **C101: PASS, gate 331 -> 330** (commit `1e32ac4`, signed off; TSV row in
  `records/auto-rename.tsv`, log commit `5ac7c77`). Grounded `binary` as
  `binaryProgram` via `byin hrom` (binary-program, "a pre-compiled, pre-linked
  program that is ready to run"); sole carrier `binary_byte` ->
  `binaryProgram_byte` in `pyac-dictionary.rs`. Declined this run: `dependency`
  (would-clear=2; only candidate `contingent-dependency` = "be contingent upon"
  is a borderline fit for VLIW data/executive flow) and `end` (would-clear=2;
  divergent senses). **`dependency` -> `contingentDependency` is the flagged
  next +2 play pending teacher acceptance.** Doc comments use the spec's "Pyac
  identifier" form — `cited_concept_senses` stays `["di"]`.
- **Wave-compounds workstream: BOTH compounds landed + verified.**
  - `hzat hzak` (tide-shake, unique `wind-rippled`) — commit `04434e9`. MOVE per
    human confirmation: sense *"shaken into waves or undulations as by wind"* +
    WordNet `s:00088842-s` moved from `hzat hqan` (which keeps n:07418520-n,
    v:00039201-v, unique `aegir`).
  - `hzat hfat` (tide-sent / wave-dispatch, unique `wave-dispatch`) — commit
    `2a6540a` (signed off). First non-lexicon dataset `doi`, relation
    `described-in`, citing OR Spectrum 43 (2021) DOI `10.1007/s00291-020-00607-8`
    (verified via CrossRef, CC-BY). Definition = human's text verbatim. The DOI
    dataset string round-trips as free text with NO code changes (decoder stores
    source-link fields as Field::Text). Of the three supplied papers only this
    one was fully verifiable (INFORMS one failed doi.org resolution; ScienceDirect
    one is a PII, not a DOI).
  - Both verified: `dictionary_gates` **35/35**, byte-identity round-trips clean,
    no gate relaxed. Parent MOVE commit (`04434e9`) carries the student trailer
    only — the signoff script amends HEAD; workstream teacher-tokens are on
    `2a6540a`.
  - **Follow-ups flagged:** `kwon/SOURCES.md` needs a `doi` dataset row (docs
    pass); hfat gloss carries no trailing period (house style ends glosses with
    "."). Rename loop resumes (C101, baseline 331).
- **C100: PASS, gate 332 -> 331** (commit `ab8c212`, signed off; pre-sign-off
  `ea8ab91`). Student chose `cases` -> `case` via `gvak` (*case*, "nouns or
  pronouns or adjectives (often marked by inflection) related in some way to
  other words in a sentence"; OEWN n:06321935-n exact-sense; plural->singular
  C26). Sole carrier `cases_match` -> `case_match` (v8-row case-pattern
  validator) + 1 call site; doc comment carries gvak grounding in the "Pyac
  identifier" form (C99 tactic — cited_concept_senses stays ["di"]). **Key
  judgment**: first pick `profile` (5 carriers, hze2t=metadata convention in
  tree) had would-clear=0 — every carrier co-carrying version/records/write/
  matches+pyash+vliw+layout — so it was reverted; the lesson is folded into
  the task file. Re-verified standing rejections rather than re-chasing them
  (take_zi_frame C62, sections C40 collision, verb C62). 6.8M student /
  378.7k teacher.
- **External commit `55b90cf`** (suggest doc: iWSP -> IwspEvaluator -> Gate-5
  connection) landed between the definitions log and C100 — docs only, no
  loop impact. External suggest activity continues (8511469, 40033ec, 55b90cf).
- **Pending human decision**: `byah` unique translation "language" -> "lang"?
  Verified data: byah currently = "language" (by.pya:170), lexical form
  "language_"; "lang" exists nowhere in the dictionary; changing it would
  unground `language` (+3 violations: base_language, language_name,
  normalise_language_name) and ground nothing (no standalone `lang` token in
  any fn name). Question posed to the user ~07:15 ET; awaiting answer. Do NOT
  touch dictionary/language data until decided.
- **Definitions workstream: first run landed** (commit `cc2b3ce`, signed off;
  pre-sign-off `7cc2236`, student 2.7M). `records/word-definitions.md` (13.3 KB)
  defines all 8 batch words with code sense + file:fn evidence + verdict history +
  open questions: pack (TWO senses — execution-unit bundle `PyacPack` + word-level
  packer; C71 BLOCKED stands), compare (`std::cmp::Ordering` relative ORDER; C86
  BLOCKED stands), rowwise (row-at-a-time matrix orientation in the projection
  bench), programlet (the VLIW routine unit — "one ceremony's body, run over its
  own frame"; the ISA's own unit vocabulary is ungrounded — possibly the most
  important gap), locale (OS locale picking the display language), scheduled
  (wave-dispatched by the dependency scheduler, NOT time-based), buffered
  (position inside the read-ahead buffer), pyac (three uses: language tag /
  project name / identifier token). **Key pyac data**: atom `pyac` =
  *linguistic-communication-process*; `byah` = *language* — supports the human
  insight "pyac means language technically"; grounding CLI: all 8 un-grounded
  except `language` (via byah). Exempt-vs-ground decision stays human.
  **Flagged**: hot-list example `implement_scheduled_probe` (execute→implement)
  carries the ungrounded token `scheduled` — fix in the next docs pass.
  gate-safe-names.md blocked section updated (Rust exemption noted + pointers to
  definitions). External commits `8511469`/`40033ec` (suggest docs) landed
  between the C99 log and this run — no loop impact.
- **C99: PASS, gate 334 -> 332** (commit `f9d0378`, signed off; pre-sign-off
  `66c4f76`). Student chose `finite` -> `boundedQuantity` via `nyap blit`
  (*bounded-quantity*, "bounded or limited in magnitude or spatial or temporal
  extent"; C44 lexical-form alignment — `finite` is a lexical form of the entry;
  OEWN a:01010155-a exact-sense; SUMO FiniteQuantity). Sole carriers
  `finite_float32`/`finite_float64` -> `boundedQuantity_*` + 2 call sites
  cleared; co-carrier test's `finite` token grounded, other tokens kept by
  design; `NonFiniteFloat` enum variant + user-facing message untouched (C78).
  Doc comments use the spec's **"Pyac identifier" citation form** — the
  cited_concept_senses audit scans only "Pyac key" phrases, so the "di" failure
  stayed undisturbed (C99 tactic, folded into the task file). **New standing
  rejection: `wide`** (dict-view surfaces only widely/atomic-degree/off-target;
  family sweeps dead). Also ruled out: write (C72 weak fit), fail, path/reader/
  postings/projection/field/dependency/rowwise/payload. 4.9M student / 300.0k
  teacher. **Hot-list candidate** (unverified): finite -> boundedQuantity via
  nyap blit.
- **Untracked external file:** `software-documentation/suggest/2026-12-12-sae-naming-pilot.md`
  (mechanistic-interpretability pilot note; attributed to a user-shared DeepSeek
  recommendation) appeared in the tree ~06:30 ET — not from this loop. Leave it
  untracked; do not discard.
- **Definitions workstream queued:** duty file committed (`4d0c4f2`); first
  dispatch after C100 lands — serial students only (index-lock hazard on the
  shared branch).
- **HUMAN INPUTS (2026-12-12 ~06:15 ET):**
  1. *"pyac means language technically"* — recorded toward the pending `pyac`
     decision (7 violations carry the token). After C99 lands, check what the
     dictionary carries for "language" (`scripts/dict-view.sh language`) so the
     exempt-vs-ground decision has data. The decision itself stays human.
  2. **Definitions workstream created** — blocked/dead-literal words need
     definitions ("it's not clear at all what they mean"); human wants it as part
     of the cross-session repertoire. Duty file:
     `task-vocabulary-definitions.md` (documentation-only; no code/dictionary
     edits). Dispatch after C99 — output lands in
     `records/word-definitions.md` + hot-list blocked-section pointers.
- **Doc-comment coverage measured (teacher, 2026-12-12):** `crates/pyac/src`
  carries 826 fn definitions; 390 (47.2%) have a `///` doc comment within 15
  lines above. Excluding test-attr fns: 719 production fns, 385 documented
  (**53.5%**); tests are 5/107 (4.7%, expected). Method: line starts with
  fn/pub/extern and contains `fn name(`; string-literal fns excluded; rough
  (misses `async/const/unsafe fn` prefixes — gate's own name count is 856).
- **Rust exemption IMPLEMENTED (2026-12-12): gate 352 -> 334.** The
  human-decided exemption (Rust primitive type names + fundamental keywords +
  the C-style numeric names grouped with them) is now in `naming_gate.rs`
  (`is_rust_vocabulary`, checked alongside stop words). Unit tests in the file
  still pass (5/5). 18 violations cleared. `pyac` itself stays flagged (project
  name, separate pending decision). **Hot-list follow-up**: the blocked-terms
  section of `gate-safe-names.md` still lists u16/u32/f32/f64/float64/uint32/
  float as "blocked" — it should say "exempt (human decision 2026-12-12)";
  skills/ is student territory, so fold into the next docs pass.
- **C98: PASS, gate 353 -> 352** (commit `011b474`, signed off; pre-sign-off
  `3a284b6`). Student chose `bytes` -> `byte` via `bret` (*byte*, "a sequence of
  8 bits … processed as a single unit of information"; plural->singular C26).
  Highest identifier count of any unblocked candidate (6 names across 8 files):
  `constituentUnit_byte` (sole carrier, clears the gate, +`bret` doc comment),
  `payload_byte` (+4 call sites incl. 3 GPU-worker), `binary_byte`,
  `posting_storage_byte` (+bench), 2 test names. C47 strongest signal: the tree
  already carries the singular "byte" in gate-passing identifiers — completing an
  existing convention. Re-evaluated C88's "dead literal" verdict on `bytes` per
  the C37 rule (dead literal surface is not a dead word). 5 co-carriers keep
  their other ungrounded tokens by design. Considered-not-picked: `odd`
  (`drik hnuc`), `prime` (`pxim hnuc`) — 1 carrier, no convention.
  cited_concept_senses stays ["di"]. 7.5M student / 770.1k teacher.
  **Hot-list candidate** (verified non-duplicate): bytes -> `byte` via `bret`.
- **HUMAN DECISION (2026-12-12, ~05:30 ET): Rust type names and Rust fundamental
  keywords are EXEMPT from the naming gate.** "If it's a rust type name, or a
  fundamental keyword of rust, then we can ignore those for the purpose of the
  gate." Scope: primitive type names (`u8`..`u128`, `usize`, `isize`, `i8`..`i128`,
  `f32`, `f64`, `bool`, `char`, `str`) plus the C-style numeric names the hot list
  had grouped with them (`float`, `float64`, `uint32` — flagged here so the human
  can veto; they are not strictly Rust), plus Rust keywords (`type`, `impl`,
  `loop`, `match`, `use`, `return`, `self`, `ref`, `move`, `crate`, `super`,
  `mod`, `where`, `async`, `await`, `enum`, `struct`, `trait`, `static`, `const`,
  `pub`, `extern`, `break`, `continue`, `true`, `false`, `let`, `mut`, `union`,
  `macro_rules`). `pyac` itself is NOT exempt — project name, separate pending
  decision (C72). **Implementation pending**: the gate scanner (`naming_gate.rs`
  stop-word list) gets the exemption + a re-measured baseline, but NOT until the
  in-flight student (C98) lands — shifting the metric mid-run would corrupt its
  before/after. Board impact estimate (grep of fn names): ~25 names carry Rust
  type tokens (u16/u32/f32/f64/float/float64/uint32) and ~13 carry keyword tokens
  (some keywords like `match`/`use`/`type` may already be grounded, so the true
  delta is measured at implementation). Task file updated with the same policy.
- **C97: PASS, gate 354 -> 353** (commit `a11b4ee`, signed off; pre-sign-off
  `f31ccc7`). Student chose `unlink` (sole ungrounded token in
  pyac_curation::unlink; the doc comment ALREADY cited `dlas`) ->
  `dataDeletion` via `dlas` (*data-deletion*, "(computing) A deletion" —
  computing sense matches directly: unlink deletes the cited-link + gloss
  records from an entry; `delete` is a lexical form, C44). Citation-alignment
  rename — no citation added, "di" undisturbed. CLI dispatch string `unlink`
  preserved (C78); hyphenated unique translation -> ONE camelCase part (C20);
  no collision. Board sweep first: every 2+-sole-carrier blocked/standing;
  1-sole-carrier words checked — rejected render (memory->glyph-text is a
  render trap for the decode mapping), locale/candidates/feasibility/regions
  (dead literals), format (print/arrangement senses), truncate (acid-bath/
  geometry senses), + 18 words the grounding CLI reports un-grounded.
  rustfmt skipped per C32/C35 (width-neutral; #[path] trap). cited_concept_
  senses stays ["di"]. 4.1M student / 278.5k teacher. **Hot-list candidate**
  (verified non-duplicate): unlink -> `dataDeletion` via `dlas`.
- **C96: PASS, gate 355 -> 354** (commit `ea0fbbb`, signed off; pre-sign-off
  `571e730`). Student chose `refill` (sole ungrounded token in Window::refill,
  vehicle_window.rs) -> `fillAgain` via `htas hdin` (*fill-again*, "fill
  something that had previously been emptied" — verbal sense direct
  action-match; `refill` is a lexical form, C44 alignment). Swept ~40
  unchecked 1-carrier words; most dead literals or render traps. Runner-up
  `required`->`needed` via `pyic` rejected as looser adjectival fit. C95's
  re-eval candidate `load` NOT picked — its reverse-render-trap verdict
  stands. Rejected digest/row/sieve/gloss/register/enforce/marginal (render
  traps, documented). Prose comments keep "refill" (English prose, not
  identifiers). cited_concept_senses stays ["di"]. 4.4M student / 343.5k
  teacher. **Hot-list candidate** (verified non-duplicate): refill ->
  `fillAgain` via `htas hdin`.
- **C95: PASS, gate 356 -> 355** (commit `fbc3fa2`, signed off; pre-sign-off
  `b313b97`). Student chose `repository` (sole ungrounded token in
  repository_dictionary, pyac.rs) -> `depositary` via `pwic tcas`
  (*depositary*, "a facility where things can be deposited for storage or
  safekeeping"; lexical forms include `repository` — C44 alignment, the
  dictionary itself equates the two words). Full board sweep first: every
  2+-sole-carrier blocked/standing; every un-swept 1-sole-carrier checked;
  ~25 rejected candidates documented. **Strongest rival `load` ->
  `vehicleLoading` (`psin hlo7t`) rejected as a reverse render trap** (the
  computing definition matches `load_or_rebuild`, but the vehicle-specific
  surface describes no code sense) — flagged for re-evaluation; it also
  clears exactly 1 violation. **C59 rustfmt trap FIRED** (pyac.rs + its
  #[path] submodules pyac_curation.rs/pyac_run.rs drift) and was fully
  reverted — commit touches only the 1 intended file. Noted: pyac-complexity
  fixture-string "violations" are fn-scanner artifacts inside string
  literals; `seek` in vehicle_window.rs is `std::io::Seek` interface
  (unrenameable). cited_concept_senses stays ["di"]. 5.0M student /
  612.2k teacher. **Hot-list candidate** (verified non-duplicate):
  repository -> `depositary` via `pwic tcas`.
- **C94: PASS, gate 357 -> 356** (commit `93e1039`, signed off; pre-sign-off
  `bd53f4c`). Student chose `make` (sole ungrounded token in
  make_signatureMark_key, operation_registry.rs; zero prior rejections in the
  run log) -> `constructionAct` via `hxik plit` (*construction-act*, "the act
  of constructing something"; lexical forms include `make` — C44 alignment).
  Full board sweep first: every 2+-sole-carrier word blocked/dead/sense-
  rejected (C91/C92 verdicts re-checked against dict-view before accepting);
  1-site words all checked before choosing. Renamed fn + 2 test call sites;
  hand-wrapped over-100-col lines per C35; grounding doc comment added (new
  citation passes the audit — "di" failure unchanged). Rejected abstract-
  builder (make not a lexical form), term (stretch), finding-of-fact (legal
  jury), ancestry (pedigree), sealing-agent, system-of-rules, hexadecimal
  (C93 trap, no new evidence). cited_concept_senses stays ["di"].
  9.0M student / 742.9k teacher. **Hot-list candidate** (verified
  non-duplicate): make -> `constructionAct` via `hxik plit`.
- **C93: PASS, gate 358 -> 357** (commit `6c85d94`, signed off; pre-sign-off
  `068d60f`). Student chose `compound` (sole ungrounded token in add_compound;
  the doc comment ALREADY cited `hnontcic`) -> `unionFormedWhole` via
  `hnontcic` (*union-formed-whole*, "a whole formed by a union of two or more
  elements or parts"). Citation-alignment rename — no new citation, zero risk
  to the cited-key audit. **Teacher independently verified the grounding**
  (lookup-entry + grounding CLI: union-formed-whole grounded, compound
  un-grounded, lexical form "compound"). CLI string `add` and the AddCompound
  parser struct untouched. Rejected frame/text/hex/catalog/~40 one-site words;
  pack/compare/pyac BLOCKED standing. 6.8M student / 2.3M teacher.
  **Hot-list candidate** (verified non-duplicate, appendable on request):
  compound -> `unionFormedWhole` via `hnontcic`.
- **C92: PASS, gate 359 -> 358** (commit `6af3747`, signed off; pre-sign-off
  `61a951b`). Student chose `entries` (ungrounded token in
  entries_with_englishLanguage, accounting_entry.rs) -> `dictionaryEntry` via
  `tlat kwon` (*dictionary-entry*, "the entry in a dictionary of information
  about a word"). Notable: the student APPLIED THE EXISTING hot-list mapping
  (gate-safe-names.md row 85) rather than coining — and correctly did not
  append a duplicate row. Plural->singular per C26, with in-repo precedent
  (`known_synset` returns a BTreeSet under a singular concept name). Full
  board sweep documented: 2-sole-carrier words all blocked on sense, plus
  window/frame/header/text rejected for definition mismatch. The "di"
  cited_concept_senses failure was reproduced on the clean tree with the
  change stashed — confirmed pre-existing. 5.1M student / 986.6k teacher.
- **C91: PASS, gate 360 -> 359** (commit `b1a739e`, signed off; pre-sign-off
  `e327e1b`). Student chose `source` (highest-leverage ungrounded word with a
  teacher-verified grounding already in the tree: C20 renamed nine `source`
  names via `hpok hsoun`) -> `informationSource` via `hpok hsoun`
  (*information-source*, "a document (or organization) from which information
  is obtained"). Renamed 5 identifiers across 18 files; `lookup_bequest_source`
  is the sole carrier (clears the gate), the other four renamed for consistent
  grounding (keep other ungrounded tokens by design). Dual sense fit (source
  citation + glyph source text) verified by C20 precedent. Rejected
  postings/path/reader/dependency/fail/end on sense-fit — no fabricated keys;
  pack/compare BLOCKED standing. **Process note**: this run FAILED mid-flight
  before its gates; teacher preserved the uncommitted 18-file work and messaged
  the student to resume — third successful mid-run recovery after C75/C77.
  cited_concept_senses stays ["di"] (`hpok hsoun` already cited in
  code_compiler.rs). 9.1M student / 1.3M teacher.
- **C90: PASS, gate 361 -> 360** (commit `e260fe0`, signed off; pre-sign-off
  `71dc40d`). Student chose `translate` (sole ungrounded token in translate_word,
  mind_call.rs) -> `interpret` via `ryan tyif` (*interpret*, "restate (words)
  from one language into another language"; OEWN v:00961859-v exact-sense).
  Three converging signals (C47): lexical form of `ryan tyif` (C44); exact-sense
  link; the tree already uses the grounded `interpret_corpus` and
  dictionary/interpret.rs is "Named after `ryan tyif`" — the key is already
  cited, so the new citation cannot shift the "di" failure. Width-neutral
  rename; rustfmt drift-folding reverted per C35/C59. LLM prompt, CLI dispatch
  string, JSON fields unchanged. Rejected vehicle-window (physical pane vs
  streaming buffer), dictionary-entry (projections not entries),
  interpretation-of-thought, meaning-assigner, translatable-thing,
  translation-without-rotation. 3.3M student / 602.8k teacher. **Hot-list
  candidate**: translate -> `interpret` via `ryan tyif`. **Follow-ups still
  open**: window -> `vehicleWindow` (definition-mismatch caveat), entries ->
  `dictionaryEntry` (projection-sense caveat).
- **C89: PASS, gate 362 -> 361** (commit `bc306d6`, signed off; pre-sign-off
  `a2887ca`). Student chose `link` (sole ungrounded token in fn link,
  pyac_curation.rs; the doc comment ALREADY cited `rwoc hl6n`) -> `seriesLink`
  via `rwoc hl6n` (*series-link*, "the means of connection between things
  linked in series"; lexical forms link/nexus). Cleanest-rename pattern
  (C25/C38/C41 citation-alignment) + C44 lexical-form alignment; no new
  citation, so the "di" failure stayed undisturbed. The code's sense matches
  directly: fn link writes `be series-link` records (pyac.rs renderer proves
  the record shape). Rejected data-link/logical-connection/connectedness;
  swept projection/end/path/mood/field/reader/postings/dependency/fail — all
  render traps or standing blocks. Clean 1-violation alternatives noted for
  follow-ups: `translate`->`interpret` (`ryan tyif`), `entries`->
  `dictionaryEntry`. 4.7M student / 576.7k teacher. **Hot-list candidate**:
  link -> `seriesLink` via `rwoc hl6n`.
- **C88: PASS, gate 363 -> 362** (commit `da05622`, signed off; pre-sign-off
  `f79d0dd`). Student chose `coverage` (sole carrier, real function in
  pyac-mantissa-base.rs) -> `coverageExtent` via `tyun kwak` (*coverage-extent*,
  "the extent to which something is covered"). C44 alignment + direct
  definitional match (weighted share of prime-occurrence mass made exact) — not
  an analogy. After C86's BLOCKED saturated the high-leverage words, the student
  re-swept the board and picked coverage for the strongest remaining match.
  Renamed coverage + greedy_coverage (token consistency, keeps `greedy`
  violation by design); added `#![allow(non_snake_case)]` to the bin per repo
  convention (C74 lesson — zero new warnings). Rejected with evidence: payload
  (cargo/warhead), bytes/programlet/indexed (dead literals), window (test-helper
  sole carrier), native (personal/flora), legal/header/output/project/parity/
  process/assemble/time (mismatches). cited_concept_senses stays ["di"].
  6.8M student / 551.1k teacher. **Hot-list candidate**: coverage ->
  `coverageExtent` via `tyun kwak`. **Follow-up candidates**: execution ->
  `carryingIntoAction` (`pcim twot`, loose fit), window -> `vehicleWindow`
  (`tlon twac`, test-helper sole carrier).
- **C87: PASS, gate 364 -> 363** (commit `92b99d7`, signed off; pre-sign-off
  `a6ad247`). Student chose `category` (sole ungrounded token in word_category,
  conceptual_category.rs) -> `conceptualCategory` via `tyun tsuk`
  (*conceptual-category*, "a general concept that marks divisions or
  coordinations in a conceptual scheme"). Strongest remaining signal after C86's
  BLOCKED saturated the high-leverage words: the module doc already cites
  `tyun tsuk` as its namesake (citation-alignment) and `category` is the entry's
  English lexical form (C44). One file renamed + grounding comment; student
  reverted rustfmt's drift-folding per the C35 lesson. Rejected rowwise (dead
  literal), verb/arguments (word-class vs signature accessors), source
  (borderline). cited_concept_senses stays ["di"]. 4.8M student / 525.9k teacher.
  **Hot-list candidate**: category -> `conceptualCategory` via `tyun tsuk`.
- **C86: BLOCKED, gate 364 -> 364** (no commit; tree verified clean). Student
  investigated `compare` — the highest-leverage NON-blocked word (3 sole carriers:
  compare_lookup drives an index binary search; compare_signatureMark/_to_key) —
  and ruled it a genuine vocabulary gap: all three return `std::cmp::Ordering`
  (relative ORDER), while every dictionary comparison sense is likeness/similarity
  (liken, likening, comparable-state, comparable-qualities,
  similarity-based-comparison); gloss sweeps for order/arrange/rank/precede
  returned no ordering-compare verb. Renaming would be a render trap (FAILURE per
  duty file). Runners-up (reader/projection/postings/path/field/fail/end/
  dependency) all fitless with evidence. Second BLOCKED after C71's `pack` — the
  high-leverage board is saturated (blocked/type-names/proper-name). Finding
  folded into the task file's BLOCKED paragraph.

- **C85: PASS, gate 366 -> 364** (commit `ec5e78b`, signed off; pre-sign-off
  `d67c92b`). Student chose `visible` (sole ungrounded token in evaluate_visible +
  evaluate_visible_prediction; C84-flagged follow-up) -> `availablePresence` via
  `hlic hnat` (*available-presence*, "present and easily available"; `visible` is
  an English lexical form of the entry — C44 alignment pattern). Re-evaluated
  C84's "weak" verdict under the C9/C42 rule: available-presence is a genuine
  fit for the feedback-available vs sealed held-out split; `eyesight` stays a
  render trap. Both fns renamed + 10 test call sites; `hlic hnat` grounding
  comments added keeping the `fwak pluk`/`bjin` citations. **Note**: one
  remaining `visible` hit is the pyac-complexity parser-test FIXTURE STRING
  (the gate's scanner matches `fn` inside string literals) — test data, not an
  identifier; unfixable by rename. Rejected compare family (six runs standing)
  and the available-family gloss alternates (accessible-item/reachable/exposed/
  disclosed/open-up — item senses). cited_concept_senses stays ["di"].
  6.6M student / 472.5k teacher. **Hot-list candidates pending**: speech ->
  `formClass`, apply -> `attaching`, predictions -> `prediction`, visible ->
  `availablePresence`.
- **C84: PASS, gate 368 -> 366** (commit `6584599`, signed off; pre-sign-off
  `1dd297b`). Student chose `predictions` (sole ungrounded token in
  evaluate_predictions method + private helper; C83-flagged follow-up) ->
  `prediction` via `bjin` (*prediction*, "A statement of what will happen in the
  future", Wiktionary). Strongest grounding signal on the board: the judge
  cluster already encodes `bjin` as the prediction vector (PREDICTION=0x68b1,
  verified via a throwaway word_code example then removed); the module doc
  already calls the outputs predictions; the singular `evaluate_prediction_bits`
  was already gate-passing in the same file (C47 convention + C26 plural->
  singular). All three names renamed + 2 test call sites; `bjin` grounding
  comment added. Rejected compare family (resemblance vs Ordering, C68/C77/C78/
  C79 stand), visible (weak fits, left as follow-up), field/dependency/postings/
  path/end/version/verdict with evidence. cited_concept_senses stays ["di"].
  8.8M student / 665.4k teacher. **Hot-list candidates pending for
  gate-safe-names.md**: speech -> `formClass`, apply -> `attaching`,
  predictions -> `prediction` via `bjin`. Follow-up candidates: `visible` (2
  sole), compare (render-trapped), plus the blocked set.
- **C83: PASS, gate 370 -> 368** (commit `b767550`, signed off; pre-sign-off
  `125813d`). Student chose `score` (sole ungrounded token in score_cluster +
  score_prediction_bits) -> `evaluate` via `fwak pluk` (*evaluate*, "form a
  critical opinion of"). Decisive evidence: evaluate.rs's module doc already
  says "Named after `fwak pluk`" — the module's namesake word IS the grounding
  (C25/C41/C47 citation-alignment). Third successful re-evaluation of a prior
  rejection: C79/C81/C82 rejected contest-score (that stands), but `fwak pluk`
  was never considered. All five score_* fns renamed evaluate_*; grounding
  comment added; cited_concept_senses stays ["di"]. `evaluate_visible*` keep
  violations only from separate tokens `visible`/`predictions` — follow-up
  candidates. 5.0M student / 212.4k teacher.
- **C82: PASS, gate 372 -> 370** (commit `4ae96cb`, signed off; pre-sign-off
  `993bddb`). Student chose `lexical` (sole ungrounded token in
  lexical_wordForm_for_key + lexical_form) -> `wordForm` via `tlat hfam`
  (*word-form*). This RE-EVALUATED C81's dead-literal-surface verdict under the
  C9/C42 rule ("a dead literal surface is not a dead word") — the second
  successful reopen after C80's `apply`. Completes the C70 `wordForm` convention
  and aligns with the `tlat hfam` citation the reader doc already carried.
  Redundant token folded (C38 precedent); no new citation; cited_concept_senses
  stays ["di"]. `LexicalForm` struct untouched (gate scans fn names; 15-file
  rename is a separate follow-up). 4.4M student / 300.8k teacher.
- **C81: PASS, gate 373 -> 372** (commit `7bcddaa`, signed off; pre-sign-off
  `028b2fb`). Student chose `definitions` (sole ungrounded token in
  locateAttempt_definitions; doc comment already cited `pcat nyif`) ->
  `definition` via `pcat nyif` (*definition*, "a concise explanation of the
  meaning of a word, phrase, or symbol"; verified in kwon/pc.pya).
  Citation-alignment rename (C25/C38/C41/C58) + plural->singular tactic
  (C26/C40). Student swept all higher-carrier words first (payload 9, wide 10,
  rowwise 8, fix/type/rows 6, ...) — every alternative blocked, rejected with
  standing evidence, or fitless; deliberate 1-violation leverage over forcing a
  wrong name on a higher carrier ("a render trap is a FAILURE, not a pass").
  cited_concept_senses stays ["di"]. 10.5M student / 734.8k teacher.
- **C80: PASS, gate 375 -> 373** (commit `37ead0f`, signed off; pre-sign-off
  `aa8784f`). Student chose `apply` (sole ungrounded token in pyac_linker::apply +
  pyac_wiktionary::apply, both write source links/glosses into entries) ->
  `attaching` via `vlan` (*attaching*, "cause to be attached"; OEWN + SUMO). The
  dead literal dict-view surface was reopened by the re-evaluation rule; the
  `attach` family sweep found the entry — lexical-form tactic in reverse (C23/C79
  precedent). Grounding doc comments with `vlan` citation added; cited_concept_senses
  stays ["di"]. Co-carrier apply_* tools left alone (their violations are other
  tokens). Avoided the C59 #[path] recursion trap. 6.9M student / 172.6k teacher.
  **Hot-list candidates pending for gate-safe-names.md**: C79 speech -> `formClass`
  (`hfam tsuk`); C80 apply -> `attaching` (`vlan`).
- **C79: PASS, gate 377 -> 375** (commit `8e2841f`, signed off; pre-sign-off
  `e860ed4`). Student chose `speech` (sole ungrounded token in
  wordnet_part_of_speech + is_part_of_speech_computerFile, same
  grammatical-category sense) -> `formClass` via `hfam tsuk` (*form-class*,
  "one of the traditional categories of words intended to reflect their
  functions in a grammatical context"; lexical forms include "part of speech").
  dict-view.sh `speech` literal view dead; the `part-of-speech` compound sweep
  found the grounded entry — a good example of the lexical-form tactic. Hyphenated
  unique translation -> one camelCase part (C20 pattern). Full `hfam tsuk`
  citation on both first-use fns; cited_concept_senses stays ["di"]. Rejected
  liken/likening/comparable-state (Ordering vs analogy), contest-score/
  performance-score/low-rank-assignment (game/rank vs IWSP fitness),
  manner-of-speaking/oral-communication (style/act vs category). 3.0M student /
  313.0k teacher. **Hot-list candidate for gate-safe-names.md**: speech ->
  `formClass` — next docs pass should add the row (student left the edit per the
  API-docs-are-student's-job rule).
- **C78: PASS, gate 380 -> 377** (commit `3eabf6e`, signed off; pre-sign-off
  `c2b804c`). Student chose `prepare` (4 gated identifiers, 3 sole carriers) ->
  `preparation` via `prip` (*preparation*, "the activity of putting or setting in
  order in advance of some act or purpose"). Completes the existing "storage
  preparation" convention (C47 pattern). Full `prip` citation on two first-use
  fns; cited_concept_senses failure stays exactly ["di"]. `preparation_rowwise`
  keeps one violation (`rowwise` ungrounded) — renamed for token consistency per
  C38. CLI strings untouched (interface, not identifiers). Rejected liken
  (Ordering vs similarity), information-source (multi-token), enumeration-book
  (lower leverage), quotable/court-summons (cite), ice-cream-float/air-bladder
  (float), lector/manuscript-reviewer, fieldwork-location/field-of-force (field),
  drug-dependence (dependency); pack C71 BLOCKED stands. 9.5M student / 284.8k
  teacher. Note: pyac-projection-bench.rs (60.5 KB) and gpu/worker/pack_io.rs
  (19.8 KB) were already over the 16 KB rule before this rename — split is a
  separate future task, not a gate-rename concern.
- **Gate-safe vocabulary map DELIVERED** (commit `ec1410e`, signed off;
  pre-sign-off `4eca857`): `skills/pyac-vocabulary/gate-safe-names.md` (11.9 KB)
  — 49-row hot list, ALL 67 translations verified via the `grounding` CLI,
  9 blocked terms with standing evidence, discovery workflow, maintenance rule.
  Pointer added to `skills/pyac-vocabulary/SKILL.md`. Student corrected two
  stale duty-file hints (volume→`kwon` not `tcas pyap`; bequest→`hlen dlip` not
  `hyif hwus`); both fixed in the task file. 5.3M student / 812.1k teacher.
- **Follow-up flagged (dictionary work, not started)**: possible latent
  duplicate — `hzeut` also resolves to unique=metadata, same as `hze2t` (C76's
  profile key). `duplicate-groups kwon` reports 0, so nothing flags it; needs a
  separate look before anyone grounds another word to `hzeut`.
- **C78 running** (rename, high effort) — next gate cycle from baseline 380.

- **RESUMED** (2026-12-11 ~21:25 ET): user freed the processor and restarted the
  pipeline; watchdog `schedule-50dc556d-3e39-4afc-ad1f-ee7ebedabafb` un-paused.
  C77's mid-run work was preserved through the pause and completed cleanly.
- **New work stream**: gate-safe vocabulary map — duty file
  `software-documentation/notes/strata/task-gate-vocabulary-docs.md` (`fb3a1b6`),
  student `docs-gate-vocab-1` authoring `skills/pyac-vocabulary/gate-safe-names.md`
  (reflex-term -> grounded-name hot list, blocked terms, discovery workflow).

- branch: `dev-vocab`
- naming gate: `found 331 violations` (teacher-verified after C100; the Rust
  exemption landed at 334, commit `293f900`; `cargo test
  --release -q --test naming_gate -- --ignored`)
- **C77: PASS, gate 382 -> 380** (commit `d82f911`, signed off; pre-sign-off
  `34de937`). Student chose `build` (sole ungrounded token in build_lookup +
  ReverseUniqueIndex::build, both build abstract data structures) ->
  `abstractBuilder` via `tlip plit` (*abstract-builder*, "build or establish
  something abstract"). Scoped to sole carriers (build_judge_cluster has second
  token judge; load_or_rebuild violation is load). No new citation added so the
  cited_concept_senses "di" failure stayed undisturbed. Rejected construction-act
  (noun-phrase), liken (resemblance vs Ordering), real-number/decimal-number
  (mathematical vs IEEE-754), characteristic-state-of-feeling (emotional vs
  grammatical). **Process note**: this run was paused mid-flight at user request
  (processor needed); teacher preserved the uncommitted work through the pause
  and resumed the student to finish — recovery verified, work not discarded.
  1.5M student / 361.7k teacher.
- **C76: PASS, gate 384 -> 382** (commit `e09c073`, signed off; pre-sign-off
  `07c99f0`). Student chose `profile` (sole ungrounded token in 2 function names) -> `metadata`
  via `hze2t` (*metadata*, "data about data"; the profile file `kwon/hze2t.pya` carries this
  unique translation). Renamed is_profile_sentence->is_metadata_sentence,
  read_profile_metadata->read_metadata (collapsed redundancy with already-grounded metadata
  token). Added `hze2t` citation + definition to both doc comments. 1 file (+15/-9). Scoped to
  sole-carriers only: other 5 profile identifiers carry a second ungrounded token
  (records/version/write); profile_version is public API + struct fields with ~25 refs — out of
  scope. Rejected vertical-crustal-section/characteristic-profile/profile-outline/biographical-
  sketch/profiling (geometric/outline/behavioral senses). 8.0M student / 1.4M teacher.
- **C75: PASS, gate 388 -> 384** (commit `e4b18ac`, signed off; pre-sign-off
  `b0d1d95`). Student chose `shard` (sole ungrounded token in 4 identifiers; doc comment already
  cited `drec pfun` for the shard concept — C25/C38/C41 citation-alignment) -> `separatePart`
  via `drec pfun` (*separate-part*, "a separate part of a whole"). Renamed
  shard_computerFileName/shard_prefix/shard_prefix_from_computerFileName/is_shard_computerFileName
  + test fn. 6 files (+51/-43). Rejected incomplete-piece (shard is a complete partition),
  broken-off-piece, natural-portion, share-portion, distance-piece. **Process note**: the student
  exited mid-run once leaving uncommitted work in the tree; the teacher messaged it to resume and
  complete rather than discarding (never discard uncommitted work). 4.6M student / 1.8M teacher.
- **C74: PASS, gate 390 -> 388** (commit `a27076f`, signed off; pre-sign-off
  `b9f2abf`). Student chose `file` (two sole carriers + strongest grounding signal: C18 already
  grounded computerFile via `kyut hfas` in same file) -> `computerFile`/`computerFileName` via
  `kyut hfas` and `vlam`. Renamed file token in six identifiers across 7 files (+57/-35):
  read_subjectHeading_file->read_subjectHeading_computerFile,
  ruleSpecifiedDataProcessing_file_name->ruleSpecifiedDataProcessing_computerFileName (both sole
  carriers cleared), plus four multi-token carriers where file token now grounded but they still
  fail on speech/shard tokens. Completed existing computerFile convention from C18. Per-site
  exclusions documented: quiz test (round-trips Sequential encoding not file), pyac-complexity test
  helper (camelCase rename added new non_snake_case warning, reverted). Rejected compare/mood/score/
  prepare/end/cite/build/field/path/postings/apply/dependency/reader/projection/profile/fail with
  fresh evidence. 8.3M student / 797.1k teacher.
- **C73: PASS, gate 392 -> 390** (commit `a0b85cb`, signed off; pre-sign-off
  `b1ad4d8`). Student chose `extremum` (sole ungrounded token in two probe functions + co-carrier
  in one) -> `extremePoint` via `trum pcoc` (*extreme-point*, "the point located farthest from the
  middle of something"; extremum is a lexical form — C44 pattern). Renamed extremum->extremePoint
  in three probe functions + updated all 8 call sites. Added `trum pcoc` grounding doc comments.
  3 files (+24/-13). Rejected lower-limit/upper-limit/minimum/maximum (one-sided, narrow to min or
  max; probes exercise both), limit-point (a limit, not an extremum), extreme-quantity (excessive,
  not min/max). Did not re-litigate pack BLOCKED from C71. 8.5M student / 489.0k teacher.
- **C72: PASS, gate 394 -> 392** (commit `b89ad1f`, signed off; pre-sign-off
  `ff0204c`). Student chose `write` (sole ungrounded token in two names — write_declaration +
  front_matter::write) -> `computerDataRecord` via `pwic dzan` (*computer-data-record*, "record
  data on a computer"; lexical forms include write itself). C71 BLOCKED on pack (7 sole carriers,
  ~25 family sweeps confirmed all candidates physical/specific); u16/pyac returned no dictionary
  entry (technical gaps). Renamed write_declaration->computerDataRecord_declaration,
  front_matter::write->front_matter::computerDataRecord. Added `pwic dzan` grounding doc comments.
  3 files (+12/-8). Rejected abstract-builder/construction-act (build), prediction (1 sole carrier),
  contest-score (score), series-link (cite), plus ~15 confirmed dead/wrong-sense words. 6.3M student
  / 456.1k teacher.
- **C71: BLOCKED on pack** (commit c81093f task-file update documenting this as legitimate finding).
  Student confirmed B8 already grounded codelet-group sense as cluster; remaining byte/value/hex packers
  have no fitting unique translation. This is a real vocabulary gap finding, not a miss. 0M student /
  0k teacher (no edit).
- **C70: PASS, gate 396 -> 394** (commit `029fa74`, signed off; pre-sign-off
  `6852a20`). Student chose `forms` (sole ungrounded token in lookup_forms +
  englishLanguage_forms, co-carrier in two more) -> `wordForm` via `tlat hfam` (*word-form*,
  "phonological/orthographic sound or appearance of a word"). Citation-alignment rename: tree
  already carries `tlat hfam` citation in consciousness_entry.rs and rule_book.rs for the same
  concept. Renamed lookup_forms->lookup_wordForm, englishLanguage_forms->englishLanguage_wordForm,
  lexical_forms_for_key->lexical_wordForm_for_key (keeps separate ungrounded token lexical). Left
  attach_unique_forms alone per C38 (unique-translation sense, not word-form sense). Added `tlat hfam`
  grounding doc comments. 2 files (+21/-11). Rejected pack/pyac/prepare/float/compare/write/score/path/
  end/build/cite/fail/field/mood/dependency/postings/reader/projection/profile/u16/f32/f64/uint32/file
  with fresh evidence or prior-run confirmation. 7.0M student / 353.6k teacher.
- **C69: PASS, gate 398 -> 396** (commit `425df84`, signed off; pre-sign-off
  `be71bbf`). Student chose `usage` (sole ungrounded token in two identifiers — usage +
  add_usage, both return CLI help text) -> `instructionalMessage` via `drut nyac`
  (*instructional-message*, "a message describing how something is to be done"; lexical forms
  direction/instruction/教程). C68 rejected usage against kluc kyoc (utilisation = act of
  using), but gloss/family sweep found drut nyac fits: a CLI usage message IS "a message
  describing how something is to be done". Renamed usage->instructionalMessage (29 call sites
  across 17 submodules) + add_usage->add_instructionalMessage. Added `drut nyac` grounding doc
  comments. 19 files (+38/-32). Rejected prepare/float/compare/score/write/path/end/build/cite/
  fail/field/form/mood/dependency/postings/reader/pack/u16/f32/f64/uint32/pyac with fresh evidence
  or prior-run confirmation. 7.5M student / 625.4k teacher.
- **C68: PASS, gate 400 -> 398** (commit `1bad2e8`, signed off; pre-sign-off
  `532d975`). Student chose `lemma` (sole ungrounded token in `lemma_count`, two carriers —
  WordNetGraph + SumoCrosswalk) -> `subjectHeading` via `hti7c hnim` (*subject-heading*,
  "heading that indicates the subject of an annotation/literary composition/dictionary entry";
  lexical form is lemma — C44/C56/C67 pattern). Renamed lemma_count->subjectHeading_count in
  both carriers + read_lemma_file->read_subjectHeading_file. Added `hti7c hnim` grounding doc
  comments. 3 files (+14/-7). Rejected pack (B8 already grounded codelet-group sense as cluster,
  byte/value/hex packers don't fit), compare/liken (resemblance vs ordering), score/write/path/
  end/build/cite/catalog/usage with fresh evidence. Confirmed prior-run rejections for pyac/fail/
  field/row/float/form/u16/f32/f64/uint32. 12.0M student / 635.0k teacher.
- **C67: PASS, gate 401 -> 400** (commit `9b0fbec`, signed off; pre-sign-off
  `f6bebc4`). Student chose `string` (sole ungrounded token in `value_string`) ->
  `linearSequence` via `hkom jrac` (*linear-sequence*, "a linear sequence as of
  characters, words, proteins, etc."; lexical form is "string" — C27 precedent).
  Renamed value_string->value_linearSequence + added `hkom jrac` grounding doc comment.
  One file changed (sequential/mod.rs). Rejected pyac/float/u16/uint32/field/row/form/
  fail with fresh evidence or prior-run confirmation. Hit submodule-recursion trap during
  rustfmt (touched 3 unrelated files), all reverted via checkout+restore leaving only the
  rename. 3.8M student / 729.3k teacher.
- **C66: PASS, gate 410 -> 401** (commit `6bf2188`, signed off; pre-sign-off
  `9f8707b`). Student chose `canonical` (sole ungrounded token in 9 function names +
  co-carrier in 3, highest-payoff on board) -> `orthodoxConforming` via `hrif hwaf`
  (*orthodox-conforming*, "conforming to orthodox or recognized rules"; lexical forms
  include canonical/canonic/sanctioned — C44 alignment). **Overturns C64/C65 BLOCKED
  verdicts**: they rejected on literal-term view alone (dict-view.sh canonical returns
  only biblical-canon-entry/orthodox-conforming); full lexical-form + gloss/family sweep
  found `hrif hwaf` carries canonical as a lexical form. Renamed 12 function names + all
  call sites across 18 files (+63/-49); added `hrif hwaf` grounding doc citations to 3
  primary carriers. Left struct field/section strings/error prose/DirectIndexKey::Canonical
  alone (gate scans function names only). Hand-wrapped 2 overlong lines per C35 tactic.
  Rejected biblical-canon-entry (wrong POS/sense), standard-conforming, definitive,
  authorised, accepted, prescribed-usage, conformant-form, conformity-with-established-forms,
  formally-prescribed, normative-attribute, prescriptive with definitions. 4.7M student /
  1.1M teacher.
- **C65: PASS, gate 412 -> 410** (commit `65a340c`, signed off; pre-sign-off
  `93514d0`). Student chose `root` (ungrounded token in 6 fn names, two distinct senses
  per C38) -> `rootWord` via `hbis hrif` (*root-word*, "a word serving as the basis for
  inflected or derived forms") + `etymon` via `tlat hbis` (*etymon*, "simple form inferred
  as the common basis from which related words can be derived"). Renamed is_root_word->
  is_rootWord, is_root->is_rootWord (classification sense); next_generated_ssa_root->
  next_generated_ssa_etymon, next_root_for_emission->next_etymon_for_emission (SSA-name
  sense, citation-aligned with existing `tlat hbis` doc comments). Updated 2 doc references.
  Left fix_root_words (plural ungrounded) and authored_dictionary_root (directory-root
  sense, test helper) per C38. Re-evaluated canonical rejection under current mechanism:
  only biblical-canon-entry/orthodox-conforming available, both sense-mismatches for
  authoritative-index sense. 12.6M student / 1.2M teacher.
- **C64: PASS, gate 414 -> 412** (commit `76d1e6f`, signed off; pre-sign-off
  `594d357`). Student chose `plan` (2 sole-carrier functions sharing one clean sense)
  -> `planMaking` via `hrom syet` (*plan-making*, "make plans for something"; plan is
  a lexical form — C44 alignment). Renamed pub fn plan in pyac_linker.rs +
  pyac_wiktionary.rs + 3 call sites across 4 files (+11/-6); added `hrom syet`
  grounding doc comments. Rejected canonical (9 sole carriers — BLOCKED, only
  biblical-canon-entry/orthodox-conforming available, both sense-mismatches),
  pack/u16/pyac/compare/prepare (render-traps or technical dead-ends). 9.0M student /
  2.1M teacher.
- **C63: PASS, gate 420 -> 414** (commit `61feea5`, signed off; pre-sign-off
  `44d4a54`). Student chose `offset`/`offsets` (sole ungrounded token in 13 gated
  identifiers, all with one sense: position identifying where information is stored)
  -> `computerAddress` via `kyut hdiis` (*computer-address*, "the code that identifies
  where a piece of information is stored"). Re-evaluated C62 rejection on literal view
  alone; gloss sweep found the fit. Renamed token in 12 definitions + all call sites
  across 19 files (+80/-52); added `kyut hdiis` grounding doc comments to 4 functions,
  extended 2 existing doc comments. Plural->singular per C26 (gate matches exact unique
  translation computer-address). Six sole-token carriers cleared; seven multi-word
  carriers keep their other ungrounded words but offset token is gone from all. Rejected
  pack (7 sole carriers — physical senses only), offshoot/beginning/compensating-equivalent
  (C62 literal-view candidates — none fits stored-position sense). 11.1M student / 472.4k teacher.
- **C62: PASS, gate 422 -> 420** (commit `50850d7`, signed off; pre-sign-off
  `abb8794`). Student chose `frame` (sole ungrounded token in 2 private render
  helpers sharing identical sense) -> `framedEnclosure` via `blit tram`
  (*framed-enclosure*, "enclose in a frame, as of a picture"). Renamed both
  definitions + all 17 call sites across interpret.rs and signify_meaning.rs;
  added `blit tram` grounding doc comments. `take_zi_frame` left unrenamed
  (reverse sense — parsing not constructing, per C38). Rejected pack/offsets/
  canonical/pyac/reader/compare/prepare/write/score/usage/profile/projection/
  postings/dependency/extremum/fail/mood/lemma/build/apply/root/cite/verb with
  fresh evidence. 5.1M student / 1.1M teacher.
- **C61: PASS, gate 426 -> 422** (commit `71565be`, signed off; pre-sign-off
  `1d36925`). Student chose `invert` (sole ungrounded token in 4 identifiers + 1
  multi-token carrier) -> `additiveInverse` via `qrat hcen` (*additive-inverse*,
  "one of a pair of numbers whose sum is zero"). Re-evaluated C38-C60 rejections:
  prior runs only considered `invertible`/`multiplicative-inverse`/`position-reversal`;
  the fitting entry never surfaced under `dict-view.sh invert` because its lexical
  surface is "additive inverse" (C23/C27 literal-view blind spot). Found via family
  sweeps (additive/negative/negate/opposite/reciprocal/negation) + lookup-entry.
  Renamed 5 function names + all call sites across 4 files; added `qrat hcen`
  grounding doc comments (audit failure stayed ["di"]). Rejected pack/offsets/u16/
  float/pyac/canonical/frame/prepare/compare/cite/extremum with fresh evidence.
  11.2M student / 1.4M teacher.
- **C60: PASS, gate 428 -> 426** (commit `e295e75`, signed off; pre-sign-off
  `7face4c`). Student chose `find` (sole ungrounded token in `find_next_note` +
  `find_bequest_localisation`, plus 4 same-sense multi-token carriers) ->
  `locateAttempt` via `tsoc fret` (*locate-attempt*, "try to locate or discover"),
  completing the repo's existing gate-passing `locateAttempt*` convention (C25/C55
  pattern — completing an existing convention beats coining). Renamed 6 function
  names + all call sites across 6 files; added `tsoc fret` grounding doc comments
  to fourth_musical_interval.rs functions (audit failure stayed ["di"] — key was
  already cited 5x in tree with external links). Rejected pack/offsets/invert/
  canonical/compare/prepare/frame with fresh dict-view evidence; lemma->lexeme
  rejected as sense shift. 5.0M student / 326.3k teacher.
- **C59: PASS, gate 429 -> 428** (commit `32bd9fe`, signed off; pre-sign-off
  `ce48c6b`). Student chose `compile` (sole ungrounded token in
  `compile_from_glyph`, source.rs) -> `existingMaterialCompilation` via
  `kcot hk6n` (*existing-material-compilation*, "put together out of existing
  material"), a citation-alignment rename: the function's doc comment already
  carried the `kcot hk6n` citation, so aligning the identifier to the cited
  unique translation completes the module's existing convention (C41/C25/C47/
  C51/C58 pattern). Renamed `compile_from_glyph` ->
  `existingMaterialCompilation_from_glyph` + its single call site (2 files);
  grounding doc comment already present (audit failure stayed ["di"]).
  Rejected pack/invert/offsets/frame/canonical/compare/prepare/float as render
  traps or sense mismatches. Trap: rustfmt over `bin/pyac-dictionary.rs`
  recursed into its 18 `#[path]` submodules; student reverted all 18 (commit
  touched only 2 files). 11.2M student / 2.6M teacher.
- **C58: PASS, gate 431 -> 429** (commit `9c9a360`, signed off; pre-sign-off
  `23fca72`). Student chose `layout` (sole ungrounded token in 2 names, both in
  `data_arrangement_format.rs`) -> `dataArrangementFormat` via `hfam hsuf`
  (*data-arrangement-format*, "the structured arrangement of data"), a
  citation-alignment rename: the module is already cited as `hfam hsuf`, so the
  `layout` identifiers were aligned to that existing citation (C41/C25/C47
  pattern). Renamed `encode_sentence_with_quote_layout` +
  `encode_sentence_with_layout` + 4 call sites (1 file); added `hfam hsuf`
  grounding doc comments (audit failure stayed ["di"]). Rejected
  layout-plan/layout-act/placement as render traps. 7.2M student / 1.1M teacher.
- **C57: PASS, gate 434 -> 431** (commit `d8e2636`, signed off; pre-sign-off
  `2407d94`). Student chose `legacy` (sole ungrounded token in 3 names) ->
  `bequest` via `hlen dlip` (*something bequeathed or handed down*),
  re-evaluating C56's rejection of `bequest`: the `bequest.rs` module is
  already cited as `hlen dlip`, so the legacy-index identifiers were aligned
  to that existing citation (C47 existing-convention pattern) rather than
  coined. One-token-multiple-senses (C38): `legacy` was left in the
  old-wire/codelet-shape sites (`legacy_frame`, `legacy_wrap_payload`,
  `implement_the_legacy_invert_shape`) where `bequest` does not fit. Renamed
  7 identifiers + call sites across 6 files; added `hlen dlip` grounding doc
  comments (audit failure stayed ["di"]). `pack` rejected after a family sweep
  (physical senses only). 4.9M student / 943.1k teacher.
- **C56: PASS, gate 436 -> 434** (commit `b203523`, signed off; pre-sign-off
  `f648ea0`). Student chose `subject` (sole ungrounded token in
  `take_note_subject` + `index_subject`, plus same-sense carrier `subject_end`)
  -> `logicalSubject` via `hpam syas` (*logical-subject*, "the first term of a
  proposition"), completing the `logical_subject` module's own existing
  citation. The literal `dict-view subject` view is blind (no bare-subject
  unique translation); `hpam syas` carries lexical surface `subject` with
  unique translation `logical-subject` (the C44 unique-translation pattern).
  Renamed the three identifiers + all call sites across 11 files; added
  `hpam syas` grounding doc comments (external WordNet/SUMO links, audit
  failure stayed ["di"]). Higher-payoff pack / invert / offsets rejected on
  render-trap evidence. 10.4M student / 1.2M teacher.
- **C55: PASS, gate 438 -> 436** (commit `bef6e14`, signed off; pre-sign-off
  `1d12b60`). Student chose `resolve` (2 sole-token carriers + 1 same-sense) ->
  `locateAttempt` via `tsoc fret` (*locate-attempt*), completing C25's existing
  `locateAttempt*` convention (gate-passing `locateAttempt*` identifiers already
  in query.rs / pyac_curation.rs / investigation_seeking_answers.rs). The literal
  `dict-view resolve` view is blind (discussion-conclusion / solution-finder /
  decision senses — the C23/C27 gloss-vs-surface lesson); the locate family is
  the fit. Renamed `resolve_surface`, `ReverseUniqueIndex::resolve`,
  `resolve_longest_phrases` + all call sites; added `tsoc fret` grounding doc
  comments (key already cited 4x in tree, audit failure stayed ["di"]).
  Rejected pack/offsets/invert/frame/canonical/compare/legacy with dict-view
  evidence. 5 files +33/-22. 7.7M student / 1.2M teacher.
- **C53 / C54: ORPHANED** (no data points). Both subagents were killed before
  committing (DSH-reload orphan pattern); a 20-minute backup heartbeat
  (`schedule-50dc556d`, recurring) now re-dispatches an orphan within 20 minutes
  instead of letting the loop stall across goal rounds.
- **C52: PASS, gate 441 -> 438** (commit `7086e62`, signed off; pre-sign-off
  `02d2e39`). Student chose `expect` (3 sole-token violations + 2 same-sense
  carriers) -> `validityConfirmation` via `syan hpot` (*validity-confirmation*),
  completing the pre-existing `validityConfirmation*` convention (verified
  gate-passing in pyac-dictionary.rs/checks.rs/enforce_naming.rs at the parent).
  Renamed 5 real validation helpers (`semantic::expect`, `expect_word`,
  `expect_end`, `expect_textualMatter`, `expect_mood_end`) + call sites +
  re-exports; added grounding doc comments (audit-safe: `syan hpot` carries
  SUMO+WordNet links, failure stayed ["di"]). Chose plausibility over payoff:
  rejected higher-frequency `pack`/`canonical`/`frame`/`payload`/`profile` (no
  clean fit). 8.8M student / 358.1k teacher.
- **C51: PASS, gate 443 -> 441** (commit `bbffb94`, signed off; pre-sign-off
  `03b8d79`). **First full doc-writing run** (companion section in the dispatch
  from the start). Student chose `source` (2 newly-sole-token carriers) ->
  `informationSource` via `hpok hsoun` (*information-source*), completing C20's
  existing `informationSource` convention. Doc companion: added the `hpok hsoun`
  grounding citation to `informationSource_to_dictionary`; **verified the
  citation-shift empirically** (audit failure stayed ["di"] before and after —
  the entry carries WordNet/SUMO links + English gloss). Rejected the invert
  family + canonical/pack/expect/compare/legacy/prepare/frame/verb/root with
  dict-view evidence. CLI strings preserved. 4 files. 8.2M student / 570.6k
  teacher.
- **C50: PASS, gate 445 -> 443** (commit `214a328`, signed off; pre-sign-off
  `8d6a182`). **First doc-comment-companion run.** Student chose `entries`
  (plural carriers) -> `dictionaryEntry` via `tlat kwon` (*dictionary-entry*),
  completing the existing `dictionaryEntry` convention (C47) + plural->singular
  (C26). Re-checked prior rejections (canonical/invert/compare/frame/write/
  offsets) with dict-view evidence. Applied the new doc-comment companion
  section (re-read the duty file mid-run): added grounding doc comments to the 4
  renamed functions; the `tlat kwon` citation was already cited in query.rs, so
  the `cited_concept_senses` failure did NOT shift (still ["di"]). Caught four
  bench call sites via `--all-targets`. Left `entries_with_englishLanguage` and
  the numeral-'two' test alone (per-site). 10.1M student / 624.5k teacher.
- **C49: PASS, gate 447 -> 445** (commit `bb105ae`, signed off; pre-sign-off
  `6174eb4`). Student chose `text` (12 occurrences, 3 sole-token names) ->
  `textualMatter` via `su hwus tlat` (*textual-matter*, "the words of something
  written"). Applied the C47 existing-convention tactic: `textualMatter` already
  appeared in five gate-passing files pre-rename. Per-site judgment (C38/C40):
  left `encode_text_sentence` (a misnomer — encodes a `Subject::Name`, not text),
  `is_text_frame`/`text_frame_parser` (legacy text-quote form), and `text_verb`
  (the lexical verb `hwus`) alone — grounding-but-wrong would be a failure.
  Skipped doc citations (C45/C48 trap). 8 function names across 6 files +
  hand-wrap. 5.6M student / 791.9k teacher.
- **C48: PASS, gate 449 -> 447** (commit `83fed1a`, signed off; pre-sign-off
  `a33ea12`). Student chose `english` (2 sole-token names) -> `englishLanguage`
  via `pyac qris` (*English-language*, "of or relating to the English language").
  Applied the C47 existing-convention tactic: `englishLanguage` already appeared
  in three gate-passing files pre-rename (decode_to_english.rs, query.rs,
  concept_word.rs). Rejected pack/invert/offsets/frame/text with evidence and
  re-confirmed C23's text render-trap. Proactively skipped doc citations to keep
  the tree at the known cited_concept_senses "di" failure (C45 trap). CLI string
  "decode-to-english" preserved. 10 files, +16/−16. 7.5M student / 728.3k
  teacher.
- **C47: PASS, gate 452 -> 449** (commit `ca8bbd4`, signed off; pre-sign-off
  `7314ef4`). Student chose `volume` (3 sole-token names) -> `dictionary` via
  `kwon` (*dictionary*, "a reference book containing an alphabetical list of
  words"). Strongest grounding signal: `rule_book.rs` already carried gate-passing
  `encode_dictionary*` identifiers encoding the same `DictionaryVolume`, so the
  rename completes an existing convention rather than coining (C33 signatureMark
  shape). 6 function names + call sites across 46 files; `DictionaryVolume` type
  and `volume` variables untouched (gate scans function names). Rejected
  pack/invert/offsets/frame/canonical/compare/text/prepare/write/resolve/source/
  profile/subject/root/legacy with dict-view evidence. +91/−88. 5.0M student /
  649.7k teacher.
- **C46: PASS, gate 453 -> 452** (commit `638960f`, signed off; pre-sign-off
  `b3b45be`). Student chose `export` (sole ungrounded token in the CLI export
  handler) -> `dataExport` via `hfat sroc` (*data-export*, "transfer (electronic
  data) out of a database... in a format other programs can use") — the doc
  comment already carried the `hfat sroc` citation verbatim, so the rename aligns
  the identifier with it (doc-citation tactic). User-facing CLI command string
  `export` preserved; only the Rust identifier renamed. Rejected pack/invert/
  volume/canonical/compare/text/prepare/frame/offsets/legacy/write/resolve/
  profile/subject/root/source with dict-view evidence. 2 files, +3/−3. 5.5M
  student / 297.0k teacher.
- **C45: PASS, gate 455 -> 453** (commit `8fb95cc`, signed off; pre-sign-off
  `20f16ca`). Student chose `normalize` (2 sole-token names) -> `normalise` via
  `su kyoc rwun` (*normalise*, "make normal or cause to conform to a norm or
  standard") — a spelling alignment (dictionary uses British -ise; code used
  American -ize), length-neutral. Swept ~20 candidate words, each a render trap
  for the code's sense (invert/compare/mood/root/reader/score/canonical/pack/
  volume/etc.). Note: the student tried the convention Pyac doc citation but the
  pre-existing-broken `cited_concept_senses` audit rejected it and shifted the
  failure off the known "di" assertion, so they removed it to keep the tree at
  the known pre-existing failure. 6 files, +18/−18. 5.5M student / 395.9k
  teacher.
- **C44: PASS, gate 458 -> 455** (commit `df34dfa`, signed off; pre-sign-off
  `99b78b6`). Student chose `location` (3 sole-token + 1 multi-token carrier).
  Key grounding move: `dict-view.sh location` shows no bare `location` unique
  translation, but `tcas pyap` carries `location` as a *lexical form* and its
  unique translation is `localisation` ("a determination of the place where
  something is") — a clean sense match for `localisation(key)` determining an
  entry's codelet range. Re-evaluated C9's re-pointing-era rejection and C40's
  evidence-free set-aside; re-swept the family (position/site/place/spot/area/
  region). Renamed 4 function names + `tcas pyap` doc citation; preserved data
  strings (`"entry-location"`, `--location`, pyac-vliw-core's `word_location`).
  6 files, +21/−19. 7.3M student / 444.0k teacher.
- **C43: PASS, gate 462 -> 458** (commit `051b814`, signed off; pre-sign-off
  `f40af9f`). Student chose `date` (6 names, 4 sole-token) and re-evaluated C38's
  rejection — C38 had found only *verb* senses for `date`, but a family sweep
  (dateline/epoch/timestamp/calendar/day/time/moment) found the grounded **noun**
  `tyi2m` (*timestamp*, "the date and time at which an event occurred"). The
  code's date literal is a uint64 of milliseconds since the Unix epoch — a
  datetime — so `date`→`timestamp` is an accurate grounding, not a sense shift.
  Renamed 6 function names (+ `tyi2m` doc citation), left the `DateInstruction`
  struct and date consts (gate scans function names only). Rejected verb senses
  and `date-of-reference` with evidence. 3 files, +22/−16. 7.2M student /
  273.9k teacher.
- **C42: PASS, gate 464 -> 462** (commit `877a6d2`, signed off; pre-sign-off
  `8932e64`). Student chose `string` (3 sole-token carriers) and re-checked it:
  C9 had rejected `string` under the *re-pointing* path, but the rename mechanism
  revealed the repo already carries `key_to_spelling` in the spell->spelling
  campaign precedent files. Renamed the two remaining `key_to_string` carriers
  (`fix_prepositions.rs`, `replace_grammar_unique.rs`) to `key_to_spelling` via
  `jlin` (*spelling*), adding the `jlin` doc citation per the repo convention.
  Left `value_string` (render trap: generic payload representation, not "forming
  words with letters") and the multi-token test name with evidence. 2 files,
  +12/−6. 5.8M student / 275.8k teacher.
- **C41: PASS, gate 468 -> 464** (commit `5683666`, signed off; pre-sign-off
  `44953d7`). Student chose `header` (5 sole-token names) — a word B9/C26/C38/C39
  had all set aside, but only on the *bare-word* grounding question. It tried the
  rename path to the grounded compound `hyif hwus` (*front-matter*, "written
  matter preceding the main text of a book") and found `front_matter.rs`'s doc
  **already carried that citation** — so the rename aligns identifiers with the
  code's own citation (C25/C38 shape). Renamed the front-matter sense (9 of 12
  names) to `frontMatter`; left `decode_quote_header` (quote bit-field sense) and
  the two quiz sequential-header tests with evidence. Per-site collision check
  clean. 6 files, +22/−22. 5.2M student / 562.9k teacher.
- **C40: PASS, gate 471 -> 468** (commit `29c004e`, signed off; pre-sign-off
  `a2be54b`). Student chose `sections` (4 sole-token carriers) via plural->
  singular to `section` (`pfun myoc`). Key judgment: re-examined C36/C38/C39's
  exclusion and found the collision was sense-specific — it renamed the three
  TOC-validation names (`validityConfirmation_sections[_v4/_v5]`,
  `prepare_storage_sections`, `map_independent_sections`) but **left the
  `lector.rs` `sections()` accessor**, where singular would collide with the
  grounded `section(role)` method. Re-checked entry/canonical/compare/mood/
  usage/plan/profile/offsets/location/argument/form/definition with family
  sweeps, all rejected with evidence. 11 files, +27/−29. 4.6M student /
  346.4k teacher.
- **C39: PASS, gate 475 -> 471** (commit `d9f51af`, signed off; pre-sign-off
  `c99bb72`). Student chose `range` (4 sole-token names) after ranking every
  ungrounded token by reachable payoff and dropping the un-workable ones on
  evidence: `pack`/`header`/`invert`/`date` (C38 re-swept), `u16`/`pyac` (type/
  project tokens needing a gate exception), `sections` (C36 collision). Swept 17
  family terms (range/span/interval/extent/contiguous/segment/stretch/bracket/
  bounds/scope/domain/position/place/ordinal/series/ordering/rank), rejected 11
  candidates with definitions, and grounded `range` as `continuousInterval` via
  `hkic tri2k` (*continuous-interval*, "a set containing all points between two
  given endpoints") — a clean fit for the half-open codelet-ordinal spans. 7
  names + call sites, 11 files, +45/−24. Textbook application of the folded-in
  lessons. 7.3M student / 479.7k teacher.
- **C38: PASS, gate 478 -> 475** (commit `3a06161`, signed off; pre-sign-off
  `2bdbb37`). Student chose `verify` (3 sole-token names, highest reachable
  payoff with a clean sense fit) and — applying the C37 re-check lesson — re-swept
  the higher-payoff words first: `pack` (all physical senses), `header` (sense
  fragments), `sections` (C36 collision), `invert` (additive vs multiplicative),
  `date` (verb senses), each ruled out with evidence. It then **split `verify`
  across its two code senses**: `validityConfirmation` via `syan hpot` for
  `checks.rs` (confirm a volume's validity) and `parallelExperimentCheck` via
  `tras drot` for the bench (check by comparing against a reference), leaving a
  third sense (`verify_translations`) alone. CLI command strings preserved. 3
  files, +8/−8. 4.8M student / 295.7k teacher.
- **C37: PASS, gate 492 -> 478** (commit `e96b240`, signed off; pre-sign-off
  `8d420cd`). **Largest drop in the loop.** Student chose `codelet` on its own —
  the word C26/C29/C35 set aside because `dict-view.sh codelet` returns no entry
  — and cracked it by sweeping the unit/block/piece/component/compartment
  families to `hcen hsek` (*constituent-unit*, "an individual or group or
  structure or other entity regarded as a structural or functional constituent
  of a whole"). Renamed the token to `constituentUnit` in 33 function names +
  call sites (incl. the GPU worker), 28 files, +149/−124. 14 sole-token names
  fully grounded; 19 multi-token names keep failing on other words. Rejected
  section (C36 collision), computer-message-packet, individual-component,
  undivided-whole, building-block, grammatical-constituent, small-compartment,
  abstract-part with evidence. 10.1M student / 401.0k teacher.
- **C36: PASS, gate 494 -> 492** (commit `8facb42`, signed off; pre-sign-off
  `ea23b4c`). Student chose `toc` on its own — the sole ungrounded token in
  `toc_parser`/`toc_v4_parser`, the two table-of-contents parsers — grounding it
  as `tableOfContents` via `dvis hnok` (*table-of-contents*, "a list of divisions
  (chapters or articles) and the pages on which they start"). Rejected `section`
  on a **collision** ground (a grounded `section(role)` reader already exists at
  `lector.rs`) — a new trap class, folded into the task file. Carried forward
  prior rejections (codelet/pack/header/text) without re-litigating. 6.3M
  student / 235.3k teacher.
- **C35: PASS, gate 497 -> 494** (commit `b479e35`, signed off; pre-sign-off
  `51cabce`). Student chose `validate` on its own — ranked sole-token payoff,
  ruled out `codelet` (no entry at all), `pack` (only *face-pack*,
  *hunting-pack*, *cigarette-pack*, *back-pack*, *therapeutic-wrap-sheet*; B8
  already took the codelet-group sense), and `volume`/`verify`/`text` (render
  traps or C23 leftovers) — grounding it as `validityConfirmation` via
  `syan hpot` (*validity-confirmation*, "make valid or confirm the validity
  of"). 3 sole-token names fully grounded; 8 multi-token names keep failing on
  other tokens. It also caught that the tally's old `validate`→`order` mapping
  (ff2c928) predates the rename pivot and refused it as a candidate source, and
  hand-wrapped the 10 lines the longer token pushed past rustfmt width instead
  of reformatting (both lessons folded into the task file). 5.2M student /
  1.7M teacher (teacher side elevated: reload recovery + full verification).
- **C34: orphaned by a DSH reload, no work lost.** Dispatched xhigh, interrupted
  before it edited anything; tree was clean, so recovery was a plain re-dispatch
  (C35) — unlike C28/C30, where orphans left uncommitted renames to verify-and-land.
- **A/B (effort arms, clean student-selected runs):** high — C31 −2/2.7M
  (1.35M tok per violation), C33 −3/4.0M (1.33M), C36 −2/6.3M (3.15M), C38
  −3/4.8M (1.60M), C40 −3/4.6M (1.53M), C42 −2/5.8M (2.90M), C44 −3/7.3M
  (2.43M), C46 −1/5.5M (5.50M), C48 −2/7.5M (3.75M), C50 −2/10.1M (5.05M), C52 −3/8.8M (2.93M);
  xhigh — C32 −3/3.8M
  (1.27M), C35 −3/5.2M (1.73M), C37 −14/10.1M (0.72M), C39 −4/7.3M (1.83M),
  C41 −4/5.2M (1.30M), C43 −4/7.2M (1.80M), C45 −2/5.5M (2.75M), C47
  −3/5.0M (1.67M), C49 −2/5.6M (2.80M), C51 −2/8.2M (4.10M). Tokens-per-violation is dominated by
  payoff size (the ~2.6M fixed overhead amortized over N cleared names), so it
  measures word choice more than effort arm. Keep alternating; do not over-read.
- **C33: PASS, gate 500 -> 497** (commit `87f0a7e`, signed off). Student chose
  `signature` on its own — 18 names carry it, 3 as the sole ungrounded token —
  grounding it as `signatureMark` via `srim` (*signature-mark*). The codebase
  already uses `signatureMark`, so this completes grounding rather than coining.
  3 sole-token names fully grounded; 15 multi-token names keep failing on other
  tokens. 4.0M student / 266.2k teacher.
- **C32: PASS, gate 503 -> 500** (commit `a3e648d`, signed off). Student chose
  `operation` on its own — the only high-payoff word with a grounded unique
  translation matching the code's sense — renaming the `operation` token in 12
  function names to `ruleSpecifiedDataProcessing` via `tsen hgut`. 3 sole-token
  names cleared; 9 multi-token names keep the compound and fail only on their
  other tokens (C24 shape). 3.8M student / 173.8k teacher.
- **C31: PASS, gate 505 -> 503** (commit `618f88b`, signed off). Student chose
  `sentences` on its own — the highest-leverage clean candidate — renaming
  `DictionaryFileReader::sentences_at`/`_in` to `sentence_at`/`_in` + 4 call
  sites via `su djes` (*sentence*), plural->singular per C26 precedent. First
  clean completed `high`-arm run (2.7M student / 431.2k teacher). Rejected
  section/definition/window/invert with evidence.
- **C30: orphaned landing, gate 511 -> 505** (commit `858425d`, teacher-landed,
  not a completed student run). The first `high`-effort A/B arm was interrupted
  by a DSH restart before it could commit; the tree carried an uncommitted
  `code()` -> `label()` rename of the error-type accessors + call sites, with
  `label` grounded via the Pyac compound `tyec dlut`. Teacher-verified and
  landed.
- **C29: PASS, gate 513 -> 511** (commit `59029a6`, signed off). Student chose
  `spell` on its own — renamed the last two sole-token `spell_words` defs to
  `words_spelling` (interpret.rs, signify_meaning.rs + call sites), completing the
  spell->spelling campaign (runs 5/7/15/16/19/20). It set aside the higher-leverage
  `codelet`/`pack`/`code` and `operation`/`volume`/`date`/`frame`/`root` only after
  `dict-view.sh` + gloss/family sweeps returned no fitting unique translation — the
  CHOICE/DEF discipline working as intended. Relied on `jlin`=spelling,
  `tlat hsac`=words; joined the repo's existing `<noun>_spelling` convention.
  Rename-only. Teacher-verified: build --all-targets clean, vocabulary_naming 12/13
  (only the pre-existing "di" failure).
- **C28: orphaned landing, gate 515 -> 513** (commit `2dd0cb0`, teacher-landed, not
  a completed student run) — the interrupted vocab-ground-29 student's plural->
  singular `sections`->`section` rename, found uncommitted after the reboot and
  landed by the teacher. See the TSV for the full note.
- **Mechanism pivot (user direction, 2026-12-10):** stop re-pointing dictionary
  entries to ground words. The student's job is now to **rename code identifiers
  to the relevant existing unique translation** — query the concept, read the
  candidate unique translations + definitions, pick the one whose definition
  matches the code's sense, rename to it (hyphenated compound → camelCase). No
  dictionary edits, no coinage. If no existing unique translation fits the code's
  sense, report BLOCKED (vocabulary gap → human decision). C19 was the last
  re-point run; its verdict stands on its own merits (clean attested promotion).
- **Discovery tool:** `scripts/dict-view.sh <concept>` prints, per matching
  entry, the Pyac spelling (declaration line), its unique translation, and its
  definition(s) — the filtered view the student picks from. It is a thin
  presentation filter over `pyac-dictionary search-dictionaryEntry`; all
  dictionary logic stays in Rust. (Open option, pending user decision: a
  structured-JSON output mode using the case-marker/verb/mood labels defined in
  `pyash-english-rendering.md`, instead of rendered sentences.)
- **C17 verdict: BLOCKED with evidence** — `legacy` is a genuine vocabulary gap:
  the only entry carrying it is `hlen dlip` (unique *bequest*, "(law) a gift of
  personal property by will"), a render trap for the code's technological
  old-format sense; the inheritance family carries no `legacy` (re-point would
  coin); `previous`/`foregoing` are weak renames; payoff capped at 1 violation.
  No edit, no commit; logged PASS (C15 precedent).
- **C18 verdict: PASS, gate 561 → 560** (commit `266d1ef`, teacher-signed;
  pre-sign-off hash was `1e36882`).
  `file` could not be grounded — the entries attesting it are wrong senses
  (`hfas` file-plane tool, `hlas hfas` indian-file, `prec hfas` file-smooth) and
  re-pointing `kyut hfas` to bare `file` would coin — so the student took the
  rename path: `read_synset_file` → `read_synset_computerFile` via the grounded
  compound `kyut hfas` (*computer-file*, "(computer science) a file maintained in
  computer-readable form"). That was the only one of the nine `file` names whose
  sole ungrounded token was `file`; the other eight carry shard/operation/speech/
  lemma/identical/scored/even.
- **C19 verdict: PASS, gate 560 → 555** (commit `fd6268a`, teacher-signed;
  pre-sign-off `b37942c`). Grounded bare `section` by re-pointing `pfun myoc`'s
  unique translation (`constituent-part` → `section`) — an **attested** promotion
  (the entry already carried `section` + `segment` as plain lexical forms), not a
  coinage; definition "one of several parts or pieces that fit with others to
  constitute a whole object" fits the code's storage/document-section sense; the
  wrong-sense candidate `myoc pfun` ("written or musical") was rejected as a
  render trap. Cleared `read_section`, `section`, `addenda_storage_section` ×3
  (`section_range` / `section_scheduler_probe_codelets` stay blocked by
  `range`/`codelets`). Glyph byte-identity + apportion round trips pass.
- **C20 verdict: PASS, gate 555 → 546** (commit `cfcc4ab`, teacher-signed;
  pre-sign-off `0ff44f9`).
  First run under the rename pivot. The nine `source` names (each carrying
  `source` as its *sole* ungrounded token) renamed to `informationSource` via
  the grounded compound `hpok hsoun` (*information-source*, "a document (or
  organization) from which information is obtained"). The nine span **two
  senses** — entry source-citation (`source`, `lookup_source`,
  `lookup_source_relation`, `source_keys`, `by_source`, `addenda_source`) and
  glyph source text (`is_glyph_source`, `glyph_source_parser`,
  `read_source_parts`) — and the compound fits both: an entry's cited corpus
  document, and the authored `.pya` document a volume is compiled from.
  Teacher-verified: gate 546; pure rename (35 files, 80 insertions / 80
  deletions); dispatch + `"source"`/`"source-entries"` CLI strings preserved;
  suite clean but for the pre-existing "di" failure; the
  `is_glyph_informationSource` unused-import warning is pre-existing (present
  at `be92762`), not introduced. **The teacher's pre-dispatch call was BLOCKED
  — wrong.** The student's per-name fit check found the compound fit the
  teacher's bare-word search missed; see the C20 lessons below.
- **C21 verdict: PASS, CONFOUNDED, gate 546 → 543** (commit `0bcf68b`, teacher-signed). Teacher-dictated `number` — a pre-autonomy dispatch, **excluded from the A/B word-choice comparison**. `number` → `numericalQuantity` via `tyus hnuc` (*numerical-quantity*, "a quantity expressed as a number"). Teacher pre-called BLOCKED — wrong again; the student found the fit. 6.1M student / 3.8M teacher.
- **C22 verdict: PASS, gate 543 → 537** (commit `ecfe24b`, teacher-signed). **First student-selected run** (post-autonomy-correction; A/B-countable). The student chose `signature` itself, re-ran `dict-view.sh` on `codelet`, `numeric`, `text`, `pack`, `code`, `sequence`, `operation`, `frame` (none ruled out unverified), rejected `nyak srim` (*operation-signature*) as a render trap, and renamed the six sole-token `signature` names to `signatureMark` via `srim` (*signature-mark*, "the parameter types of a method"). Validates the autonomy correction. 4.0M student / 1.2M teacher.
- **C23 verdict: PASS, gate 537 → 533** (commit `9cc09b2`, teacher-signed). Student chose `text` and renamed the four fitting sole-token names to `textualMatter` via `hwus tlat` (*textual-matter*, "the words of something written"); left `text_parser` / `encode_text_sentence` / `decode_and_implement_the_text_vector_literal` under the render-trap rule (variant label / serialized data, not written content). **The student located *textual-matter* by gloss/family search — the teacher's literal-term `dict-view.sh text` sweep had missed it** (its glosses hold no bare `text`), correcting the gap list below. 6.3M student / 336.5k teacher.
- **C24 verdict: PASS, gate 533 → 525** (commit `127c3f4`, teacher-signed). Student chose `numeric` and renamed 17 names to `numericalQuantity` via `tyus hnuc` (*numerical-quantity*); the 8 sole-token names cleared, 9 remain blocked on their other tokens. **Oracle check:** the entry carries both the nominal definition C21 used for `number` and the adjectival definition ("of or denoted by an integer") C24 used for `numeric` — one entry, two attested senses, not a stretch. Student hit the rustfmt submodule-recursion trap and restored the 31 unrelated files before committing; 0 `kwon/` edits. 5.4M student / 388k teacher.
- **C25 verdict: PASS, gate 525 → 522** (commit `f069677`, teacher-signed). Student chose `search` and renamed 4 identifiers to `locateAttempt` via `tsoc fret` (*locate-attempt*, "try to locate or discover, or try to establish the existence of"); the 3 sole-token names cleared. **CLI contract preserved:** user-facing command strings (`search-dictionaryEntry`, `definition-search`) unchanged, with the dispatch arm mapping them to the renamed functions. The rename aligned the identifiers with the `tsoc fret` citation the doc comments already carried — fixing a pre-existing search-vs-locate-attempt mismatch rather than creating one. 5.2M student / 592.7k teacher.
- **C26 verdict: PASS, gate 522 → 519** (commit `dc2dc76`, teacher-signed). Student chose `synsets` and renamed 3 names to `synset` via `mr6t ksus` (*synset*, "a set of one or more synonyms"). **Novel move — plural → singular:** the gate matches complete unique translations exactly, so the plural `synsets` was ungrounded while the singular `synset` is grounded (already used by passing names `bare_synset_id`, `synset`, `synset_count`, `read_synset_computerFile` — teacher-verified). Student rejected `codelet` (no entry), `pack`/`code`/`u16`/`sequence`/`section`/`volume`/`range`/`date`/`verify`/`operation`/`offsets`/`header` with evidence. 3 files, 0 `kwon/` edits. 2.6M student / 426.8k teacher.
- **C27 verdict: PASS, gate 519 → 515** (commit `a6f1600`, teacher-signed). Student chose `sequence` and renamed 4 names to `linearSequence` via `hkom jrac` (*linear-sequence*, "a linear sequence (as of characters, words, proteins, etc.)"). **Key discovery — gloss search beat the surface:** C26 had ruled `sequence` out on the *chronological-sequence*/*logical-sequence* senses, but those came from a literal `sequence` surface search. This student went past the surface and found *linear-sequence* by gloss search. Teacher-verified: `dict-view.sh sequence` returns only chronological/logical/melodic and does **not** return `hkom jrac`, because that entry's lexical surface is `string` — the third literal-surface blind spot after C23's *textual-matter*. Tooling note: the `grounding` CLI flags `add_linearSequence` (it checks the stop word `add`), but the naming gate skips `add` (STOP_WORDS, naming_gate.rs:97) and accepts it — the gate is the metric. 5 files, 0 `kwon/` edits. 3.8M student / 1.2M teacher.
- **Dispatch selection is now by reachable payoff, not site count.** Reachable
  payoff = the names where the word is the *sole* ungrounded token — the
  violations that actually clear if the word is grounded or renamed away.
  Recomputed at gate 560 from the gate output (`— ungrounded words:` lines;
  full ranking in `/tmp/gate-violations-c18.txt`):
  - **Worked via rename (C20):** `source` 9 — renamed to `informationSource`
    (grounded compound `hpok hsoun`). The C15 "genuine gap" label meant *no bare
    re-point candidate*; a grounded hyphenated compound can still fit the sense,
    so re-check any "gap" under the rename path before writing it off.
  - **Verified gaps — `dict-view.sh` returns no entry at all:** `codelet` 8,
    `numeric` 8, `offsets` 3. Checked 2026-12-10; these are the only words on
    the old "genuine gaps" list that genuinely carry no entry.
  - **Wrongly labelled gaps — they DO carry entries (checked 2026-12-10):**
    `signature` 6 (*signature-mark*, "the parameter types of a method";
    *operation-signature*), `text` 7 (**textual-matter** `hwus tlat` — the C23
    fit, found by gloss search the literal-term sweep missed; also *school-text*,
    *Bible-passage*, `text_`),
    `sequence` 4 (*chronological-sequence*, *logical-sequence*), `operation` 3
    (*mathematical-operation*, *functioning*), `frame` 3 (*normative-frame*,
    *stylistic-formulation*), `legacy` (*bequest*). Every one was written off on
    surface resemblance with no lookup performed.
    **Rule: never call a word ungrounded without running `dict-view.sh` on it.**
    **And a literal-term view can still miss compounds whose glosses do not
    contain the term** — C23 found *textual-matter* for `text` only by searching
    the gloss/family, not the surface. Search families, not just the token.
  - **Rejected/explored, path-1 dead:** `pack` 7 (C7: no path-1 candidate; the
    survivors are byte-packers — rename path doubtful), `code` 6 (C8), `header`
    3 (B9 render trap), `sections`/`number`/`volume`/`date` 3, `verify`/`string`/
    `location`/`search` 3 (C9/C11), `canonical` 2, `validate` 2, `write` 2,
    `profile` 2, `range` 2, `root` 2, and the rest of the C11 would-clear=2
    list (each 2). **Correction:** "path-1 dead" is not the same as "ungrounded"
    — `code` carries *code-system* and *set-of-rules*, `pack` carries
    *cigarette-pack* and *hunting-pack*, so both have rename candidates despite
    the old label.
  - **Gate-vocabulary issues, not vocabulary gaps:** `u16` 5, `float` 3,
    `uint32` 2, `f32` 2 (type tokens), `pyac` 4 (project name) — these need a
    gate exception or a dictionary decision, not grounding.
  - **Worked:** `section` 5 (C19, grounded) — the last big untried word is done.
  - **Reachable=1 tail** (each clears exactly one name): `type`
    (`addenda_argument_type`), `find` (`find_next_note`), `fix`
    (`fix_grammar_unique`), `shard` (`shard_prefix`), `window`, `seek`, `compare`
    (`compare_lookup`). Small wins, not campaigns; dispatch after `section`.
- **Endgame note (revised 2026-12-10 — the "near the floor" claim is WITHDRAWN):**
  path-1 *re-point* grounding is saturated for common words, but the rename path
  (grounded compounds) reopens words the re-point search called gaps — C20
  renamed all nine `source` names via *information-source*. I had gone further
  and claimed the remainder was project-specific terms plus gate vocabulary
  needing human decisions. That was wrong. A dictionary sweep found entries for
  `signature`, `text`, `sequence`, `operation`, `frame`, `code`, `pack`, and
  `legacy`. Only `codelet`, `numeric`, and `offsets` genuinely carry no entry.
  The loop is **not** near its automated floor; the "gap" list was an artifact of
  never looking the words up.
- The loop has moved past single-function renames. It is now (a) vocabulary
  grounding via C-series **closest-candidate searches** and (b) dictionary-tool
  repair. The run log is `records/auto-rename.tsv` (committed). Read
  "Vocabulary discovery" below before dispatching any grounding run.

Recent measured runs (see TSV for the log):

| run | level | dur | calls | tokens | rename | gate |
|---:|---|---:|---:|---:|---|---:|
| 1 | xhigh | 5.7 min | ~35 | 1.4M | `choose_unique_translation->opt_unique_translation` | 625->624 |
| 2 | high | 11.1 min | ~25 | 3.9M | `spell_key->key_spelling` | 624->623 |
| 3 | xhigh | 11.5 min | ~45 | 2.3M | `char_at->letter_at` | 623->622 |
| 4 | high | 5.1 min | ~20 | 1.0M | `key_to_string->key_spelling` | 622->621 |
| 5 | xhigh | 8.4 min | ~48 | 2.8M | `spell_sentence->sentence_spelling` | 621->620 |
| 6 | high | 7.6 min | ~28 | 0.9M | `lookup_forms->lookup_spelling` | 620->619 |

Averages (n=3 each): xhigh 8.5 min / 2.17M tok; high 7.9 min / 1.93M tok. No
meaningful separation yet (variance dominated by target difficulty). Both
complete reliably; `off` loops (do not use).

## Human vocabulary guidance (2026-12-12, user)

Direct vocabulary guidance from the user on blocked words. Recorded verbatim;
execution status noted per word.

- **pack** — user needs a flow chart of the pack flow (what other functions
  exist, where pack sits, what each does). Asked whether the docs produce flow
  charts (Petri-net style). **Answer: no** — docs are all prose; no
  flowchart/Petri/mermaid infrastructure. Offered: trace the pack call chain in
  prose, or produce a diagram. Not yet a vocab decision.
- **programlet** — user: "programlet I guess that's a ceremony, though we could
  make hrom sric a program ceremony to make a compound more specific."
  Verified: `hrom`/`sric` exist only inside compounds — `bren hrom` =
  complicated-procedure, `braf sric` = tonsure/hair-care. **Flagged to user**:
  the verified senses (procedure, hair-care) do not obviously combine into
  "program ceremony" — asked the user to confirm the intended compound sense
  before any coinage.
- **compare/order** — user suggested `ordinal` / "ordinal sort". Verified:
  `su ryuh` = "ordinal_" (math: "Indicating position in a sequence"),
  `su rwuc` = "taxonomic-ordinal", `su rwuc hnuc` = "no." (ordinal number,
  WordNet n:13618523-n). "ordinal sort" itself is not in the dictionary; the
  ordinal senses are available for a compare/order rename. Recorded.
- **waves/dispatch** — user wants a vocab student to make the logical compounds
  `hzat hzak` (tide-shake) and `hzat hfat` (tide-sent):
  - `hzat hzak` carries the definition *"shaken into waves or undulations as by
    wind"* — currently the 2nd of three definitions in `hzat hqan`
    (hz.pya:2391; user's volume-form citation: `byah text "en" ob text
    "shaken into waves or undulations as by wind" index num 2 be definition ya`).
  - `hzat hfat` = wave dispatch ("dispatch is a type of send"); needs a
    Wiktionary definition to ground it.
  - Verified: `hzat` = tide/wave-family atom (hz.pya:2313); `hzak`/`hfat` are
    existing compound components; `hzat hqan` = aegir/tidal bore.
  - **Dispatched** as the vocab student's task — additive by default (do not
    remove the definition from `hzat hqan` without human confirmation).
- **byah "language" -> "lang"** — separate pending decision (see Current
  state); unchanged by this guidance.

- **Citation rule change (2026-12-12, user): research papers (with a DOI) are
  now citable for compounds.** A DOI is its own kind of reference; prefer papers
  obtainable from sci-hub.tw. This expands the citable source set beyond
  `wordnet`/`sumo`/`wiktionary`/`cow`/`pyash-curated` — `kwon/SOURCES.md` will
  need a dataset row for DOI-based references, flagged for a docs pass. The
  source-link structure (`dataset`/`release`/`identifier`/`relation`) has no
  restricted enum, so a DOI dataset string can be stored.

## How to run the loop (teacher procedure)

Deploy via the **queue**, not subagent dispatch or a raw shell loop. The teacher
writes fully-specified task files into the queue's `input/` directory
(`/home/htaf/pyac/world/holding/pyac/input/`); the user's infrastructure (deepseek)
claims tasks `input/` → `runtime/` and runs the students on them. The teacher does
**not** dispatch subagents to run tasks and does **not** decide which students read
the queue — that is the user's domain, not the teacher's concern. Model provenance
is irrelevant: deepseek or Qwen4 students — what matters is the work gets done and
is verified. The raw `scripts/strata-rename-loop.sh` stays as reference only.

Per run:

1. **Preflight (clean tree, model up).**
   - `git status --porcelain` (know what is dirty; only the TSV/script should be untracked).
   - `curl -sf http://127.0.0.1:8081/v1/models | ...` confirms strata loaded.
   - `export PATH="$HOME/.cargo/bin:$PATH"` for cargo.
   - Baseline gate: `cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep -oE 'found [0-9]+ violations' | tail -1`.

2. **Refresh the task file, then stock the queue.** Refresh first per "Recursive
   self-improvement" below. Stock from the canonical template at the queue root,
   `task-template-vocab-rename.md` (NOT from a completed `produce/success` record —
   copying a record leaks its result section and its stale numbers into the next
   student's task). Restock procedure:
   `cp task-template-vocab-rename.md input/$(date +%Y%m%d-%H%M%S)-vocab-rename-NNN.md`
   then `sed` the task id + `queued at` header only. The template already carries
   the git-hygiene rule and the measured known-failure citation; when a lesson
   lands, edit the TEMPLATE (and the duty file), not just one queued file. The
   user's executor claims and runs it. Keep 1–2 tasks buffered. Do **not** dispatch
   subagents — execution (which student reads the queue, what model/reasoning it
   uses) is the user's domain, not the teacher's concern.
   **The executor can claim a file within seconds of it landing in `input/`** —
   stock fully-sanitised files in one step; never leave a half-written task in
   `input/`. (019/020 once shipped with 018's result intact; caught and stripped
   in `runtime/`, but only after the claim.)

3. **Wait for the student commit to land — do not poll a subagent.** There is no
   subagent to poll; the executor runs via the queue. Watch for: a new commit in
   `git log --oneline`, an artifact appearing in `artifacts/task/`, and the record
   moving `runtime/` → `produce/success|fail`. Check `git status` + the queue dirs
   between heartbeats. Do not duplicate the executor's work.

4. **Verify (teacher is the oracle, not the model).**
   - `git log --oneline -2` / `git show --stat` — exactly the intended rename commit?
   - `git status --porcelain` — clean? (run 3 left a dirty tree but the commit
     existed; confirm the diff is the same rename before taking any action.)
   - gate: `cargo test --release -q --test naming_gate -- --ignored ...` must be
     strictly lower than baseline.
   - build: `cargo build --release --all-targets` (when in doubt / before
     declaring success).
   - confirm commit message carries DOES/DEF/FIT and the student trailers.

5. **On failure / no-gain / dirty-broken:**
   - if dirty but build passes and gate improved and diff is only the rename:
     commit it yourself only if needed (prefer student commits); record what happened.
   - if build broken or gate not improved: `git reset --hard <pre-run-head>`
     (tracked files). Do NOT discard unrelated untracked work.
   - log status FAIL/DIRTY-RESET/BUILD-RESET/NOGAIN-RESET.

6. **Log** one TSV row to `software-documentation/notes/strata/records/auto-rename.tsv`:
   `ts  level  run  before  after  status  commit  note`.

7. **Stop condition:** 3 consecutive non-improving runs, or gate == 0, or human
   asks to stop. Otherwise stock the next task into `input/`.

## Recursive self-improvement — the teacher's core job

The teacher's job is not only to dispatch and verify; it is to **learn how to
teach better**. Every dispatch is an experiment and the loop must close:
dispatch → measure → learn → re-teach. Two practices are mandatory.

1. **Refresh the task file before every dispatch.** Before sending a student,
   re-read the task file and the last run's report and commit. If the last run hit
   a trap, burned a redundant check, or misread a rule, edit the task file so the
   next student does not repeat it. The task file is a living teaching artifact,
   not a fixed prompt — never hand a student a prompt you already know is stale.

2. **Keep A/B analysis running.** Never dispatch without a comparison in mind.
   Vary one thing at a time — reasoning effort (`high` vs `xhigh`), a task-file
   variant (a teaching present vs absent), or the grounding path — and record the
   outcome in the run log: gate delta, tokens, retries, and any mistake. Across
   runs this shows which teaching actually lowers the gate per token. The TSV is
   the scoreboard; the reasoning-effort averages above are the first data points.

Fold each lesson back into the task file and this handoff in the same breath as
the sign-off (the docs-current rule below). A teacher that does not update its
teaching is not improving; it is only spending tokens.

## Student task requirements (must hold)

- One function per run, one commit.
- Rename = definition + every call site + build passes. No missed sites.
- Check a candidate with `refine-name`/`grounding`; ONE check per candidate.
- Grounded AND definition matches what the function does (the "render" trap:
  legal but wrong concept is a failure). If no fit after 5 candidates, report
  FAILED — do not guess.
- Commit message must include `DOES:`, `DEF:`, `FIT:` and `Naming gate: before -> after`.
- Student trailers: `Co-authored-by: <student model id>` and `harness: deepseek 0.2.2-rc.5`. The hook appends `tokens-used:` with the student's own tokens. The student does **not** write `Signed-off-by:` — that line belongs to the teacher.
- **No stale premises in task files.** Never state "the suite is green" or carry a
  known-failure list forward without measuring it at restock time and citing the
  measuring commit + timestamp (e.g. "known failure `cited_concept_senses` ["di"],
  measured at `765ce624` 2026-12-14 03:00, reproduced unchanged"). A task file that
  asserts a green suite when a known failure exists re-creates the
  dict-repoints-007 stale-premise failure: the student burns time chasing a
  phantom, or trusts a false baseline. Measure, cite, timestamp — or say
  "measure your own baseline".

## Vocabulary discovery — start from what the dictionary knows

Do not guess a word. First ask what the dictionary already carries for the
concept. The discovery move (this repo has no `pyac dict from en`; the wrapper
below is the equivalent, a thin filter over the normative Rust tooling):

    scripts/dict-view.sh <concept>

This prints, per matching entry, the Pyac spelling (declaration line), its
unique translation, and its definition(s) — so you can see which senses are
actually grounded and what they mean. Read the definitions, not the surfaces: a
word that surfaces is not necessarily grounded, and a grounded word may mean
something else (the render trap).

Worked example: searching `search` shows the entry `byah` already carries the
unique translation `lookup` — "an operation that determines whether one or more of
a set of items has a specified property." That is a grounded synonym for the
search sense, while bare `search` is ungrounded (it only appears inside longer
compounds). Finding this before naming avoids a wasted dispatch.

Verify any candidate with `grounding` (the gate's own criterion) before using it.
`search-dictionaryEntry` finds entries by English gloss; `lookup-entry` resolves a
Pyac spelling to its full entry.

Two rules C17 taught the hard way:

- **Re-pointing only promotes an already-attested translation** into the unique
  slot. If no entry carries the target word as a translation, re-pointing one of
  its sense-neighbours would *coin* an assignment — forbidden. The word must
  already appear as a lexical form/translation of the entry you re-point
  (C17: the inheritance family `hcic hfat`/`hsun vret`/`ryas vret`/`cris twam`
  carries no `legacy`, so none could be re-pointed to it).
- **Read the run log before dispatching, and tell the student what is known.**
  `records/auto-rename.tsv` records earlier rejections (C6 rejected `legacy`
  without detail; C17 confirmed the block with evidence). A prior bulk rejection
  is not binding — a focused run may find what the bulk pass missed — but the
  student should get that context up front instead of re-deriving precedent
  mid-run.

C18 added two more:

- **Compute reachable payoff before choosing the word.** A name clears only when
  *every* `_`-separated part is grounded, so working word W clears only the
  names where W is the *sole* ungrounded token. Site counts mislead: `file` had
  9 names but 1 reachable; `legacy` had 10 and 1. Rank candidates by reachable
  payoff, recomputed each run from the gate's `— ungrounded words:` lines.
- **A grounded compound is a legitimate rename target.** When the bare word
  cannot be grounded, a hyphenated compound that fits the sense works: C18
  renamed to `computerFile` (`kyut hfas`, *computer-file*). The gate accepts one
  grounded part — but the compound's definition must match the function's sense
  (the render trap applies to compounds too).

C19 added the pivot that supersedes the re-point path:

- **C19 was the last re-point.** It grounded `section` by promoting `pfun myoc`'s
  already-attested `section` translation into the unique slot — clean (attested,
  sense-fit, wrong-sense `myoc pfun` rejected as a render trap), gate 560→555.
- **Mechanism pivot (user direction):** stop re-pointing dictionary entries. From
  C20 on, a student **renames code identifiers to the relevant existing unique
  translation**: query the concept → read the candidate unique translations +
  definitions → pick the one whose definition matches the code's sense → rename to
  it (hyphenated compound → camelCase). No dictionary edits, no coinage. If no
  existing unique translation fits the code's sense, report BLOCKED (vocabulary
  gap → human decision). The re-point rules above are kept as context for reading
  the run log, not as a path to use.
- **The discovery view is the student's primary tool.** `scripts/dict-view.sh
  <concept>` shows each matching entry's spelling, unique translation, and
  definitions. Pick the rename target by definition (sense), never by surface
  similarity.

C20 added the first rename-pivot verdict — and a correction to the gap list:

- **The rename path reaches words the re-point path called gaps.** C20 renamed
  all nine `source` names to the grounded compound `informationSource`
  (*information-source*), gate 555→546. The C15 "genuine gap" label meant "no
  *bare* re-point candidate" — but a grounded hyphenated compound can fit the
  sense where the bare word cannot. Before writing a word off as a gap, check
  whether a compound's definition fits (same render-trap discipline).
- **Do not pre-judge BLOCKED.** The teacher's pre-dispatch read was "source is a
  gap, expect BLOCKED"; the student's per-name fit check found that
  *information-source* legitimately covers both senses the nine names use (entry
  citation *and* glyph source text), which the teacher's surface-level search
  missed. Give the student the word + the discovery tool + the render-trap rule
  and let the rigorous fit check decide — the teacher's pessimism is not evidence.
- **A word whose names span multiple senses needs the senses spelled out.** The
  nine `source` names split into entry-citation and glyph-source-text; the task
  file was refreshed with that split before dispatch so the student could pin
  each name's sense. Describe the senses (fix the misread) but never pre-answer
  the fit.
- **Focused rename shape beats rustfmt churn.** The student kept C18's
  focused-rename shape rather than reformatting: rustfmt on the edited files
  recurred into submodules and produced ~900 lines of unrelated drift (the repo
  already carries 161 >100-char lines at HEAD). Consistent with ORIENTATION trap
  #4 — do not reformat the tree to satisfy a rename.

Correction added 2026-12-10 (after the `signature` miss):

- **Never assert a word is ungrounded without running `dict-view.sh` on it.** The
  teacher labelled words "project-specific" or "genuine gaps" from surface
  resemblance — `signature`, `text`, `sequence`, `operation`, `frame`, `code`,
  `pack`, `legacy` — and one dictionary sweep found entries for every one except
  `codelet`, `numeric`, and `offsets`. The "near the floor" endgame claim was
  built on those unchecked labels and is withdrawn. Groundability is a fact to
  look up, not a judgment to make.

## Teacher sign-off (the teacher adds this when verifying a student commit)

- `Signed-off-by: <teacher model id>` — the supervising session signs off on the work.
- `teacher-tokens: <teacher tokens>` — the supervising session's token cost, so the teacher:student split is readable from git history.
- The teacher adds these two trailers by amending the student's commit (`scripts/teacher-signoff.sh`). A commit made with no teacher carries only `Co-authored-by:`.
- **Docs-current rule:** before signing off any commit, this handoff must reflect
  current teaching best practice. If practice has moved — a new grounding path, a
  new trap, a changed procedure — update this file in the same breath. A stale
  handoff is a defect, not a footnote. This covers the teacher's teaching layer
  only; the regular API documentation (AGENTS.md, README, skills/) is the
  student's responsibility.
- **Sign off a run only after its record reaches `produce/success/`, and when no
  other student is mid-flight on the same tree.** `scripts/teacher-signoff.sh`
  amends the student's commit; doing that while another student works shifts HEAD
  under them and confuses them — this caused the messy amend+reset churn around
  `4f1b82c`, where a student amended the teacher's log commit then reset it away,
  orphaning it. If you must sign off mid-flight, expect history churn and re-check.
- **Clean git up BETWEEN deployments.** Before stocking the next task, check
  `git status` + `git log`: if a student left a mess (stray/orphaned/rewritten
  commits, dirty unrelated files), clean it first — recover orphaned commits,
  revert bad ones, stage only your own files. A tangled tree confuses the next
  student and risks sweeping their work. The teacher owns repo cleanliness.

## Known risks / rules

- **Do not use `git add -A` while a student may be working** — it can sweep
  half-finished edits (this broke the build twice earlier). Stage specific files.
- **Sequence-guard recovery is broken** in this DSH build (detects loops but
  recovery errors). Break loops by messaging the student / killing the run.
- **Do not invent vocabulary.** `parse/codelet/numeric/...` families often lack a
  grounded concept; the task tells the student to skip/report. A grounded-but-wrong
  word is worse than an ungrounded one.
- **`cargo` is not on PATH** by default: `export PATH="$HOME/.cargo/bin:$PATH"`.
- **Measure the gate baseline once per run**, at the start; re-run it only after
  an edit. C17 re-measured the unchanged baseline three times and burned minutes.
- **Never** revert `13dbc2c`. Never discard uncommitted user work.
- Rust is normative; rename rule: `_` separates words, a hyphenated gloss inside
  a word becomes one camelCase part (`dictionary-entry` -> `dictionaryEntry`).
- Before committing substantive code changes, run the six gates from
  `software-documentation/notes/ORIENTATION.md` as applicable (suite with real volume, glyph->volume
  byte identity, volume->glyph apportion, `cargo build --release --all-targets`,
  `git diff --check`, rustfmt on edited files only — never `cargo fmt --all --check`).

## Quick resume checklist

1. `git status --porcelain && git log --oneline -3`
2. `export PATH="$HOME/.cargo/bin:$PATH" && cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep -oE 'found [0-9]+ violations' | tail -1`
3. `tail software-documentation/notes/strata/records/auto-rename.tsv`
4. `get_goal` / `update_goal ... resume` if disarmed.
5. confirm strata up (`curl http://127.0.0.1:8081/v1/models`); warm via Housekeeper if not.
6. dispatch next alternating run (xhigh/high) per procedure above.
