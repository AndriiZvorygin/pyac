# Strata task template

Give the model this file plus at most one task section. Nothing else. Say nothing
beyond it — no greetings, no history, no encouragement.

## Rules that apply to every task

1. **Measure first.** Run the task's BASELINE command and paste the number before
   editing anything. If you do not have the number, stop and say so.
2. **One task per run.** Do not start the next task.
3. **Never rewrite a file to restructure it.** Add lines or a new section. Copying
   an existing list into a summary is not allowed; a count is never a substitute
   for a list.
4. **Do not choose words.** Every replacement pair is given below. If a pair is
   missing, skip that site and report it — do not invent a name.
5. **Budget:** stop at 1.5M tokens or 20 tool calls, whichever comes first.
   Committing nothing is a valid, successful outcome. A false claim is a failure.
6. **Report exactly these four lines**, with real numbers from your own commands:

```
BASELINE: <number>
AFTER:    <number>
CHANGED:  <files touched>, <call sites renamed>
VERDICT:  PASS | FAIL | ABORTED (<reason>)
```

## Task: rename `append` to `addenda` in function names

`append` is not a dictionary word. `addenda` is, as key `dvaut`, defined *"add to
the very end"* — which is what these functions do. This is a mechanical rename.

**BASELINE commands** (run both first, paste both numbers):

```
grep -rhoE "\b[a-z0-9_]*append[a-z0-9_]*\b" crates/pyac/src | wc -l      # expect 181
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

The second prints `checked N function names, found M violations`. A correct run
takes M from 668 to 650: 34 violations name `append`, and 18 of those name
nothing else. The remaining 16 also name other ungrounded words (`rowwise`,
`projection`, `storage`, `section`, `source`, `keys`, `text`), which are separate
human decisions — leave them. If you get 650, PASS. Do not touch those words.

**ACCEPT predicate:** the first command prints `0`, the second prints
`found 650 violations`, and `cargo test --release -q` prints no `FAILED`.

**Replacements.** Apply these exact pairs, longest first, across every `.rs` file
under `crates/pyac/src` only. Do not touch `crates/pyac-vliw-core`, tests,
`kwon/`, or docs.

```
append_rowwise_matrix_product_program -> addenda_rowwise_matrix_product_program
append_mutable_output_vector          -> addenda_mutable_output_vector
append_projection_program             -> addenda_projection_program
append_storage_section                -> addenda_storage_section
append_auto_sentence                  -> addenda_auto_sentence
append_u16_vector                     -> addenda_u16_vector
append_sentence                       -> addenda_sentence
append_vector                         -> addenda_vector
append_unique                         -> addenda_unique
append_group                          -> addenda_group
append_surface                        -> addenda_surface
append_source                         -> addenda_source
append_keys                           -> addenda_keys
append_text                           -> addenda_text
append                                -> addenda
```

Use `sed -i` per file with word boundaries, e.g.:

```
sed -i -E 's/\bappend_sentence\b/addenda_sentence/g' <file>
```

Then, in the same pass, rename any *file* named `append*.rs` to `addenda*.rs`
and fix its `#[path = "..."]` line.

**Doc comments:** also replace the word `append` in comments in the files you
touched, since a comment naming a non-word is the same defect.

Commit on branch `dev-vocab` with a message that includes your four report lines
verbatim. Do not amend, do not squash, do not touch other commits.
