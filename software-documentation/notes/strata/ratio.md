# The teacher:student ratio

**This is the primary metric.** Everything else — complexity scoring, rubric,
records — is secondary to it. The human set the expectation at roughly **80:20
student:teacher**: the student does the work, the teacher supervises.

Measured, not estimated. `scripts/measure-session.sh <session>` gives the numbers;
`scripts/cost-curve.sh --apprentice <s> --teacher this` prints the ratio.

## Where we are

All-in, for the `append` → `addenda` task:

| | tokens | share |
|---|---|---|
| student (all four dispatches) | 16.28M | 28.6% |
| teacher (this session) | 40.70M | 71.4% |

That is the inverse of the target, and the ratio does not improve by looking at
the successful run alone (12.5 : 87.5) — it gets worse, because that view hides
how much the student spent failing.

## The decomposition that matters

| dispatch | tokens | outcome |
|---|---|---|
| `e18be13a` | 0.00M | 503: model unloaded, never started |
| `de2f85d6` | 2.46M | died on a `sed` recipe the teacher wrote |
| `79645bfa` | 8.01M | never committed; superseded |
| `1ba9f644` | 5.81M | **success**, committed `22831ea` |
| total student | 16.28M | |

**64% of all student spend produced nothing.** Two dispatches, 10.5M tokens, no
usable result.

## What actually caused the bad ratio

Ranked by tokens wasted, from the record:

1. **The teacher wrote the algorithm.** Two template drafts supplied the `sed`
   command. When the recipe was wrong — GNU sed has no lookahead, and the
   catch-all renamed `Vec::append` — the student had no way to notice except by
   breaking the build, so it searched for a missing method definition for 50
   calls. Fix: state the goal, let the student write the program. The successful
   run then wrote `/tmp/rename_append_to_addenda.py` itself and derived the right
   preservation rules.
2. **The teacher left a dirty tree.** `79645bfa` spent ~11 calls deciding whether
   uncommitted changes were its own, and never finished. Fix: dispatch from a
   clean tree.
3. **The teacher pre-answered the judgement.** Listing `appendage`,
   `Vec::append`, and "appends" outright converted the task into confirmation
   work, so the student surveyed 38 files to confirm what it already knew.
4. **Environment facts were missing.** `cargo` not on PATH cost one entire run to
   a `find /` that never returns.

All four are teacher defects. None is a student failure. That is why the rubric
separates them: C1–C3 failing is setup, only C4 and C6 are fairly blamed on the
model.

## The teacher's share is mostly not supervision

Of the teacher's 40.7M, most is not supervising a run — it is building this
harness, writing the tooling, and investigating strata's own tool behaviour
(reading GNU `complexity`'s columns wrongly four times). That spend is real but
it is **one-off capital**, not the per-run cost the ratio is meant to capture.

The honest statement of the ratio is therefore:

- **as measured, cumulative**: 28.6 : 71.4 — what it actually cost.
- **per-run supervision, once the harness exists**: not yet measured, because
  there has been exactly one successful run and the teacher was building
  tooling throughout it.

The second number is the one to optimize. Getting it requires a second run of the
same task with the harness frozen, so the teacher's tokens count only for
dispatch and review.

## What to change to move the ratio

In order of expected effect:

1. **Freeze the harness and re-run.** Every teacher token spent on tooling is
   not supervision. Until a run happens with the tooling unchanged, the ratio
   measures the build, not the model.
2. **Dispatch from a clean tree, always.** Cost: one check. Saved: ~11 calls per
   run.
3. **Never supply the algorithm.** The student's own program was correct on the
   first attempt where the teacher's recipe failed twice.
4. **Keep the prompt short and goal-shaped.** The 16884-byte plan was skimmed;
   the 2975-byte template was followed.
5. **Fail fast on setup errors.** A 503 from an unloaded model and `cargo` being
   off PATH are detectable in one call and were not checked.
