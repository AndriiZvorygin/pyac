# Task: split an over-limit source file (you choose the file)

*Canonical duty file for the file-split workstream. The teacher refreshes this
file with lessons before every dispatch. Students are dispatched by reading this
file **in the repo** — no `/tmp` copy, so a reboot cannot lose the task.*

You are the student. The teacher verifies and signs off; you do the work.
Repo: `/home/htaf/pyac/pyac` (Rust normative; `#![no_std]` core).

## Why this workstream

The naming-gate rename-driven approach is exhausted (C113 single-word, C115
join branch, C117 individual branch — all at a structural floor). The next
lever is the repo's own standing rule, from AGENTS.md "Keep every file under
16 KB": a source file in `crates/` stays under **16 KB**, and several files are
over the limit. This is reviewability work — a 100 KB file cannot be read in one
pass, so a reviewer sees whatever the diff shows and takes the rest on trust.

## The rule

A source file in `crates/` stays under **16 KB**. When a file grows past it,
split by concern. `scripts/agent-audit.sh` reports every file over the limit —
run it before committing.

**Tests count.** The largest offenders were test modules, because a long list of
`#[test]` fns feels like one subject. Group them by the feature they exercise.

**A split must not move the assertions anywhere they stop running.** After a
split, the assertion count for the affected tests is unchanged. A move that
loses assertions reads as a deletion to any history audit.

## What C122 proved (fold this in)

C122 split `pyac-projection-bench.rs` (61,769 B, 44 fns) — the largest split
yet — into entry + 5 modules. New lessons:

- **Measure largest-top-level-item before picking**: a file whose single item
  exceeds 16 KB (e.g. `probes/dispatch.rs`'s 20,870 B function) is BLOCKED-
  shaped — pick around it. A file whose largest item is ~8% of the total splits
  cleanly by concern.
- **A gate that reads the split file's text must follow the split** (the
  `gpu_parity_shape` path update), and prove it wasn't weakened with a red
  check: drift the value → watch the gate fail → restore → watch it pass.
- **`fn` → `pub(super)` widenings are acceptable forced adaptations** when the
  token stream is otherwise identical; count them and list them.
- Modules landing at ~84% of the limit are fine if splitting further would
  force more widenings — note them as second-split candidates.

## What C121 proved (fold this in)

C121 split `probes/codelets.rs` (41 KB → 872 B entry + 4 modules) with
**zero forced adaptations** — the cleanest split yet. The conditions:

- **Self-contained code groups with zero visibility fallout** when every
  constant/helper is nested inside its function and cross-calls land inside one
  module. Prefer files like this.
- **Entry-documented split targets are low-risk**: `probes.rs` already carried
  a comment naming `codelets.rs` as the designated follow-up.
- **Triple proof for source files** (no `#[test]` fns): byte-identical
  reconstruction + sorted-line multiset + `pub(crate)` fn count. The fn count
  is the assertion-equivalent proof.
- **BLOCKED-shaped candidates exist**: `programlet_vector_actions.rs` (42 KB)
  is one ~740-line coherent function; `cuda.rs` (78 KB) is one 1,160-line
  `impl` block. Recognizing these and picking around them is part of the job.

## What C120 proved (fold this in)

C120 split the 25 KB `semantics_runtime/dependency_normalizer.rs` **source
impl** (entry + 3 modules). Source files split as cleanly as test files when:

- **Entry-level re-exports preserve every external import path** — external
  consumers keep reaching `dependency_normalizer::…` unchanged, so zero
  external files are touched. Check the consumers' paths before choosing the
  split shape.
- **Forced adaptations must be minimal and justified**: C120's only diff was 4
  lines (2× `pub(super)`→`pub(crate)`, proven necessary by rustc E0364; 2×
  `super::` shifts). Anything larger deserves a second look at the grouping.
