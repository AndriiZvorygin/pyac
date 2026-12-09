# Strata task template

Give the model this file and nothing else. No greetings, no history, no hints.
Do not tell it how. State what done means and let it write the program.

## Environment

`cargo` is not on PATH in this shell. It is at `$HOME/.cargo/bin/cargo`. Run this
once at the start of the session:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

A file-wide `find /` will not finish; scope any search to the repository.

## Rules

1. **Measure first.** Run the BASELINE command and paste its number before
   editing. No number, no edits.
2. **One task per run.**
3. **Write a program, don't hand-edit.** Any change touching more than three
   sites is made by a script you write and run. Save it under `/tmp`, not in the
   repo. A failed script is re-run, not worked around by editing files by hand.
4. **Never rewrite a file to restructure it.** Add lines or a new section.
   Copying a list into a summary is forbidden; a count is not a substitute for a
   list.
5. **Do not choose words.** Words are fixed by the task. If you cannot tell
   whether an occurrence should change, leave it and list it in your report.
6. **Budget:** stop at 1.5M tokens or 20 tool calls. Committing nothing is a
   valid success. A false claim is a failure.
7. **Report exactly these four lines**, from commands you ran:

```
BASELINE: <number>
AFTER:    <number>
CHANGED:  <files touched>, <sites renamed>
VERDICT:  PASS | FAIL | ABORTED (<reason>)
```

## Task: rename `append` to `addenda` in function names

The dictionary has no word `append`. It has `addenda` (key `dvaut`): *"add to the
very end"* — what these functions do. Rename the identifier and nothing else.

Scope: `crates/pyac/src`, `.rs` files only. Not `crates/pyac-vliw-core`, not
tests, not `kwon/`, not docs.

**BASELINE** (both, first):

```
grep -rhoE "\b[a-z0-9_]*append[a-z0-9_]*\b" crates/pyac/src | wc -l      # expect 181
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

The second prints `checked N function names, found M violations`; M is 668 now.

**ACCEPT:**
- the gate prints `found 650 violations` (34 violations name `append`; 18 of those
  name nothing else, and 650 = 668 − 18),
- `cargo test --release -q` prints no `FAILED`,
- `cargo build --release --all-targets` succeeds.

The 16 violations that survive also name `rowwise`, `projection`, `storage`,
`section`, `source`, `keys`, or `text`. Those are human vocabulary decisions.
Leave them.

**Constraints the dictionary and Rust impose, which your program must respect:**
- `appendage` and `appendicitis` are real dictionary words. Do not touch them.
- The English verb "appends" in prose is correct English. Leave it.
- `Vec::append` is a Rust method. A call like `metadata.append(&mut x)` is not our
  function and must keep its name.

Report how many occurrences remain and why each one is legitimately left.

Commit on `dev-vocab` with your four report lines verbatim. Do not amend.
