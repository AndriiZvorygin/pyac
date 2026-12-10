# Orientation — read this first, in full, then start

Date: 2026-12-08. Baseline: `ef51169` on `dev-vocab`. 627 tests green.

Every command below was run against this checkout on that date. If one fails,
the repo moved, not the command — check `git log --oneline -5` before concluding
the command is wrong.

## What this repo is, in one paragraph

The compiled core of a general-intelligence operating system: a VLIW instruction
set, its runtime, a multilingual dictionary that lives inside the volume format,
CUDA kernels that run the same core, and the reference implementation everything
is measured against. Rust only. **Rust is normative. A word's identity is its
spelling. The dictionary volume is a build artifact.**

## The four things that cost the last agent the most time

Read these before doing anything. Each one is a real mistake made in this repo,
not a hypothetical.

### 1. Keys are hex, and the JSON prints decimal

`definition-search` returns `{"key":[3088,43019]}` — **decimal**. Every
command that accepts a key parses **hex**. Convert first or you get
`invalid HNUC word: 43019`. `3088` → `0c10`, `43019` → `a80b`.

### 2. `lookup-entry` takes a Pyac key, not an English word

`lookup-entry kwon/reference.pyac parse` fails with
`failed to parse Pyac key at position 2: 'rse'`. To go from an English concept to
an entry, search glosses:

```sh
~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
  definition-search kwon/reference.pyac en "convert code into ordinary language"
# -> {"matches":[{"key":[3088,43019],...}]}  then use hex:
~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
  key kwon/reference.pyac 0c10,a80b
```

Worked: that is `hkom tyac`, unique **decode**.

### 3. Never delete glyph rows by line number

An edit earlier in the same file shifts every number below it. A session did
this and deleted a source-link row instead of the intended duplicate, producing
`source gloss atindex does not resolve to a source-link row` and an unbuildable
volume. **Match on the whole row text.** Then recompile and watch for that error.

**The atindex rule:** a definition row ends `ka do <index-word> pwoh pcat nyif
li`. `<index-word>` is a position into that entry's own source-link rows, 0-based
(`zron`=0, `hyik`=1, `tyut`=2, `tyin`=3). Remove a source-link row and the
indices below it shift; if the definition pointed past the new end, move it down.

### 4. `cargo fmt --all --check` fails on ~130 files at HEAD

It is not a usable gate. Do not run it and do not reformat the tree. Check only
the files you edited:

```sh
~/.cargo/bin/rustfmt --edition 2024 --check <file>
```

## Commands that actually work

```sh
cd ~/pyac/pyac
CARGO=~/.cargo/bin/cargo          # bare `cargo` is NOT on PATH

# rebuild the volume from glyph source (after any kwon/ edit)
$CARGO run --release --bin pyac-dictionary -- \
  compile-from-glyph kwon kwon/reference.pyac

# read one entry by spelling (atoms and compounds both work)
$CARGO run --release --bin pyac-dictionary -- \
  lookup-entry kwon/reference.pyac "hkom tyac"
$CARGO run --release --bin pyac-dictionary -- \
  lookup-entry kwon/reference.pyac gyin

# find entries by English surface
$CARGO run --release --bin pyac-dictionary -- \
  search-dictionaryEntry kwon/reference.pyac en wing

# find entries by definition text
$CARGO run --release --bin pyac-dictionary -- \
  definition-search kwon/reference.pyac en "an addition that extends a main building"

# duplicate unique translations (takes the SOURCE DIRECTORY, not the volume)
$CARGO run --release --bin pyac-dictionary -- duplicate-groups kwon

# every entry with its English forms
$CARGO run --release --bin pyac-dictionary -- export kwon/reference.pyac

# check, don't change
$CARGO run --release --bin pyac-dictionary -- verify kwon/reference.pyac
```

Add `2>/dev/null` and pipe through `| head -c 400` on JSON output; a bare
`definition-search` on a common word returns megabytes.

## The gates — run these before every commit

```sh
cd ~/pyac/pyac
CARGO=~/.cargo/bin/cargo

# suite with the real volume; silent on success
PYAC_REFERENCE_VOLUME=kwon/reference.pyac $CARGO test --release -q 2>&1 \
  | grep -E "FAILED|^error"

# glyph source -> volume is byte identical to the published volume
$CARGO test --release -q --test dictionary_gates \
  glyph::the_glyph_source_recompiles_to_the_published_volume

# volume -> glyph source reproduces every committed file
$CARGO test --release -q --test dictionary_gates \
  parts::apportioning_the_volume_reproduces_every_committed_file

# benches and examples; `cargo test` does not build these
$CARGO build --release --all-targets -q 2>&1 | grep -E "^error"

# whitespace
git diff --check
```

If you edited `kwon/*.pya`, recompile **before** gate 3 or it fails on a stale
volume.

## Where things are

```
crates/pyac-vliw-core/   the ISA. no_std. codelets, storage, word codec.
crates/pyac/             dictionary reader/writer, glyph compiler, CLI.
crates/gpu/cuda-kernel/  the proven device path.
crates/gpu/shader/       builds; pipeline cache unproven — do not claim gains.
kwon/                    authored glyph source (the real source of truth).
  kwon/*.pya             two-char prefix shards: entry `gyin` -> gy.pya,
                         entry `plit dvaut` -> pl.pya. Long keys get own files.
  kwon/SOURCES.md        what each citation dataset is.
  kwon/reference.pyac    the compiled volume (build artifact, ~75 MB).
software-documentation/       all project documentation.
  design-specification/       the normative specs (was docs/). Still says
                              `dictionary/` for some paths — `kwon/` is correct.
  notes/                      design notes and handoffs. Several are stale.
  suggest/                    articles and suggestions (captured → sorted → actioned).
  minds/                      LLM model profiles and benchmarks.
```

## Vocabulary discipline

An entry's **unique translation** is its canonical English gloss. Rules that
have been agreed and enforced:

- **One concept sense, one entry.** Two entries citing the same WordNet sense is
  a duplicate and a gate failure.
- **Atoms carry the general sense; compounds carry the specific one.** A compound
  must not cite its own atom's sense.
- **Grammar words get short plain-English uniques**, not linguistics jargon:
  `wi`=all, `la`=that, `fo`=ending, `tau`=still, `tfeh`=goal.
- **Never invent vocabulary.** If a task needs a new English word, that is a
  human decision. Three guesses were made and corrected in the last session
  (`annex` is territorial not architectural, `telic` is not lay English, `wing`
  is a flight concept).

## What is currently in flight

- `software-documentation/notes/overnight-plan-qwen4-iq4.md` — the plan this session should follow.
- `crates/pyac/tests/naming_gate.rs` is `#[ignore]`d with **669 known
  violations**. It scans `crates/pyac/src` only; no test files. Removing the
  `#[ignore]` is the goal, not a step.
- Record-kind renames (`component`→`atom` etc.) are **deferred**: ~664k
  occurrences, needs an LFS re-publish, and a human decision.

## Conventions

- Files under 16 KB in `crates/`. Split by concern; keep assertion counts equal.
- Commit trailers (see `scripts/model-id.sh`, `scripts/token-usage.sh`).
- One concern per commit.
- `scripts/agent-audit.sh` reports files over the size limit.

## The rule that matters most

**Do not destroy uncommitted work.** Never `git checkout` or `git stash` to
discard changes you did not make. If the tree is dirty and you did not dirty it,
stop and say so. A clean tree and an honest stop beats a broken commit.
