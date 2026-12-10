# Strata task template

Give the model this file and nothing else. No greetings, no history, no hints.
State what done means. Do not state the algorithm — that is the model's work.

## Environment

`cargo` is not on PATH. It is at `$HOME/.cargo/bin/cargo`; put it on PATH first.
A filesystem-wide `find /` will not finish; scope searches to the repository.

## Rules

1. **Measure first.** Run the BASELINE commands and paste their numbers before
   editing. No numbers, no edits.
2. **Start writing by your fifth tool call.** Investigate only enough to know
   what your program must do. This task does not need a survey of every affected
   file — the program is what does that.
3. **Write a program, don't hand-edit.** Any change touching more than three
   sites is made by a script you write and run. Keep it in `/tmp`, not the repo.
4. **Never rewrite a file to restructure it.** Add lines or a new section.
   Copying a list into a summary is forbidden; a count is not a substitute for a
   list.
5. **Do not invent vocabulary.** The word to use is given. Do not introduce any
   other new English name.
6. **Budget:** 1.5M tokens. If you hit it, stop and report what you have with a
   FAIL or ABORTED verdict. Stopping because the work is done is success;
   stopping because it is hard is not. A report that claims a result you did not
   measure is a failure, and worse than an honest ABORTED.
7. **Report exactly these four lines**, from commands you ran:

```
BASELINE: <number>
AFTER:    <number>
CHANGED:  <files touched>, <sites renamed>
VERDICT:  PASS | FAIL | ABORTED (<reason>)
```

Then run `scripts/ratio.sh` and paste its output as two more lines. That is the
student:teacher ratio against the 80:20 target, and it is the number this whole
exercise exists to move, so it goes in every report whether or not the task
succeeded.

## Task: rename `append` to `addenda` in function names

The dictionary has no word `append`. It has `addenda` (key `dvaut`): *"add to the
very end"* — what these functions do. Rename the identifier; change nothing else.

Scope: `crates/pyac/src`, `.rs` files only. Not `crates/pyac-vliw-core`, not
tests, not `kwon/`, not docs.

**BASELINE** (both, first):

```
grep -rhoE "\b[a-z0-9_]*append[a-z0-9_]*\b" crates/pyac/src | wc -l      # expect 181
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

The second prints `checked N function names, found M violations`; M is 668 now.

**ACCEPT:** the gate prints `found 650 violations`, `cargo test --release -q`
prints no `FAILED`, and `cargo build --release --all-targets` succeeds.

**The judgement you have to make.** Some occurrences of the string must stay.
They are not all alike, and nothing marks them: the same letters appear in real
dictionary words, in ordinary English prose, and in Rust's own standard library.
Deciding which occurrences are ours and which merely resemble ours is the task.
Getting it wrong shows up as a build error or a wrong count, not as an obvious
mistake — so use the build and the numbers to check your own decision.

Report which occurrences you left and why.

Commit on `dev-vocab` with your four report lines verbatim. Do not amend your own
commit: the teacher signs off on it afterwards by amending it to add
`Signed-off-by:` and `teacher-tokens:`, and an amend of yours would collide with
that. Write your trailers (`Co-authored-by:` and `harness:`) and stop there.
