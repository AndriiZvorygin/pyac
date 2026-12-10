# Overnight execution plan for qwen4 35B IQ4

Date: 2026-12-08. Baseline: `b081161` on `dev-vocab`, 627 tests green with
`PYAC_REFERENCE_VOLUME=kwon/reference.pyac`.

This plan is written for a **small, fast model working unattended**. Every task
is chosen because it is mechanical, verifiable by a gate that already exists, and
does not require judgement about English meaning. Tasks that need a human
decision are listed at the end and are **not** to be attempted.

## Non-negotiable rules

Break any of these and the night is wasted. Read them twice.

1. **Rust is normative.** No Python, no bash, no JavaScript for dictionary
   operations. Use `pyac-dictionary` subcommands. The one exception is a
   throwaway check you delete before committing.
2. **Never `git checkout` to discard changes.** If you are stuck, commit what
   works, or stop. Destroying the user's edits is the worst outcome available.
3. **Never guess a word.** Do not invent a unique translation, do not pick a
   WordNet sense by vibe, do not rename a concept because it "reads better".
   If a task needs a new English word, it is not in this plan.
4. **Files stay under 16 KB.** Splitting by concern, keeping assertion counts
   identical.
5. **Every commit needs both round trips green.** See the gate list below.
6. **One task per commit.** A byte-identity failure needs one cause.
7. **Do not relax a gate to make it pass.** If a gate fails, the change is wrong.

## Gates — run before every commit

```sh
cd ~/pyac/pyac

# 1. the suite with the real volume. Prints nothing on success.
PYAC_REFERENCE_VOLUME=kwon/reference.pyac \
  ~/.cargo/bin/cargo test --release -q 2>&1 | grep -E "FAILED|^error"

# 2. glyph source -> volume is byte identical to the published volume
~/.cargo/bin/cargo test --release -q --test dictionary_gates \
  glyph::the_glyph_source_recompiles_to_the_published_volume

# 3. volume -> glyph source reproduces every committed file
~/.cargo/bin/cargo test --release -q --test dictionary_gates \
  parts::apportioning_the_volume_reproduces_every_committed_file

# 4. benches and examples — `cargo test` does not build these, and a renamed
#    struct field sits broken in a bench for a long time otherwise.
#    Prints nothing on success.
~/.cargo/bin/cargo build --release --all-targets -q 2>&1 | grep -E "^error"

# 5. every file you personally edited is rustfmt-clean.
#    Run this ONLY on files you touched. `cargo fmt --all --check` fails on this
#    repo at HEAD across ~130 files and is NOT a usable gate — do not run it and
#    do not "fix" it.
~/.cargo/bin/rustfmt --edition 2024 --check <each file you edited>

# 6. whitespace sanity on your diff only
git diff --check
```

All six must pass. Gates 1, 2, 4 and 5 say nothing when they pass; silence is
success. Do not paste gate output into files.

**Do not run `cargo fmt --all --check`.** Verified tonight: it reports ~130
differing files at HEAD on a clean tree. Reformatting them would be a giant
unrelated diff, and treating it as a gate failure would have you chasing
pre-existing breakage all night.

**If you edited `kwon/*.pya`, recompile before gate 3:**

```sh
~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
  compile-from-glyph kwon kwon/reference.pyac
```

Gate 3 compares the committed glyph files against the committed volume. If you
edit glyph files and do not recompile, gate 3 fails.

## The line-number trap

You will be tempted to delete lines with `sed -i '1234d'`. **Do not.** An earlier
session in this repo did exactly that and deleted the wrong row, because an
earlier edit in the same file had already shifted the numbering; the result was a
broken source-link table and a compile failure of
`source gloss atindex does not resolve to a source-link row`.

Rules:

- Edit glyph files **by content**, not by line number. Match the whole row text.
- Prefer `pyac-dictionary` subcommands over hand-editing.
- If you must delete a row, assert the row you found is the row you meant:

```
grep -n 'exact row text' kwon/xx.pya   # confirm, THEN edit
```

- Recompile immediately after any `kwon/` edit and watch for the atindex error.
  It means a definition row references source link index *n* but the entry now
  has fewer than *n+1* source links.
