# Task bank

Tasks ready to hand to a student. Each is goal-shaped, has a measured accept
predicate, and needs no vocabulary decision from the teacher — the word to use is
either given or already grounded.

Ordered by value per token: the first item removes teacher work on every run that
follows, so it pays for itself.

> **Status: attempted, failed, withdrawn as written.**
>
> The loop guard is not the gap. It fired — a repeat notice and a cycle-repeat
> notice both appear in the student's log — and the student kept going for
> another hundred calls. Measured with a deliberate test subagent that repeated
> one command 8 times: the guard fires as configured. So a steering message
> mid-loop does not break this model's loop; only stopping it from outside does. The student made 239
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

## 2. Ground the remaining teacher prose

Teacher prose that names a non-word teaches the student a wrong name. Several
strata notes use words the dictionary does not carry.

- **Goal.** Run `pyac-dictionary refine-name` over every word in
  `notes/strata/task-template.md` and `notes/strata/complexity-task.md`, and
  rewrite any ungrounded word. The prompt is the student's whole world; it should
  not be teaching vocabulary the gate rejects.
- **BASELINE:** `refine-name kwon <words>` per file.
- **ACCEPT:** every content word in both files is grounded, and the files stay
  under 4KB.
- **Do not** change the tasks' meaning, and do not substitute a word that
  changes what the student is being asked to do.

## 3. Grade your own last run

Every run so far has been scored by the teacher, which is most of the teacher's
remaining spend. `scripts/check-run.sh` already does it mechanically.

- **Goal.** Read `notes/strata/rubric.md`, then score the run whose session id
  you are given, using `scripts/check-run.sh <session>` plus whatever the rubric
  requires that the script leaves to a reader. Write `notes/strata/records/NNN-<task>.md`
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
- **ACCEPT:** the rename is complete, `cargo build` passes, and the run reports
  its own ratio.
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
