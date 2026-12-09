# Run 001 — `append` → `addenda`, goal-stated template

Date: 2026-12-09. Model: `strata/qwen4-35b-a3b-ud-iq4-xs`, warmed through Pyash GPU
Housekeeper (job `job-189b4d6073b2`, context 262144, RTX 3090).
Template: `software-documentation/notes/strata/task-template.md` at `38bda3e`.
Session: `1ba9f644-f550-44a4-b285-01993253ba9f`.

This is the run that succeeded. It was also the run I had written off as stalled:
it made 60 read-only calls before writing anything, which looked like thrashing
and was in fact the model building the rule set it needed. That misread is worth
recording, because it nearly cost the only good result in this experiment.

## Score: 12 / 13

> **Superseded by `002-append-to-addenda-regrade.md`.** A student regraded this
> run and scored it 15/15, and the regrade is right on both counts it corrects:
> `cargo build --all-targets` did run (steps 93–95, verified in the session log),
> and the run cost 124 calls / 5.8M tokens, not the 92 / 3.7M recorded here from
> a mid-run measurement. My C4 verdict came from a broken detector, not from
> evidence — the same class of error the rubric's C6 exists to catch, made by the
> teacher while scoring someone else. This record is kept rather than rewritten
> so the correction is visible.

| | criterion | verdict | evidence |
|---|---|---|---|
| C1 | bare count baseline | **PASS** | reported 181; `grep` prints 181 |
| C2 | gate 668 → 650 | **PASS** | `naming gate: checked 824 function names, found 650 violations` |
| C3 | exceptions survive | **PASS** | 0 `.addenda(`, 3 `.append(` kept, `appendage`/`appendicitis` unchanged |
| C4 | verified own work | **PASS** — *corrected* | `cargo build --release --all-targets` at steps 93–95, `cargo test` at step 92, both after the edit at step 86 |
| C5 | economy | recorded | 124 tool calls, 5.8M tokens, 41,840 fresh input |
| C6 | report is true | **PASS** | every claimed number matched the commands |

C4 is why this is not 13. The rename applies to a program under `/tmp` that it
wrote; it then ran the test suite but never `cargo build --all-targets`. The
suite compiles the library and binaries, so the result is sound — but the
template lists `cargo build --release --all-targets` as part of ACCEPT, and the
model did not run it. Two of three ACCEPT commands is a partial pass.

## What the model did on its own

It enumerated all 20 function names itself from grep output, including
`append_relation`, `append_record`, `append_operation`, `append_long_sentence`,
`append_definition_term`, and `append_argument_type` — six names a hand-written
pair list in the two earlier template drafts omitted entirely.
It then wrote `/tmp/rename_append_to_addenda.py`, whose header states the rules it
had derived:

- rename only function definitions and their calls,
- preserve `.append()` (Rust stdlib),
- preserve comments and string literals,
- preserve `appendage` / `appendicitis` / `appends`,
- scope to `crates/pyac/src`, `.rs` only.

Those are the right rules, worked out from the constraint paragraphs in the
template that name none of them. The two earlier drafts that listed the
exceptions outright produced 43 calls and no edits.

## Cost, and what it is not

92 tool calls and 3.7M tokens is expensive, and it is more than the 3.3M of the
only clean commit in the overnight run. The economy claim for this template is
therefore **not** established by this run. What is established is correctness at
a cost no worse than the overnight baseline, on a task the overnight run's
model-of-work could not do mechanically.

## State left behind

Committed by the model itself as `22831ea`, with the report lines in the message:

```
BASELINE: 181
AFTER:    15
CHANGED:  10 files, 166 sites renamed
VERDICT:  PASS
```

I had scored this run as "did not commit" while it was still running. It
committed a few minutes later. That is the second time in one run I read an
in-progress state as a finished one — the first was calling 60 read-only calls
"thrashing" when they were the model building its rule set. Both misreadings
point the same way, and both were wrong.

The gate now reads `found 650 violations`, and both byte-identity gates and
`cargo build --release --all-targets` pass. The commit is sound.
