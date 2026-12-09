# Cost, complexity, and the 80:20 split

Three scripts, each measuring one thing. None of them guesses.

| script | answers |
|---|---|
| `scripts/measure-session.sh <session>` | turns, tool calls, tokens for one session |
| `scripts/check-run.sh <session>` | did the run meet the rubric's measurable criteria |
| `scripts/cost-curve.sh --apprentice A --teacher T --task F` | cost against complexity, and the student:teacher split |

## Complexity is counted, not judged

A weighting like "easy / medium / hard" would be my opinion wearing a number.
Instead the harness counts what the task itself contains and what the diff it
produced contains:

- **prompt size** — bytes, lines, number of explicit constraints, and how many
  commands the prompt hands over. That last one matters: a prompt that supplies
  the commands has already done part of the work, and its cost is not comparable
  to one that states only the goal.
- **diff size** — files touched, lines changed, distinct identifier families
  renamed.
- **derived** — tokens per changed line, tokens per tool call, lines per call.

`tokens/line` is the comparison that makes prompts comparable across task sizes:
a task twice the size that costs twice the tokens has the same efficiency, while
one that costs four times has degraded.

## The split, and what it means

`student:teacher` is the student's share of all tokens on the run. The
expectation is roughly **80:20** — the student doing the work, the teacher
supervising. It is a bell curve, not a target to hit.

Both directions are failures, and they fail differently:

- **student-dominant (≥75%)** — the teacher is supervising. Healthy.
- **60–75%** — the teacher is doing work that belongs to the student. Usually a
  prompt that still contains the algorithm.
- **<60%** — the teacher is solving it. This is the failure the whole template
  exists to prevent, and it looks like productivity: the teacher writes the
  design, the student types it, and the resulting commit is credited to the
  student.

That last shape is not hypothetical. It is what the first two template drafts
did.

## Measured so far

| run | task | student tok | student calls | tokens/line | split |
|---|---|---|---|---|---|
| 001 | `append` → `addenda` | 4.15M | 97 | 11,206 | 12.8 : 87.2 |

Run 001 is the inverse of the expectation. The student produced a correct result
and the teacher — this session — spent 6.8× as much getting there, most of it on
six failed strata dispatches, a rustfmt accident, and rediscovering that sed has
no lookahead.

That is a finding about the teacher, not about the student. The template was
being debugged in the same conversation that used it, which is the worst possible
attribution: the student's cost is attributable to the task, and the teacher's is
mostly attributable to building the harness around it.

## What this does not yet show

One run is not a curve. To see the relationship between complexity and tokens
there need to be runs at several task sizes with the teacher's cost counted
separately from harness-building — otherwise every run inherits the setup cost of
the first. The honest form of the curve needs:

1. a task small enough to be trivial (rename one identifier),
2. the run above (20 identifiers, 2 exceptions, 332 lines),
3. a task at the next order of magnitude (a refactor across crates),

with the teacher counted only for supervision on each, not for tool building.

## The curve, now that there are two points

Measured, both runs on the same model and the same template:

| task | sites | tool calls | tokens |
|---|---|---|---|
| one identifier, one file (`take_word_line` → `form_word_line`) | 2 | 32 | 2.7M |
| `append` → `addenda` across a crate | 166 | 124 | 5.8M |

**2.1× the tokens for 83× the work.**

That is the shape of the curve, and it is not linear — it is almost entirely
fixed cost:

- per-site cost falls from **1,350,000 tokens/site** on the small task to
  **34,900 tokens/site** on the large one,
- which implies roughly **2.6M tokens of fixed overhead** before any site is
  touched.

The overhead is the reading: the template, the task, the baselines, the files it
must understand before it can act. The marginal site is nearly free.

The consequence for the ratio is direct and uncomfortable: **small tasks cannot
improve the teacher:student ratio.** A one-rename task costs the student 2.7M
regardless, so batching many small tasks into one dispatch is cheaper than
running them separately, and the largest tasks are the ones that pay.

It also explains why `append` → `addenda` looked expensive at 5.8M. It is not
expensive per unit of work; it paid one overhead and then did 166 sites for
170k tokens beyond it.