- If an entry had 2 source links and its definition used `hyik` (1), and you
  remove one link, change the definition to `zron` (0).

---

# Task 1 — Re-run and refresh the atom citation audit (safe, high value)

The audit at `software-documentation/notes/atom-citation-audit-2026-12-04.md` says 420 entries have no
citation and no internal form link. It was written against the old
`dictionary/tlut_tyas_*.pya` layout, which no longer exists — the source moved to
`kwon/` shards. So the note's line references are stale.

**Do:** produce a current count and a current list, and update the note's
"Coverage" table and the unlinked-entry section to match the `kwon/` layout.

Approach — do not write a Python script. Two facts verified tonight:

- `export` emits **only** `key` and `words` per entry. It carries no citations, so
  it cannot answer "which entries lack a source link".
- `definition-search` gives keys for a gloss phrase, not citation counts.

So you **will** need to add a subcommand. That is the intended work, not a
workaround.

```sh
# an entry's full record (takes a HYAC key in hex, or a spelling)
~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
  lookup-entry kwon/reference.pyac "hkom tyac"
```

Add a subcommand under `crates/pyac/src/bin/pyac_dictionary/` named for what it
does — `count-entries-lacking-source-link` is descriptive and its words are
already grounded. Follow the shape of the existing `duplicate-groups`
implementation: read the volume with `read_volume`, iterate `volume.entries`,
test `entry.source_links.is_empty()`, print a JSON object with the count and the
first N offending keys.

**Accept:** the new subcommand runs against `kwon/reference.pyac` and prints a
number; the regenerated note quotes that number and names the command. Commit the
subcommand and the note together, because the note cannot be re-checked without
it.

**Do not:** delete entries, add citations, or change any glyph file. This is a
reporting task.

---

# Task 2 — Correct the user-facing docs to the `kwon/` layout (docs only)

Commit `e8cc665` moved authored glyph source from `dictionary/` to `kwon/`, but
`software-documentation/design-specification/` still tells the reader to use `dictionary/` for everything.

**Read this before touching anything — two traps, both verified:**

1. **`src/dictionary/` is a Rust module path, not a data path.** Files like
   `src/dictionary/spelling.rs` are real and correct. Grepping for `dictionary/`
   returns 39 hits that are Rust source paths. **Renaming those breaks the
   build.** Only touch paths that start with `dictionary/` or contain
   `/../../dictionary/`.
2. **`dictionary/reference.pyac` is tracked and works.** It is a git symlink
   (mode `120000`) pointing at `../kwon/reference.pyac`. A clean clone *does* get
   it. Tests using it pass. **Do not change those paths** — there is nothing
   broken about them. `dictionary/reference.idx.pyac` and `dictionary/en/` are
   gitignored build artifacts; leave them alone.

So this task is **docs only**. Do not touch any `.rs` file.

## Edit these docs

`software-documentation/design-specification/QUICK_REFERENCE.md`, `software-documentation/design-specification/development.md`,
`software-documentation/design-specification/pyac-vliw-dictionary.md`, `software-documentation/design-specification/pyash-english-rendering.md`,
`software-documentation/design-specification/pyash-vliw-decode-and-dispatch.md`.

Replace `compile-from-glyph dictionary dictionary/reference.pyac` with
`compile-from-glyph kwon kwon/reference.pyac`, and
`PYAC_REFERENCE_VOLUME=dictionary/reference.pyac` with
`PYAC_REFERENCE_VOLUME=kwon/reference.pyac`.

Also correct `software-documentation/design-specification/pyac-vliw-dictionary.md:30`, which says "64,616 entries"; the
volume has **64,621**.

**Do not edit `software-documentation/design-specification/rust-vliw-verification-ledger.md`.** It is a dated log of
what was run at the time. Rewriting past entries to say `kwon/` would be
falsifying a record.

**Accept:** the commands in the corrected docs actually run. Copy at least
`compile-from-glyph` and one `lookup-entry` from `software-documentation/design-specification/QUICK_REFERENCE.md`
verbatim into the shell and confirm they work. Run all six gates.

---

# Task 3 — Work down the naming-gate violations, mechanically