- **A module at ~75% of the limit with one un-splittable function is
  acceptable headroom** — don't force a split that fragments a coherent
  function.

## What C119 proved (fold this in)

C119 split `tests/dependency_normalizer.rs` (93 KB → 5.2 KB entry + 10
modules), 26 tests and 173 assertions unchanged. Two upgrades over C118:

- **Byte-identical reconstruction diff** is the gold-standard proof: rebuild
  the test region from the new modules and diff it against the original lines.
  Use it when the split is pure movement.
- **Helpers stay in the entry file** so their internal paths resolve at the
  definition site; submodule callers use `use super::*;` and are unaffected.
- **Tests vs source impl are different files.** Splitting
  `tests/dependency_normalizer.rs` does not clear the over-limit
  `semantics_runtime/dependency_normalizer.rs` (25 KB source impl) — pick the
  file you actually split when reporting, and note the sibling for a later run.

## What C118 proved (fold this in)

C118 split `programlet_vectors.rs` (107 KB → 8.5 KB entry + 10 modules), 45
tests and 237 assertions unchanged, gate-clean. The working pattern:

- Entry file keeps the **shared fixture vocabulary** and declares the concern
  modules via `#[path]`; each module is one feature the tests exercise.
- Prove nothing was lost two ways: **assertion-macro count** before/after and
  **line-multiset** comparison against the original.
- Test modules moved one level deeper need `super::` path fixes; shared
  fixtures siblings install go `pub(super)` (`matrix_vector_storage/fixtures.rs`
  precedent).
- rustfmt on the touched files only; check `git status` after.
- Largest module came out at 14,523 B — still under the limit, but watch it;
  a module that lands near 16 KB deserves a second split next run.

## Your job

1. List the over-limit files: `find crates -name '*.rs' -size +16k`. Pick ONE.
   Weigh how self-contained it is (a file with clear natural groupings splits
   cleanly; one coherent subject may not).
2. Read the file; identify the natural concerns. The split must keep each
   module's constants next to the code that uses them.
3. Split by concern: create the new module files, move the code, wire them via
   `mod`/`#[path]`. Mind `autobins = false` — a module body in `src/bin/` is not
   a binary (see `pack_validation.rs` included by `vliw_runtime.rs` through
   `#[path]`).
4. Run the gates (below).
5. Commit with the measured numbers.

## Discovery discipline

- Never guess. Read the file before splitting it.
- The split must preserve behaviour: the same code, grouped differently. No
  logic changes, no renames (that is the rename workstream's job), no test
  weakening.
- If a file cannot be split cleanly (e.g. it is one coherent subject, or every
  grouping would orphan assertions), report **BLOCKED** with evidence — that is
  an acceptable outcome. Do not force a split to show progress.

## Gates before you commit

At minimum: `cargo build --release --all-targets` (exit 0), `cargo test
--release -q` (no NEW failures — the pre-existing `vocabulary_naming::
cited_concept_senses` "di" failure is present on a clean tree; leave it
undisturbed), `git diff --check` (clean), rustfmt on the files you touched only
(never `cargo fmt --all --check`; beware submodule recursion — check `git status`
after and revert anything rustfmt touched beyond your split), and
`scripts/agent-audit.sh` (the files you split are now under 16 KB).

## Commit and report

Commit with trailers `Co-authored-by: <your model id>` and `harness: deepseek`
(the prepare-commit-msg hook appends `tokens-used:`). Do **not** write
`Signed-off-by:` or `teacher-tokens:` — those are the teacher's. Stage specific
files — never `git add -A`. Leave `scripts/strata-rename-loop.sh` and
`scripts/dict-view.sh` alone.

Your final message must state:

- **FILE** — which over-limit file you picked + why (or the BLOCKED verdict).
- **SPLIT** — how you split it (which modules, which concerns, assertion count
  before/after to prove nothing was lost).
- **GATES** — the gate results (build/test/audit) + the before/after file sizes.