# AGENTS.md

Orientation for an agent working in this repository. Read this first. It exists
so a session here stays focused on the Rust implementation and does not wander
into the JavaScript project this was extracted from.

**If you have not worked in this repo before, read
[`software-documentation/notes/ORIENTATION.md`](software-documentation/notes/ORIENTATION.md) first.** It is 7 KB against this
file's 25 KB and it front-loads the four traps that have actually cost sessions
time here (hex keys, `lookup-entry` taking a Pyac key not a word, deleting glyph
rows by line number, and `cargo fmt --all --check` being unusable). Come back to
this file for the full authority map.

## What this repository is

The **compiled core of a GI-OS** — a general-intelligence operating system — and
nothing else. Concretely:

- the VLIW instruction set and its execution runtime
- the multilingual dictionary that lives inside the volume format
- the device kernels (CUDA) that run the same core
- the reference implementation that the rest of the system is measured against

Rust only. There is no JavaScript here by design, and none should be added.

## The one sentence that keeps you oriented

> **Rust is normative. A Pyac word's identity is its spelling. The dictionary
> volume is a build artifact.**

Everything below follows from those three.

**Critical for agent interfaces:** When working with JSON output or sentence representation, read [`software-documentation/design-specification/pyash-english-rendering.md`](software-documentation/design-specification/pyash-english-rendering.md) first. It defines the exact structure for representing Pyash English sentences in JSON — no invented fields like "forms" or "type": "ryan". Sentences use actual case markers (`as`, `ob`) as top-level keys, verbs map directly to noun classes, and mood is always separate.

## The three rules

### 1. Rust is normative

`software-documentation/design-specification/parity-gate.md` declares the authority map for the whole project: the Rust
implementation is the reference, and the historical JavaScript interpreter is
**out of scope and not a conformance target**. If you are comparing behaviour
against a JavaScript file in the `pyash` checkout, stop — that comparison is
backwards.

Corollary: `pyac-vliw-core` is `#![no_std]` on purpose. It compiles for the host,
for `nvptx64` (CUDA), and for `spirv`. Dropping `no_std`, or adding a `std`-only
dependency to the core, silently makes the device targets unbuildable. The
`gpu_parity_shape` test guards this.

### 2. A word's identity is its spelling

An entry in the dictionary may carry several references at once:

```
srim  (signature)
  wordnet     Open English WordNet 2025   n:06646237-n
  wiktionary  en_all_nopic_2026-08        signature
  sumo        WordNet 3.0 mapping         Signature
```

**None of those is the identity.** WordNet sense ids renumber between releases —
the volume already holds ids from two different WordNet generations — so they are
citations, never keys. The Pyac spelling is the key. `kwon/SOURCES.md` has
the full account.

This also means: never build a lookup keyed on a sense id, a SUMO concept, or an
English surface. Those are attributes of an entry, not names for it.

### 3. The volume is a build artifact

`kwon/reference.pyac` is a reproducible build artifact committed as a regular
Git binary blob. It is about 67 MiB, below GitHub's 100 MiB per-file limit; keep
it out of Git LFS. Older commits may still contain historical LFS pointers. A
clean checkout regenerates the volume from the committed glyph source:

```sh
cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon kwon/reference.pyac
```

The source ships as a flat glyph tree: `hze2t.pya` (profile), two-character
prefix shards (`hr.pya`, `hn.pya`, etc.) grouped by identifier prefix, and
root-level `<verb>.pya` files for operations whose verb stem is longer than two
characters. Two-char-named operations are merged into their corresponding shard.
The profile and shards are the authored source; the volume has no manifest or
external layer-list dependency. `apportion` renders a volume back into exactly
these files, and `compile` reads the directory.

The glyph records use `wo <key> na hwus ksuh` to declare an entry, followed by
`wo <key> na <value> <case> … hwus li` records. `encode_sentence` parses each
sentence; `source/glyph.rs` groups those sentences into entries. Rendering the
glyph source, compiling it, and rendering again reproduces the volume byte for
byte (`dictionary_gates::glyph::the_glyph_source_recompiles_to_the_published_volume`).

