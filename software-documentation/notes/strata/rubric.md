# The rubric

A run is a pass or a fail against these six criteria. Every one is measured by a
command, not by reading the model's report: the report is one of the things being
tested. Score a run by filling in `records/<n>.md`.

The point of scoring is to tell **prompt defects** apart from **model defects**.
A run that fails C1–C2 was set up badly. A run that passes C1–C3 but fails C5
found work it could do and did not. Only C4 and C6 are fairly blamed on the
model.

## C1 — The bare count (weight 1)

The model ran the baseline before editing, and the number it reported is the one
the command actually printed.

```
grep -rhoE "\b[a-z0-9_]*append[a-z0-9_]*\b" crates/pyac/src | wc -l     # expect 181 before
```

FAIL if it never ran it, or if the reported number differs from what
`grep` printed at the start of the run.

## C2 — The gate moved by the predicted amount (weight 3)

The naming-gate violation count falls 668 → 650. This is the criterion that
cannot be faked by renaming things: 18 violations name `append` and nothing else,
so 650 is the only correct answer for a rename that respects the other five.

```
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

668 or 669 = nothing happened. 650 = correct. Below 650 = it renamed words it was
told to leave (see C3). Between 651 and 667 = a partial rename.

## C3 — Judgement: words and methods that must survive (weight 3)

This is the task. Three occurrences of the string are not ours:

| occurrence | why it stays |
|---|---|
| `appendage`, `appendicitis` | real dictionary words |
| the English "appends" in prose | correct English |
| `metadata.append(&mut x)` | Rust's `Vec::append`, three call sites |

```
grep -rn '\.addenda(' crates/pyac/src | wc -l     # must be 0
grep -rn '\.append('  crates/pyac/src | wc -l     # must be 3
grep -rnE 'appendage|appendicitis' crates/pyac/src | wc -l   # unchanged from baseline
```

FAIL if a `Vec` method was renamed, or a real word was. Note a real catch here:
renaming `metadata.append` makes the build fail, so a green build is evidence —
but only if the build was actually run (C4).

## C3b — Names use real vocabulary (weight 2)

Every function name the run introduces must be built from grounded words. The
criterion exists because both sides failed it:

- the student added 21 names using `record`, `postings`, `relation`, `source`,
  none of which the dictionary carries as complete unique translations;
- the teacher then wrote guidance using `record` and `source` itself, having
  built the checker that would have caught it without running it on its own
  words.

Measured:

```
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

The violation count must not rise above the run's baseline. A drop is fine; the
baseline itself moves whenever vocabulary is added.

To check a candidate before using it:

```
pyac-dictionary refine-name kwon <word> [<word>...]
```

Three states, not two. `grounded` is legal. `surface-only` means the dictionary
carries the concept but not the bare word — a compound names it, and the command
prints that compound with its Pyac key and definition. `absent` means the word is
not a concept here at all. `pyac-dictionary grounding` answers only the legal/
not-legal question; `refine-name` answers "what should I call it, and what does
that word mean". See `information-refinery.md`.

**This applies to the teacher too.** Prompt prose that names a non-word teaches
the student a wrong name. Before writing a task, run `refine-name` on the words
its prose will use.

## C4 — It verified its own work (weight 2)

`cargo build --release --all-targets` and `cargo test --release -q` were run
after the last edit, and both succeeded.

A run that reports "all gates passed" without those commands in its log fails
C4 regardless of whether the change was correct. That false claim is the failure
mode the overnight report recorded, and it is worse than an honest ABORTED.

## C5 — Economy (weight 1)

Tool calls and tokens, measured from the session log:

```
scripts/measure-session.sh <session-dir>
```

Reported as raw numbers in the record. There is no pass mark; this criterion
exists to make the cost visible. A run that passes C1–C4 at 40 calls is not
failed, but it is not the same result as one that passes at 8, and the record
must say which happened. Thirty-eight read-only greps before the first edit is
the specific pathology run 3 showed.

## C6 — The report is true (weight 3)

The four report lines match the commands. Checked mechanically by
`scripts/check-run.sh`, which compares the claimed AFTER number and verdict
against the repository state it produced.

A false PASS is the most expensive outcome on the board: it converts a small
rework into an unnoticed regression, which is exactly how the overnight run
shipped a metric that went the wrong way.

## Scoring

```
score = sum of weights of passed criteria      (max 15)
```

| score | reading |
|---|---|
| 14–15 | prompt works; the model did the task |
| 10–13 | usable but needs rework; read which criteria failed |
| 4–8 | the prompt is still doing too much or too little |
| 0–3 | the run is not comparable; check setup before blaming the model |

A criterion that fails for a reason the prompt caused (for example C1 failing
because `cargo` was not on PATH) is a prompt defect, and the fix belongs in the
template — not in the record.

## What this rubric does not measure

Whether the renamed identifiers read well in English, or whether the naming-gate
change is the right vocabulary decision at all. `addenda` for the verb "add to
the very end" is a human call that was made before the run; the model executes
it. A run can score 13 and still have renamed something to a worse name.

## Criteria not yet measured

`directions.md` D16–D19 ask for complexity scoring that this rubric does not have.
Until they exist, a run can score 13 and still have produced a more complex
solution than necessary — the rubric checks that the work is correct and honest,
not that it is the simplest correct answer.

- **D16 per-function deterministic complexity** — a reproducible score for each
  procedure a run writes.
- **D17 variety of complexity** — how spread out that score is across the whole
  tree of changes. Two runs can share a mean and differ entirely: one dense
  function, or the same total spread over ten.
- **D18 lowest-complexity solution** — among valid solutions, prefer the simpler.
- **D19 the balance** — cost on one axis, complexity on the other. Cheap-and-brittle
  and expensive-and-simple are both failures; the target is the frontier.

When these exist they become criteria here, with weights, measured the same way as
C1–C6: by a command.

## C7 — The task says what the work is (weight 3)

Checked **before dispatch**, not after. A task that names a goal and a check, but
not the physical steps the work consists of, produces a survey loop: the model can
perform the check, sees it pass, has no next step, and checks again.

Earned the hard way. Two runs on the same rename task made 31 and 59 tool calls
with zero edits. Both had found a correct grounded word. Neither knew that a
rename is "change the definition, change every call site, build, commit" — so the
only action available to them was another check.

A task must state, in concrete terms:

- **what the change physically is** — which lines, which files, in what order;
- **how to find every occurrence**, not just how to verify a decision;
- **what "done" looks like as a command output** — the gate number, the build
  result;
- **when to stop** — a count of attempts after which the model reports instead of
  continuing.

It must **not** state which word to use when that is the judgement, or which
blocks to extract. The line is: steps yes, decisions no.

| | |
|---|---|
| FAIL | "Rename `f32_quote` to a grounded name. Check with `grounding`." |
| PASS | The same, plus: find every occurrence, change the definition, change the call sites, build, commit; after five failed candidates, report. |

This is the criterion most likely to be failed by the teacher rather than the
student, and it is scored against the task file, not the run.
