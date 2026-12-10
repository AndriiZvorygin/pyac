# Task: align function names with the dictionary

The dictionary defines every concept with a unique translation. Function names in
`crates/pyac/src` use English words it does not carry, so the naming gate reports
853 names checked and 661 violations. Reduce that number.

**BASELINE** (first, paste both numbers):

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
```

**ACCEPT:** the violation count is at least 20 lower than the baseline,
`cargo build --release --all-targets` succeeds, and `cargo test --release -q`
prints no `FAILED`.

## Work in small commits, and make them yourself

Rename **one word family at a time** and commit each separately. A family is the
ungrounded word plus every function containing it. Start with the most frequent:
`entry` 32, `execute` 29, `parse` 26, `signature` 23, `spell` 22.

Do not batch many families into one commit. Each successful family is one commit,
so a later mistake can be reverted without losing the good ones, and so the cost
of each is visible.

You commit. Put these trailers on every commit, with your real numbers:

```
Co-authored-by: <your model id>
harness: deepseek
```

The prepare-commit-msg hook reads your own session and appends
`tokens-used:` automatically, so each commit records what the student spent on
it. Do not invent or copy those numbers. Do **not** write `Signed-off-by:` or
`teacher-tokens:` — those are the teacher's lines, added when the teacher signs
off on your commit.

## The naming rule

`_` separates words. A hyphen joins words into one concept, so a compound gloss is
written camelCase as ONE word, and it can sit beside other words joined by `_`:

```
compile_dictionaryEntry_from_englishLanguage
   ^         ^                 ^     ^
   part      part (compound)  part  part (compound)
```

Each `_`-separated part must be grounded on its own. A part grounded as a plain
word is fine (`addenda`, `read`, `from`). A part that is a hyphenated gloss is
written as one camelCase word (`dictionary-entry` → `dictionaryEntry`,
`english-language` → `englishLanguage`, `code-compiler` → `codeCompiler`).
Splitting a compound with `_` is wrong: `read_dictionary_entry` fails because
`entry` alone grounds nothing.

Verify the whole identifier before you use it:

```
cargo run --release -q --bin pyac-dictionary -- grounding kwon <the_whole_name>
```

## Verify before you commit: does the name say what the function does?

Grounding proves a word is **legal**. It does not prove it is **correct**. Two
mistakes of this shape were made and caught:

- `accounting-entry` for the `entry` family. Grounded, and means "a written record
  of a commercial transaction". A dictionary entry is `dictionary-entry`.
- `legal-execution` for the `execute` family. Grounded, and means carrying out a
  court sentence. Running a program is `implement` ("carry out a process or
  program, as on a computer or a machine", OEWN v:02569242-v).

So before you commit a rename, answer these three questions in the commit message:

1. **What does the function do?** One sentence, from reading its body and callers.
2. **What does the dictionary say the new word means?** Quote the definition
   `refine-name` printed.
3. **Does the definition match item 1?** If it is close but not the same concept,
   look for a better gloss before using it.

If no grounded word matches, leave the function alone and report it. A grounded
wrong name is worse than an ungrounded right one: it passes every check.

## How to find the right word

```
cargo run --release -q --bin pyac-dictionary -- refine-name kwon <word>...
```

It prints `grounded`, `surface-only`, or `absent`, and for each it prints the
Pyac key, unique translation, and **definition**. Read the definition. The
mistake that nearly cost 22 needless renames was choosing `accountingEntry` for
"entry" — the dictionary's `accounting-entry` is "a written record of a
commercial transaction". The dictionary entry is `dictionary-entry`: "the entry
in a dictionary of information about a word". Same word, different concept.

## What a rename is

A rename is five concrete changes, not one. Say this to yourself before you start,
because a model that only knows how to *check* a word will check it forever:

1. **Find every occurrence.** `grep -rn "old_name" crates/pyac/src` — the
   definition and every call site. There is usually more than one site.
2. **Change the definition.** The `fn old_name(` line.
3. **Change every call site.** The same word wherever it is called. Not methods on
   other types — only this function.
4. **Build.** `cargo build --release --all-targets`. A missed call site is a
   compile error naming the old function. That error is your checklist.
5. **Commit.** Only when the build passes.

If a file is named after the function, rename the file too.

## Procedure for one function

1. `grep -rn "fn <name>" crates/pyac/src` — find it, read it, note what it returns.
2. `refine-name kwon <the-word-that-fails>` — read the definition it prints.
3. Pick the grounded word whose definition matches step 1. **One** check is
   enough; if `grounding` says grounded and the definition matches, stop checking.
4. Do the five changes above.
5. Commit.

**If you find yourself checking the same word twice, you are stuck. Rename it or
leave it and move on.**

## When there is no grounded word

Some concepts have none — floating point has no grounded term at all. If no
grounded word describes what the function does, leave that function and report it.
Do not use a grounded word that means something else, and do not keep searching
after five candidates have failed.

Do not rename a method call on a standard type (`map.entry(...)` is Rust's), a
module path, or a filename. Only your own function names and their call sites.

Report which families you completed and which you left, and why.