The glyph source states the entries and nothing derived. It carries no table of
contents, no index, and no entry count: those are functions of the entries and the
compiler rebuilds them. Writing them would restate what the source already says.

The source-to-volume direction is byte-identical to the published volume, and
`crates/pyac/tests/dictionary_gates/source.rs` is the gate on it. The reverse
direction is also gated: apportioning the volume must reproduce every checked-in
glyph file. If either stops being identical, that is a defect, not a reason to
relax the test.

The byte comparison uses the published volume included in a clean checkout. The
source also parses and compiles at full scale from the checked-in files, so a
clone can check the self-hosting path.

Only tests that compare against the published volume skip when it is intentionally
absent. Do not turn those skips into failures; a source-only build must still work.

Operation files are named by signature verb. A dispatch record's subject is its
owning entry key, which can differ from the verb. The assembler checks the file
name against the encoded signature, then reattaches records by owner key.

## Layout

```
crates/pyac-vliw-core/    the ISA. no_std. codelets, programlets, storage,
                          literals/vectors, the word codec.
crates/pyac/              dictionary reader/writer, source parser, glyph parts
                          apportioner/compiler, catalog parser, IWSP evaluator,
                          CLI.
crates/gpu/shader/        SPIR-V kernel. Builds; pipeline cache unproven.
crates/gpu/cuda-kernel/   PTX/CUDA kernel. The proven device path.
crates/gpu/worker/        GPU runtime service: HTTP execute API.
container/                image builds. See `container/pyac-vliw-runtime/`.
kwon/                   authored glyph source (.pya files).
software-documentation/   all documentation: design-specification/ (the
                          normative specs this code implements), notes/
                          (design notes and handoffs), suggest/ (articles and
                          suggestions), minds/ (model profiles and benchmarks).
```

The shader and CUDA kernels are `exclude`d from the workspace, not members: they
only build for their own targets, so a host `cargo build` would try to compile
them for x86 and fail. The worker *is* a member, because its binaries are host
binaries.

## Commands you will actually use

```sh
cargo build --release
cargo test --release                       # green with no volume present

# the dictionary cycle
cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon /tmp/v.pyac
cargo run --release --bin pyac-dictionary -- verify  /tmp/v.pyac
cargo run --release --bin pyac-dictionary -- decode-to-glyph  /tmp/v.pyac /tmp/v.pya
cargo run --release --bin pyac-dictionary -- search-dictionaryEntry /tmp/v.pyac en "signature"

# regenerate glyph files from a live volume edit
cargo run --release --bin pyac-dictionary -- apportion-to-glyph /tmp/v.pyac kwon

# with the real volume, run the full-strength gates
PYAC_REFERENCE_VOLUME=kwon/reference.pyac cargo test --release
```

`compile` (source → volume) and `apportion` → `compile` (volume → source → volume)
are **both** byte-identical to the input. Two independent round trips; a change
that breaks either is a real defect. There is no JSON form of the dictionary.

## The device path

Only the CUDA cubin is proven. The build host needs Docker, CUDA 12.8 `ptxas`,
and `nightly-2026-08-15` with `rust-src`, `llvm-tools`, and
`llvm-bitcode-linker`. The script compiles locally and packages the fresh
artifacts into the image:

```sh
bash container/pyac-vliw-runtime/command/build-and-deploy.sh --deploy --host mriczo
bash container/pyac-vliw-runtime/command/parity.sh
```

This reloads the Pyac VLIW service independently; Housekeeper remains running.
The parity script sends its probes through Housekeeper to the reloaded worker.

Verified on an RTX 3090: loads the cubin in 0.13 s at startup, `1 plus 1` returns
`2` from the kernel. **Vulkan is not a supported backend** — the shader compiles
and its memory model is validated, but the pipeline cache does not work and has
never been demonstrated. Do not claim otherwise.

