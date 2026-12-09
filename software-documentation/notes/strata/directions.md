# Directions

Every instruction the human gave for this work, written down so it survives
compaction. Each entry says what was asked, what it means concretely, and whether
it is done, in progress, or open. This file is the authority for scope; if it and
a later reading of this session disagree, this file wins.

Status legend: **done** · **partial** · **open**

---

## D1 — Build the word-grounding checker (Task A) · done

`pyac-dictionary grounding <dir> <word>...` answers "is this a complete unique
translation" from the same set the naming gate builds. The set moved into the
library (`pyac::dictionary::concept_words_from_authored_source`) so the command
and `naming_gate::dictionary_concept_words` cannot drift.

Committed `11d43ac`. Naming gate 675 → 668 from the `djes` atom it added.

## D2 — Add `djes` = "sentence" with a proper citation · done

OEWN 2025 has only the two legal senses of "sentence", so the citation is
Wikimedia English, snapshot `en_all_nopic_2026-08`, article `sentence`, which
resolves on the local mirror `zim.zvorygin.ca`. Commit `11d43ac`.

## D3 — Rename `append` → `addenda` in source · done

Committed by the model as `22831ea`. 20 identifier families, 166 sites, 10 files.
Gate 668 → 650. The 15 surviving occurrences are legitimate and enumerated in the
commit message.

## D4 — Write a prompt template, not a plan document · done

`task-template.md`, 2975 bytes against 16884 for the overnight plan. States the
goal, the accept predicate, and the domain constraints; does not state the
algorithm.

## D5 — No task may require choosing vocabulary or judging meaning · done

Encoded in the template. Vocabulary is fixed before the run; the model executes.

## D6 — Every task states its baseline, measured by the model itself · done

Template rule 1, plus two BASELINE commands per task.

## D7 — Restructuring a document means append; a count never replaces a list · done

Template rule 4.

## D8 — Tell it a per-task budget; committing nothing is valid · done, twice corrected

First wording ("stop at 20 calls; committing nothing is a valid success") caused
run 3 to investigate forever. Now: "1.5M tokens. If you hit it, stop and report
what you have… Stopping because the work is done is success; stopping because it
is hard is not."

## D9 — Run the experiment and report honestly · done

`records/001-append-to-addenda.md`. Reports 12/13 with the failing criterion
named, and states plainly that the economy claim is not established.

## D10 — Report in `software-documentation/notes/strata-prompt-findings.md` · open

The brief named this exact path. Currently the findings live in
`software-documentation/notes/strata/records/001-*.md`. Either write the summary file at the named path
or record the move explicitly. Not yet resolved.

## D11 — Make the tooling and plan reproducible · done

`software-documentation/notes/strata/` (template, rubric, records, cost doc, README) plus
`scripts/measure-session.sh`, `scripts/check-run.sh`, `scripts/cost-curve.sh`.

## D12 — A folder for these prompts, and a rubric · done

`software-documentation/notes/strata/`. The rubric has six weighted criteria, each tied to a command.

## D13 — Automatic tooling relating problem complexity to tokens used · partial

`scripts/cost-curve.sh` reports cost against counted task and diff structure. It
does **not** yet use the deterministic complexity metric (D14) as the complexity
axis, and it has one data point, so there is no curve yet.

## D14 — Record teacher tokens too; expect roughly 80:20 · done — **the primary metric**

See `ratio.md`. Measured 28.6 : 71.4 all-in (12.5 : 87.5 for the successful run
alone). 64% of student spend produced nothing usable. The human said the ratio is
the thing to optimize now; the others follow.

`cost-curve.sh` reports `student:teacher` and reads the bell curve in both
directions: ≥75% student-dominated is healthy; <60% means the teacher is solving
it. Measured for run 001: **14.4 : 85.6** — the inverse of expectation, and a
teaching defect, not a student one.

## D15 — Scripts in Rust, not Python/bash · open

Current scripts: `measure-session.sh`, `check-run.sh`, `cost-curve.sh`,
`rust-complexity.sh` — all shell with embedded Python. The human's rule is Rust
first, Python only where it is much faster. `rust-complexity.sh` in particular is
a candidate: it parses Rust, and this repository is a Rust crate with a `pyac`
library that already walks source. **This is the largest open item.**

## D16 — Minimize per-function deterministic complexity · open

`scripts/rust-complexity.sh` measures nesting depth and branch count per
procedure but its composite is a local shape, not yet the reference metric.
Target: a definite, reproducible per-function score comparable to GNU Complexity's
"Score" column, and a rule for what counts as too complex.

## D17 — Measure the variety of complexity across the whole tree of changes · open

Distinct from D16: not one function's score, but how varied the complexity is
across the full set of procedures a change touches. Two changes with the same mean
can differ entirely in whether they concentrate complexity in one function or
spread it. Nothing measures this yet. Likely the distribution — the spread or
entropy of per-function scores across the changed tree.

## D18 — Prefer the lowest-complexity solution to a given problem · open

A selection rule, not a measurement: among valid solutions, prefer the one with
lower complexity. This is the balance in D19 — low cost and low complexity
together are the target, and neither alone is. Needs a comparison procedure
before it can be applied.

## D19 — Balance: cost against complexity · deferred

**Deprioritized by the human: "right now the most important metric is the ratio
between teacher and student, we can optimize for others afterward."** D16–D18 are
scaffolding for this; D14 is the live objective.

The human's framing: "it's like a balance that we are looking for." Cheap and
complex and expensive and simple are both bad. The deliverable is the frontier —
for problems at each complexity, the token cost of the lowest-complexity solution
found. `cost-curve.sh` currently reports cost and complexity side by side but
does not compute a frontier or compare solutions to the same problem.

---

## What the human corrected during the session

Kept because these are the mistakes most likely to recur:

- **"You are micromanaging the model by telling it to grep stuff."** The first two
  templates supplied the `sed` command. That makes the model a shell and measures
  nothing. Corrected: state the goal, let it write the program.
- **"Why did you tell it not to solve a problem?"** The template's budget line and
  its pre-stated exceptions both removed the judgement the task consisted of.
  Corrected: state the shape of the constraint, not the answer.
- **"The model must not be active if you've been waiting more than a minute."**
  Two runs were left running far too long before being checked on.
- **"We want to ideally minimize the per function deterministic complexity."**
  D16.
- **"There is this other thing, a variety of complexity… the full tree of the
  changes."** D17.
- **"We want the lowest complexity solution to a given problem."** D18.
- **"Ideally do scripts in Rust unless Python is much faster."** D15.