`crates/pyac/tests/naming_gate.rs` is marked `#[ignore]` because it reports 669
violations. It checks that every content word in a Rust function name appears as
a **complete unique translation** in the dictionary volume.

**Read the gate before starting.** It scans **`crates/pyac/src` only** — verified:
none of the 669 violations are in test files, so test helpers are out of scope
entirely. You cannot reduce the count by touching tests.

Current distribution, verified tonight:

```
165  crates/pyac/src/dictionary
130  crates/pyac/src/bin
 99  crates/pyac/src            (top level)
 54  crates/pyac/src/bin/pyac_dictionary
 53  crates/pyac/src/bin/pyac_dictionary/probes
 29  crates/pyac/src/semantic
 ...
```

The words behind the counts: `sentence` 41, `append` 34, `entry` 32,
`execute` 29, `parse` 26, `signature` 23, `pack` 23, `spell` 22.

**Start with `crates/pyac/src/bin/pyac_dictionary/probes/`** — 53 violations in
probe fixtures. These are diagnostic scaffolding, not the runtime or the
dictionary format, so a rename cannot change bytes in the volume. That is the
safest place to begin and it is a real reduction.

Rules for this task:

- **`lookup-entry` takes a Pyac key, not an English word.** `lookup-entry … parse`
  fails with `failed to parse Pyac key at position 2: 'rse'`. It cannot answer
  "what word means parse". Verified tonight.
- To find a grounded word for a concept, go through the gloss. **The key is
  hex, not decimal** — the JSON prints decimal and every command that takes a key
  parses hex, so convert first or you get `invalid HNUC word`. Verified
  end to end tonight:

  ```sh
  # 1. search definitions for a phrase that states the operation
  ~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
    definition-search kwon/reference.pyac en "convert code into ordinary language"
  #    -> {"matches":[{"key":[3088,43019],"offset":131705}, ...]}

  # 2. convert each decimal number to hex: 3088 -> 0c10, 43019 -> a80b

  # 3. read the record with the HEX key
  ~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
    key kwon/reference.pyac 0c10,a80b
  ```

  Worked example, verified: `convert code` finds key `0c10,a80b`, which is
  `hkom tyac`, whose unique is **decode**. That is how this repo already chose
  `decode` over `render`.

  If `key` returns `"codelets":[]` or `"hasDefinition":false`, the entry did not
  resolve — check your hex conversion before concluding anything.
- **`search-dictionaryEntry … en <word>` finds English surfaces.** Use it to check
  whether a candidate word is already an entry's translation
  (`~/.cargo/bin/cargo run --release --bin pyac-dictionary -- search-dictionaryEntry
  kwon/reference.pyac en wing`). It answers "does this word exist", not
  "what does this word mean".
- The gate does not split compound uniques. `rendered-fat` does not license
  `render`. The whole unique translation must match as one complete value.
- Prefer deleting a helper over renaming it, if it has one call site.
- **Do not touch `crates/pyac-vliw-core/src/`** at all. Not in scope.
- **Do not touch `crates/pyac/src/dictionary/`** until you have finished
  `src/bin/`; that directory is the format layer and a mistake there changes
  bytes.
- Keep `#[ignore]` on the gate. Remove it only when the count reaches zero, and
  only if all six gates then pass without it.

**Stop condition — this task is time-boxed, read carefully.** You will not reach
zero tonight. Do not try. Stop and move to Task 4 when **any** of these happens:

- you have renamed 10 functions, or
- you have looked at 15 functions in a row and found no grounded alternative for
  any of them, or
- you have spent 60 minutes on this task, or
- a rename causes any of the six gates to fail and you cannot fix it in two
  attempts — revert that rename specifically (`git checkout -- <that one file>`
  is acceptable **only** for a file you yourself just edited in this session and
  have not committed; otherwise `git diff` it and revert by hand).

Whichever comes first. Then commit what you have, with the count before and after
in the message, and go to Task 4. **A partial measured reduction is success.**
An unattended agent that grinds this for eight hours and commits nothing has
failed.