Production rule that applies to the image: compile artifacts at **build** time,
never at service startup, and keep startup under 60 seconds.

## Where things are specified

| question | document |
|---|---|
| the instruction set | `software-documentation/design-specification/27-pyash-vliw-isa.md` |
| the volume format | `software-documentation/design-specification/pyac-vliw-dictionary.md` |
| the pack + catalog pair | `software-documentation/design-specification/pyac-vliw-database.md` |
| decoding and dispatch | `software-documentation/design-specification/pyash-vliw-decode-and-dispatch.md` |
| which implementation is authoritative | `software-documentation/design-specification/parity-gate.md` |
| where the vocabulary's evidence comes from | `kwon/SOURCES.md` |
| how to work the vocabulary (for agents) | `skills/pyac-vocabulary/SKILL.md` |
| how to build, deploy, measure, and roll back the CUDA worker | `skills/vliw-gpu-deployment/SKILL.md` |
| what the GUARD self-improvement paper means here | `software-documentation/design-specification/guard-integration.md` |
| Pyac grammar: cases, type markers, compositional case grid | `software-documentation/design-specification/pyac-grammar-reference.md` |

`skills/` is plain Markdown in the repository, not a plugin format. Read
`skills/README.md` for the index; it works under any harness, or by hand.

Start with the ISA. It is normative and everything else follows from it.

## Running checks without burning the context

The full suite takes about four minutes and prints roughly 40 KB. Most of that is
noise, and an agent that reads it pays for every byte.

```sh
cargo test --release -p pyac-vliw-core       # 0.6 s, 17 KB — the core and the ISA
cargo test --release -q                      # 10 KB instead of 40 KB
cargo test --release --test dictionary_gates glyph::the_glyph_source_recompiles_to_the_published_volume
```

Gate the expensive ones only when they can fail: the dictionary gates need
`PYAC_REFERENCE_VOLUME` set and skip otherwise, so a plain `cargo test` is not
running them at all. Say which gates you ran rather than implying the full suite.

`decode` produces a large source file. Pass an output path (`decode <volume>
out.pya`); with no path it writes to stdout, so `decode … > file` is correct
but `decode … | head` is not — it fills the transcript with half a vocabulary.

## Traps that have already cost time

- **Sense ids are not keys.** See rule 2. An `n:…` id moves between WordNet
  releases; a spelling does not.
- **A keyword between two lowercase words is usually a bad bulk rename.** Names
  like `grammatical_case` and `noun_class` are live vocabulary; do not "fix" them.
- **The source writes case-then-value; the volume writes value-then-case.** Reading
  one as the other parses nothing and reports nothing.
- **Operation cases are suffixes.** A signature's noun class contains type roots
  only; grammatical case words follow it and never occur inside the type.
- **`ve` runs are decimal first.** `10590` is a number, not an oversized hex
  literal. `0x`-prefixed values are hex.
- **A module body in `src/bin/` is not a binary.** `pack_validation.rs` is
  included by `vliw_runtime.rs` through `#[path]`; hence `autobins = false`.
- **Name identifiers in English.** Pyac spelling belongs in a doc comment. An
  operation argument is fully described by `case_type` (its noun class and case);
  do not add separate labels or explanations that repeat the signature clause.
- **Function names must be at least a phrase describing what they do.** Single
  verbs like `compile`, `decode`, `parse` are too generic. Use descriptive names
  like `compile_from_glyph_source`, `decode_to_english`, `parse_glyph_pyac`.
  The name should make the input/output or purpose clear without reading the
  implementation.
- **Every English word that names a vocabulary concept carries its Pyac compound
  at first use in the file.** One comment, next to where the word first appears:

  ```rust
  /// **examine**, Pyac key `hzi7n` (`pyash dict from pyac hzi7n`): *"consider in
  /// detail and subject to analysis"*.
  pub fn examine(...)
  ```

  A word with no entry is not a name yet. `render` was chosen by eye; the volume
  carries 11 senses of it and none is the operation, so it is now `decode`
  (`hkom tyac`, *"convert code into ordinary language"*). Check a candidate with
  `vocab_suggest` in the `pyash` checkout, and when you want the compound that
  *means* a thing rather than the atom near it, search **glosses**, not surfaces.
