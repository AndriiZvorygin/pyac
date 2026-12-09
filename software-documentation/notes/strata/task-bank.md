# Task bank

Tasks ready to hand to a student. Each is goal-shaped, has a measured accept
predicate, and needs no vocabulary decision from the teacher — the word to use is
either given or already grounded.

Ordered by value per token: the first item removes teacher work on every run that
follows, so it pays for itself.

> **Status: attempted, failed, withdrawn as written.**
>
> **Correction (from the human, who instrumented it).** Two different guards are
> loaded: `sequence-guard` (`@local/dsh-sequence-guard`, the one that acts on
> repeats) and `loop-guard` (`@mrweicodes/dsh-loop-guard`). The notices observed
> in the student's log came from `sequence-guard` firing correctly.
>
> What does not work is its *recovery*. The restart's summarizer calls
> `subagents.startActivation` with the guard's own agent object, and the subagent
> service refuses it:
>
> ```
> [sequence-guard] summarizer strata/qwen4-35b-a3b-ud-iq4-xs failed
>   (subagent tree access requires the exact live caller); using the built-in summary
> ```
>
> A second fault at 03:51: `handling failed for "bash": session "f4fe5fa5-..."
> cannot append outside a SessionStore`. So the guard detects the loop, cannot
> summarise the turn it is about to restart, and falls back.
>
> Therefore the earlier conclusion in this file — "a steering message does not
> break this model's loop" — is **not established**. What is established is
> narrower: the detection works, and the recovery path is broken. Do not hand a
> student a "recover from the guard's warning" instruction until the caller
> identity is fixed, because the recovery the warning promises does not happen. The student made 239
> identical tool calls reading DSH event declarations and spent 22.6M tokens
> without touching the repository. The task gave it a 300 MB dependency checkout
> to search and no accept signal until the very end, so it had no way to tell a
> productive call from a futile one. If it is retried, it needs a self-check —
> "if two consecutive calls read the same file, stop and report ABORTED" — and a
> narrower entry point. Do not hand this to a student again as written.

## 1. Make the ratio report itself on completion

`scripts/ratio.sh` exists but has to be remembered. Make it fire automatically.

- **Goal.** A student that finishes a task should not need to be asked for the
  ratio. Find where the DSH harness delivers subagent completion notices, and
  make the ratio lines appear in them — either by a hook on the subagent tool, a
  wrapper the dispatch prompt calls, or an extension of the template's report
  block.
- **BASELINE:** `scripts/ratio.sh` prints the current figures (student 19.2M /
  teacher 64.0M, 23:77 at the time of writing).
- **ACCEPT:** trigger one subagent that does a trivial task, and the completion
  notice contains both ratio lines without anyone running `scripts/ratio.sh`.
  `cargo build --release --all-targets` succeeds.
- **Judgement.** Whether to solve it in the harness, in the template, or in a
  script. The harness is a checkout at
  `/home/htaf/.nvm/versions/node/v24.22.1/lib/node_modules/@deepseek-ai/dsh/`;
  read it before choosing.

## 2. Withdrawn — grounding prose was the wrong target

C3b governs **function names**, not English prose. Measured before dispatching:
of the ordinary instruction words in the template (`measure`, `first`, `scope`,
`accept`, `baseline`, `verdict`, `report`, `budget`, `success`, `failure`,
`plan`, `write`, `script`), almost all are `surface-only`, and only `goal`,
`task`, `environment`, `stop`, `valid` and `program` are grounded. Rewriting the
prompt to use only grounded words would mutilate it — `measure` has no grounded
replacement, and "take the first" would become something no reader understands.

The real constraint is narrower and already covered: a name the student puts in
`.rs` code must be grounded, which C3b measures. Prose naming a concept the
dictionary does not carry is not a defect; prose asserting a false fact about a
word is, and that is what the refinery fixed (the teacher believed `record` and
`source` were usable).

Withdrawn rather than rewritten so the reasoning is not rediscovered.

## 3. Grade your own last run

Every run so far has been scored by the teacher, which is most of the teacher's
remaining spend. `scripts/check-run.sh` already does it mechanically.

- **Goal.** Read `software-documentation/notes/strata/rubric.md`, then score the run whose session id
  you are given, using `scripts/check-run.sh <session>` plus whatever the rubric
  requires that the script leaves to a reader. Write `software-documentation/notes/strata/records/NNN-<task>.md`
  with the score, the per-criterion verdicts, and the raw numbers.
- **BASELINE:** `scripts/check-run.sh <session>` before you write anything.
- **ACCEPT:** the record names a verdict for all six criteria and C3b, and every
  number in it was printed by a command you ran. A record that copies a number
  from the task description instead of measuring it is a FAIL — that is the
  failure the rubric's C6 exists to catch, and grading is not an exemption from
  it.
- **Judgement.** Which criteria the script can settle alone and which need you to
  read the diff. Do not mark a criterion PASS because the script was silent.
- **Self-check.** If you make three identical tool calls, stop and report
  ABORTED. The guard will warn you; do not ignore it.

## 4. The smallest task, for the cost curve

The cost curve has one point. It needs a trivial task to compare against.

- **Goal.** Rename one grounded identifier in one file — for example a single
  `fn take_word_line` helper. One file, one name, one call site.
- **ACCEPT:** the rename is complete everywhere it occurs, `cargo build --release
  --all-targets` passes, and the naming gate does not rise. A student cannot
  measure the teacher:student ratio — it is computed from the teacher's side —
  so that line belongs to the teacher, not to this report.
- **Why.** It sets the floor: how many tokens a student spends on a task with no
  judgement in it at all. Any larger task's cost is only interpretable against
  that floor.

## 5. Reduce the next densest procedure

`decode_index_pack` went 70 to 51. The next hardest in the crate:

```
cargo run --release -q -p pyac --bin pyac-complexity -- $(git ls-files 'crates/pyac/src/*.rs') | head -6
```

- **Goal.** Same shape as `complexity-task.md`, applied to the second entry on
  that list.
- **ACCEPT:** that procedure's `nest+branch` drops at least 25%, statement count
  stays within 10%, suite is clean, and the naming gate does not rise above its
  baseline (661).
- **Note.** Check every new name with `refine-name` first. The grounded pool is
  narrow — at the time of writing, `read take tell form word line part group
  index` — so plan names around it rather than discovering the constraint after
  writing them.
