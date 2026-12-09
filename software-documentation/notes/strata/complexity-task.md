# Task: reduce the complexity of the densest procedure

`pyac-complexity` scores every procedure by how deeply its control flow nests
and how many branch points it has. One procedure in `crates/pyac` scores far
above the rest. Your job is to make it simpler without changing what it does.

**BASELINE** (both, first, paste both numbers):

```
cargo test --release -q -p pyac --bin pyac-complexity
cargo run --release -q -p pyac --bin pyac-complexity -- $(git ls-files 'crates/pyac/src/*.rs')
```

The second lists every procedure, highest first. The top line is your target.

**ACCEPT:**
- the target procedure's `nest+branch` figure is **at least 30% lower** than its
  baseline,
- its number of `stmts` is within 10% of its baseline (you may not shrink the
  score by deleting work),
- `cargo build --release --all-targets` succeeds,
- `cargo test --release -q` prints no `FAILED`.

**What counts as simpler.** Extract a nested block into a named helper, replace
a deep conditional chain with early returns, or collapse a repeated match arm.
All three lower nesting or branch count and keep behaviour. Do not lower the
score by moving the same complexity into a helper you never measure — the
measurement covers the whole crate, so a second procedure rising as far as the
first fell scores FAIL, and you should say so in your verdict.

**Check every name you introduce.** The naming gate rejects any function name
containing a word the dictionary does not carry. Before committing, run:

```
cargo run --release -q --bin pyac-dictionary -- grounding kwon <word> [<word>...]
```

It answers grounded / un-grounded per word. A name you cannot build from
grounded words is not ready. The first run of this task raised the gate count
by adding helpers named with `record`, `postings`, `relation` and `source`, none
of which are grounded.

**Do not change:**
- any public function's signature or name,
- any behaviour: the tests are the specification, and if a test fails your
  change was not a simplification,
- the naming gate's violation count (`cargo test --release -q --test naming_gate
  -- --ignored`). Take the count from the BASELINE command, not from this file:
  a number written here goes stale as soon as anything else lands.

**The judgement you have to make.** Which of the nested blocks in the target
procedure is worth extracting, and which are inherent to the problem. Extracting
a block that only appears once and is not deep adds a function without removing
nesting — it moves the number around instead of lowering it. That distinction is
the task, and the measurement will show whether you got it right.

Report the target you chose, its before and after figures, and what you changed.