- **`cargo test` does not build benches or examples.** `cargo build --release
  --all-targets` and `cargo bench -p pyac --no-run` are separate checks, and a
  renamed field will sit broken in a bench for a long time otherwise.

## What not to do

- **Do not reach into the `pyash` checkout to "fix" this repository.** It is a
  sibling, not a dependency. If something is missing here, add it here. The
  authoritative source for vocabulary, grammar cases, and word identities is
  this repo's dictionary volume (`kwon/reference.pyac`) and glyph source
  (`kwon/*.pya`). Use `pyac-dictionary lookup-entry`, `search-dictionaryEntry`,
  and the Rust tooling to resolve any question about a word or case. The
  grammar reference at `software-documentation/design-specification/pyac-grammar-reference.md` is derived from this
  repo's data and should be kept in sync when dictionary entries change.
- **Do not add JavaScript.** Not a helper script, not a test harness. The point of
  the extraction is that the core is Rust and stays Rust.
- **Do not write Python or bash scripts for dictionary operations.** Use the Rust
  tooling in `crates/pyac/src/bin/pyac_dictionary/`. Tools like `fix-root-words`,
  `fix-grammar-unique`, `compile`, `verify`, etc. are the normative way to work
  with the dictionary. Writing ad-hoc scripts violates rule 1 (Rust is normative)
  and creates maintenance liabilities.
- **Do not vendor a corpus.** References are citations; `kwon/SOURCES.md`
  explains resolution. A dataset that requires downloading bytes to build does not
  belong.
- **Do not relax a byte-identity gate** to make a change pass. Both round trips
  exist to catch silent corruption; an approximate match would hide exactly the
  defect class they were written for.
- **Do not widen the verb or crate surface without a parity target.** More code is
  not more capability.
- **Do not let a file grow past 16 KB.** See "Keep every file under 16 KB".
- **Do not give an atom a compound-specific unique translation.** Atoms carry
  the general sense; compounds carry the specific one. If you are about to set a
  unique translation on a single-word entry that narrows it to a particular
  context, stop — that specificity belongs in a compound. The `citations` gate
  enforces this: two unrelated entries citing the same WordNet sense is a data
  error. Repeated violations have required manual audit passes and caused compile
  failures when incorrect citations were removed without checking atindex
  references. See `skills/pyac-vocabulary/SKILL.md` section "Unique translations:
  atoms vs compounds" for the full rule.

## Keep every file under 16 KB

A source file in `crates/` stays under **16 KB**. At `a1884ad` every file in
`crates/` met this; it is a standing rule, not an aspiration. When a file grows
past it, split by concern — `pack_execution.rs` was 63 KB and became an entry
point with eight modules grouped by what they exercise; `reader.rs` split into
entry reads, index lookups, legacy index paths, and opening a volume.

The reason is reviewability. A 100 KB file cannot be read in one pass, so a
reviewer sees whatever the diff shows and takes the rest on trust. That is the
condition under which a weakened test or a gutted function survives review — the
defect class this repository has already had to audit for. Splitting also keeps a
module's constants next to the code that uses them, which is why
`pack_execution`'s thirty codelet fixtures stay local rather than in a shared
file.

Two consequences that are easy to get wrong:

- **Tests count.** The largest offenders were test modules, because a long list of
  `#[test]` fns feels like one subject. Group them by the feature they exercise.
- **A split must not move the assertions anywhere they stop running.** After a
  split, the assertion count for the affected tests is unchanged. A move that
  loses assertions reads as a deletion to any history audit.

`scripts/agent-audit.sh` reports every file over the limit. Run it before
committing a large change.

## Minimize parallel flows, maximize code reuse

