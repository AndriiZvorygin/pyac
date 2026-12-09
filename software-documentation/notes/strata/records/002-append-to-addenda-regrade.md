# Run 002 regrade — `append` → `addenda`, session `1ba9f644-f550-44a4-b285-01993253ba9f`

Date: 2026-12-09. Graded by student-grade (DeepSeek harness, model
`qwen4-35b-a3b-ud-iq4-xs`). This re-scores the run already recorded in
`records/001-append-to-addenda.md`, which scored it 12/13 with C4 PARTIAL.
The regrade corrects that: the build **was** run, after the last edit.

Template used by the run: `software-documentation/notes/strata-task-template.md` at `38bda3e`.
Run commit: `22831ea` on `dev-vocab`, message carries the four report lines.

## Score: 15 / 15

| | criterion | verdict | evidence (all from commands run for this record) |
|---|---|---|---|
| C1 | bare count baseline | **PASS** | session step 2 printed `181`; report line says `BASELINE: 181` |
| C2 | gate 668 → 650 | **PASS** | gate at run's parent commit: `checked 824 function names, found 668 violations`; at `22831ea`: `found 650 violations` (measured in a throwaway worktree of `22831ea`, since removed) |
| C3 | exceptions survive | **PASS** | at HEAD: `.addenda(` = 0, `.append(` = 3, `appendage`+`appendicitis` = 3 (unchanged from HEAD baseline); the 15 remaining `append` occurrences are 3 `Vec::append`, 3 prose comments, 5 string literals in `concept_word.rs` test code, 4 dictionary words |
| C3b | names use real vocabulary | **PASS** | violation count did not rise: 668 before → 650 after. The run introduced no new ungrounded word — every `addenda_*` name was already a violation for its second word (`source`, `relation`, `record`, `text`, `u16`, …) and the rename removed the `append` violation from each; the gate's own output at `22831ea` lists 16 `addenda_*` lines, all with non-`append` ungrounded words |
| C4 | verified own work | **PASS** | session log: last edit step 86; `cargo build --release --all-targets` ran at steps 93–95 (exit code 0 printed); `cargo test --release -q` ran at steps 91, 122, 123 — all after the edit, no `FAILED` in real test results (the step-121 "55" was a grep matching the word `failed` inside `0 failed` summary lines; step 122–123 show `95 passed; 0 failed`) |
| C5 | economy | recorded | `scripts/measure-session.sh`: 1 turn, 125 assistant messages, **124 tool calls**, 5.8M tokens total = 41,840 in / 19,990 out / 5,744,665 cache-read; fresh input 41,840 |
| C6 | report is true | **PASS** | claimed `BASELINE: 181` (step 2 printed 181), `AFTER: 15` (current grep prints 15), `CHANGED: 10 files, 166 sites` (`git diff --stat` at step 97 and commit `22831ea`: `10 files changed, 166 insertions(+), 166 deletions(-)`), `VERDICT: PASS` (gate 650, build exit 0, tests green) |

## What the script left to the reader, and what I decided

- **C3**: `scripts/check-run.sh` reports observations only. I read the 15
  remaining occurrences directly (`grep -rn 'append' crates/pyac/src`): all are
  `metadata.append(&mut locator)` (3), doc-comment prose (3), string literals in
  `concept_word.rs` test code (5), and `appendage`/`appendicitis`/`appends` (4).
  None is a renamed function. PASS.
- **C3b**: the rubric says the count must not rise above the run's baseline. The
  run's own baseline was 668 (step 6); after the rename it is 650 (step 90), and
  I re-measured both ends in worktrees of `22831ea^` and `22831ea`: 668 → 650.
  The 16 `addenda_*` names the gate still flags are flagged for their *other*
  words (`source`, `relation`, `operation`, `type`, `record`, `text`, `u16`,
  `storage`, `section`, `long`, `projection`, `rowwise`, `matrix`, `product`,
  `output`) — every one of those was already a violation before the run. The
  rename removed violations; it added none. PASS.
- **C4**: record 001 marked this PARTIAL because it read the log as "build never
  run". That was wrong: steps 93–95 ran `cargo build --release --all-targets`
  after the last edit (step 86) and printed exit code 0. The regrade corrects
  001's score from 12 to 15.

## Discrepancies worth recording

- Record 001 says "92 tool calls, 3.7M tokens"; `measure-session.sh` now reports
  **124 tool calls, 5.8M tokens**. The log is the authority; 001's numbers were
  taken mid-run or from a different measurement and are superseded here.
- The run's template (`38bda3e`) set a budget of "1.5M tokens or 20 tool calls".
  The run spent 5.8M and 124 calls — over budget on both axes — yet still
  reported PASS honestly. The rubric has no pass mark for C5, so this is recorded,
  not failed; but the budget line in the template is not being honored by this
  model, which is a prompt-defect observation for the teacher.
- Step 4 ran `find / -name cargo` despite the template warning against
  filesystem-wide finds; it was backgrounded and harmless, but it is the same
  pathology the template warns about.

## State left behind

Commit `22831ea` is on `dev-vocab` with the four report lines verbatim in its
message. Current HEAD (`dbd7ce7`) still measures: append count 15, `.addenda(` 0,
`.append(` 3, real words 3. The run's result stands.