**Accept:** `~/.cargo/bin/cargo test --release -q --test naming_gate -- --ignored`
reports a violation count **strictly lower than 669**. Put the before and after
numbers in the commit message. Assertion counts for any test you touched are
unchanged.

If you ran out of time or candidates before reaching a lower count, commit
nothing for this task and say so in the report. A guessed rename is worse than
no rename, and the user has explicitly rejected invented vocabulary three times
in this session.

---

# Task 4 — Documentation reconciliation (the oldest open item)

`software-documentation/notes/roadmap-reconciliation.md` opens by saying the oldest open roadmap item is
**0.4.1.9.8.9 documentation**, dated 2013. That note is now itself stale in
specific, checkable ways. Verified tonight:

- Line 63 says **64,618** entries; the volume has **64,621**.
- Line 137 repeats 64,618.
- Line 158 says "The suite is **mid-refactor and not fully green**"; it is green
  at **627 tests, 54 binaries, 0 failures**.
- Lines 166–175 list 8 failing tests; all of them now pass.

Note: the line numbers above may shift as you edit. Match on the text, not the
number — the same trap as the glyph files.

**Do:** bring that note's factual claims in line with tonight's verified state,
and change nothing else. Keep its structure and its method section. Where a claim
is now verified, say what verified it and how, so the next reader can re-check.

**Do:** rewrite the "Test state at the time of writing" section to describe the
current state honestly, including:

- 627 tests green with `PYAC_REFERENCE_VOLUME=kwon/reference.pyac`
- one `#[ignore]`d gate (`naming_gate`) with 669 known violations, and why it is
  ignored rather than deleted
- the fact that the 8 tests listed at the old baseline now pass

**Do not:** change the roadmap mapping tables' verdicts. Whether 0.4.3.7.9
"language families as default word orders" is achieved is a judgement, not a
count. Only correct numbers, paths, and test states.

**Accept:** every number and test name in the note matches a command you ran
tonight, and you can quote that command.

---

# Do NOT do these

These came up and need the user's judgement. Do not start them.

- **Record-kind renames** (`component`→`atom`, `source-gloss`→`translation`,
  `lexical-form`→`spelling`, `definition`, `surface`). These change bytes in the
  volume across ~664,000 occurrences and require an LFS re-publish. See
  `software-documentation/notes/naming-audit.md` "Open decision".
- **Choosing new unique translations** for any entry not already covered by this
  plan. The user has corrected three wrong guesses already (`annex` is
  territorial, `telic` is not lay English, `wing` is a flight concept).
- **Touching `n:02716453-n` on `plit dvaut`.** It is the one entry citing that
  sense, which is correct per the citations gate.
- **Removing `#[ignore]` from the naming gate** unless the count is zero.
- **Section-level parallel execution** (`software-documentation/notes/parallel-execution-handoff.md`
  items 5–7). Needs shared working memory and cross-backend synchronisation, and
  the note explicitly says not to claim a parallel result without a
  sequential-equivalence test.
- **Any GPU work.** The CUDA cubin is proven on RTX 3060/3090; the shader
  pipeline cache is unproven. Do not claim Vulkan parallel gains.

## If you get stuck

1. Run the six gates. Whichever fails names the problem.
2. `git status` — if the working tree is dirty with a broken change, `git stash`
   is safer than `git checkout`, and tell the user what you stashed.
3. Write what you learned into `/tmp/` and stop. **A clean tree and an honest
   stop beats a broken commit.**

Known pre-existing breakage — do **not** try to fix these, they are not yours:

- `cargo fmt --all --check` fails across ~130 files. See the gate notes.
- `crates/pyac/tests/naming_gate.rs` is `#[ignore]`d with 669 violations. That is
  the work of Task 3, not a bug.
- `dictionary/reference.pyac` is a tracked symlink to `kwon/reference.pyac`.
  `dictionary/reference.idx.pyac` and `dictionary/en/` are gitignored build
  artifacts. Leave all three alone.

## Reporting

At the end, write a short note to `software-documentation/notes/overnight-2026-12-08-report.md` with:
what you changed, the gate results verbatim, the naming-gate count before and
after, and anything you deliberately did not do. Keep it under 16 KB.

Commit that report last, on its own.