When a task requires the same logic in multiple places, extract it into a shared
function or module rather than duplicating the code. The recent dictionary
violations work demonstrated this: fixing entries with multiple unique translations
required the same search-and-replace logic across multiple source files, and the
violations report needed to share the same parsing logic as the fix tool.

**Rules:**

1. **One implementation, multiple call sites.** If you find yourself writing the
   same loop, pattern match, or data transformation twice, stop and extract it.
   The second copy is a defect waiting to diverge from the first.

2. **Use the existing library.** The `pyac` crate already has parsers, volume
   readers, and constraint checkers. Before writing new logic, check if the
   library already provides it. The dictionary tools should reuse
   `dictionary_constraints::check_*` functions rather than reimplementing them.

3. **Rust binaries are not throwaway scripts.** Even one-off tools should use the
   project's standard libraries, error handling, and testing patterns. A tool that
   is written in Python or uses ad-hoc parsing is a maintenance liability and a
   violation of rule 1 (Rust is normative).

4. **Report and fix share logic.** A violations report and a fix tool for the same
   constraint must use the same underlying detection logic. If the report says
   "entry X has two unique translations" and the fix tool keeps the first one, they
   must agree on what "first" means and how to identify the entry.

5. **Test the tool, not just the data.** A tool that fixes dictionary entries must
   have tests that verify it produces the correct output. The test should use the
   same constraint-checking functions the tool uses to fix, so they cannot drift.

The goal is a codebase where a constraint is checked in one place, fixed in one
place, and reported in one place — and all three use the same logic.

## Scope discipline

Do the work that was asked, in this repository. If a prerequisite turns out to be
missing and lives in `pyash`, say so and stop rather than importing a subtree.
The extraction is deliberate and narrow; keeping it narrow is the work.

**For vocabulary and grammar questions**, use these sources in order:
1. `pyac-dictionary lookup-entry kwon/reference.pyac "<spelling>"` — full entry (a Pyac **spelling**, e.g. `"hkom tyac"`; an English word fails with `failed to parse Pyac key`) with definition, unique translation, lexical forms, and source links
2. `pyac-dictionary search-dictionaryEntry kwon/reference.pyac en "<term>"` — find entries by English gloss
3. `kwon/*.pya` glyph source — the authored ground truth before compilation
4. `software-documentation/design-specification/pyac-grammar-reference.md` — quick-reference for cases, type markers, and the compositional grid (derived from this repo's data)

Do not consult the `pyash` checkout for word identities, case names, or grammar
data. This repo's dictionary volume is the source of truth; the sister repo is
derivative.

## Red, then green

Write the failing test before the implementation. Reading the source and reasoning
about what it "should" do produces confident, wrong conclusions; running it does
not. When you are unsure whether something is possible, the cheapest experiment is
a `#[test]` or a throwaway example that calls the real API and prints the real
error — not another pass over the code.

The order is: state the claim as an assertion, run it, watch it fail for the
reason you expect, then make it pass. A test that has never been red has not been
shown to test anything. If the failure is not the one you predicted, the
prediction was wrong and that is the finding.

## Commit when a change is done

A major change is not finished until it is committed. Leaving a finished change
uncommitted in the working tree means the next session sees two unrelated changes
mixed together and cannot tell which tests belong to which. After a significant
change that passes its gates — a format change, a rename that touches many files,
a doc reconciliation — commit it with a message that states the *why*, and keep
unrelated changes in separate commits.

Before committing a change that touches the ISA, the volume format, or the word
codec, run the full suite with a real volume:

```sh
cargo test --release
PYAC_REFERENCE_VOLUME=kwon/reference.pyac cargo test --release
```

### Sign the commit with the exact model that wrote it

Every agent commit carries the model that produced it, not a generic bot name. The trailer format depends on which harness is running:

**CommandCode harness:**
```
Co-authored-by: CommandCodeBot <noreply@commandcode.ai>
Signed-off-by: <exact model id, e.g. gpt-6-luna>
```

**DeepSeek harness:**
```
Co-authored-by: <exact model id, e.g. qwen4-35b-a3b-ud-iq4-xs>
harness: deepseek <version, e.g. 0.2.2-rc.5>
tokens-used: <total> total = <in> in / <out> out / <cache-read> cache-read
```

`Co-authored-by:` names the model that **wrote** the code. When a teacher session
supervises a student's work, the teacher signs off by amending the commit with two
more trailers:

```
Signed-off-by: <teacher model id>
teacher-tokens: <total> total = <in> in / <out> out / <cache-read> cache-read
```

A commit made with **no teacher** carries only `Co-authored-by:` — the
`Signed-off-by:` and `teacher-tokens:` lines appear only when a teacher session
actually supervised the run. The `teacher-tokens:` trailer is what makes the
teacher:student split readable from git history, not just from session logs.

**Pi harness:**
```
Co-authored-by: <exact model id>
harness: pi <version>
Signed-off-by: <exact model id>
```

The `harness:` trailer identifies which runtime produced the commit. The harness alone cannot answer "which commit did this model write", and a repo-wide audit that asks *did an agent weaken a test* needs that answer per commit. An audit that can only bucket "harness" against "human" must fold every untrailered commit into one author, which makes a specific model's work indistinguishable from the human's. That is not hypothetical: it is why the first sabotage audit of this repository could not separate the two, and had to be re-run assuming the opposite.

Write the model id exactly as the runtime reports it. Do not abbreviate it, do not write `agent`, and do not reuse another model's id. If the model that produced the change is unknown, say so in the trailer rather than guessing.

Use `scripts/model-id.sh` to read the model id:

```sh
scripts/model-id.sh            # deepseek/deepseek-v4.1-flash
scripts/model-id.sh --trailer  # Signed-off-by: deepseek/deepseek-v4.1-flash
```

It reads the model recorded on the last assistant turn in the session log, and it exits non-zero rather than emit a guess — a caller that commits must propagate that failure, never sign anyway.

Use `scripts/token-usage.sh` to read the token consumption for the commit:

```sh
scripts/token-usage.sh --trailer   # tokens-used: <line>, scoped since last commit
scripts/token-usage.sh --all       # whole session instead
```

By default it reports only the turns **since the last commit** (the HEAD
timestamp is the marker), so each commit's trailer carries what that commit's
work consumed. It reads the `usage` block on every assistant message in the
DeepSeek session log (`~/.dsh/sessions/<project>/<session>/session.v4.jsonl.zstd`)
and reports input, output, and **cache-read** tokens. Cache reads are the bulk
of real consumption — roughly 50× fresh input this session — so they are always
reported, never folded into input. The per-record `totalTokens` field is the
context size at that turn, not a per-turn sum; adding those across turns
double-counts and the script deliberately ignores it. Like `model-id.sh`, it
exits non-zero rather than emit a guess.

Two traps it exists to avoid:

- **`~/.commandcode/config.json` is not the answer.** It holds the configured
  default, which stops matching the active model as soon as `/model` is used.
  `cmd config get model` reads that file and therefore reports the wrong model.
- **A model cannot read its own id by introspection.** Asking the model is not a
  source. The session log is.

The session log is the right source because sessions switch models often: the
session metadata records only the model the session *opened* with, while every
assistant turn carries the model that produced it. The script reports the last
one, which is the model writing now.

`scripts/model-id.sh` is committed with this rule. A commit procedure that depends
on a script is only reproducible if the script is in the repository, so a change
that adds or depends on a helper script must add the script in the same commit.

### The tokens-used trailer is hook-enforced

A `prepare-commit-msg` hook (committed as `scripts/prepare-commit-msg`, installed
by `scripts/install-hooks.sh`) appends the `tokens-used:` trailer automatically to
any commit whose message carries a `harness:` trailer — i.e. every agent commit in
a clone where the hook is installed. Human commits without a harness trailer are
left untouched. Install it once per clone:

```sh
scripts/install-hooks.sh
```

The hook reads the same session log as `scripts/token-usage.sh` and skips silently
if the script is missing or fails, so a broken install never blocks a commit.
