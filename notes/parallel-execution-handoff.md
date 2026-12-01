# Design handoff — parallel execution

Date: 2026-11-30. Baseline: this repo (`~/pyac/pyac`), Rust-only compiled core.
Written after reviewing `docs/27-pyash-vliw-isa.md` (§5.2), the shader
(`crates/gpu/shader/src/lib.rs`), the worker dispatch, and the programlet
executor. This is the accepted implementation plan; the ISA document remains
normative for encoding and sentence semantics.

Implementation status: the counted-loop projection slice remains implemented.
The core now also has structural binding/version identities, a bounded sentence
normalizer, a stable dependency-wave builder, and a caller-scratch runner for
flat local scalar actions. The normalizer uses frame/slot identities rather
than spellings, treats accumulator `plus`/`subtract` as destination reads when
`source` is absent, and treats `atindex` as contextual. A three-action packet
test checks the two independent first-wave actions and compares the scheduled
scalar handlers with source-order execution.

The interpreter now has a caller-scratch entry point that schedules maximal
leading runs of at least two supported local scalar actions into dependency
waves. The CUDA programlet and section kernels use this entry point. Execution
inside each wave is still serial, so this is scheduler integration and parity
coverage, not lane-parallel sentence execution. Unsupported actions continue
through ordinary dispatch. The 768x768 projection remains the actual
thread-parallel fast path and matches CPU output bit-for-bit.

The integrated scheduler path has now passed the Housekeeper-routed CUDA parity
probe on an RTX 3090: the scalar baseline returns `2`, and the independent-write
then dependent-write programlet returns `7`, matching the CPU results. A clean
build from revision `29d0a7e0e42272b581487650833f6ab4d955f6f4` produced cubin
SHA-256
`91a10c7a981132322ed50249577ca4d08069f73d97eab526c6d73b34d6518f33`; the
service loaded it in 0.11 s. The existing 768x768 projection canary passed with
3.43 ms median CUDA-kernel time versus 19.73 ms CPU time; Housekeeper end-to-end
time was 1.79 s, so that result demonstrates device parity and kernel timing,
not an end-to-end speedup.

Conditional write-set unions, effect-channel derivation, parallel workers per
ready wave, lane-level section scheduling, and inter-procedural call summaries
remain open. In particular, the CUDA parity result confirms that the integrated
path preserves the sequential result; it does not demonstrate concurrent
execution among ready sentences.

## What is parallel today

Three execution modes, three different grains:

| mode | grain | threads | status |
|---|---|---|---|
| `execute_pyac_pack` | one thread per codelet group | `threads(64)` | works |
| `execute_pyac_programlet` | **one** invocation runs the whole thing | `threads(1)`, guards `invocation.x != 0` | strictly sequential |
| `execute_pyac_sections` | one active lane per section (≤64) | `threads(64)`, only `x % 64 == 0` survives | works, but 63/64 lanes idle |

So: sections are parallel *across* sections. Every section body, and any
single-programlet packet, is sequential inside.

The dataflow model in §5.2 is explicitly labelled **target contract, not
implemented**: "the ready-work queue described below is the target model, not
the implemented one." The new core planner supplies structural identities,
read/write nodes, and static ready waves, but it is not yet the concurrent
runtime queue described by that contract. Normalization step 4 now exists for
the bounded flat-action subset; unsupported operations become opaque and keep
source order.

## The agreed model (from this design session)

- **Cases carry semantic roles; the operation determines memory access.**
  `DESTINATION` names an output and `NOMINATIVE` declares a binding only in a
  declaration sentence. `SOURCE`, `ACCUSATIVE`, `INSTRUMENTAL`, and other
  operand roles are reads when they name values. Sequence `jlah` (`fromindex`)
  and `fwuh` (`toindex`) are both read bounds/registers; `pwoh` (`atindex`) is
  contextual and does not by itself name a memory access. `LOCATIVE` can select
  a vector lane, including the current loop index. The analyzer must normalize
  each operation's actual signature before deriving effects. `c3` was a
  placeholder and is gone.
- **Identity is structural, not spelling.** A local's identity is its frame
  slot plus version, never its spelling. Two variables both spelled `x` in the
  same region are the *same* identity, so one clobbers the other — that is the
  case the compiler must reject. Shadowing in distinct scopes is fine, and many
  readers of one writer is fine. This is the rule that prevents harmful lazy
  naming without banning harmless reuse.
- **SSA is the scheduled form, not the source form.** Authors keep descriptive
  names; the compiled form carries dense numeric ids per version. A name table
  travels with the volume so `decode` still reproduces descriptive names — the
  readable round trip is a hard property of this repo, so an all-numeric
  artifact without the table is not acceptable.
  - Dense ids must not be bare numbers: a bare number is already a literal
    (`do <digits>`), so a numeric reference needs its own marker. That is a
    deliberate grammar decision, not an accident of "we ran out of words".
- **Concurrency is inferred, never declared.** No tense, aspect, or mood is
  overloaded to mean "safe concurrent". The vocabulary lesson from `sric`
  ("ceremony" used as "result") applies: a word that means one thing in the
  dictionary must not mean another thing to the runtime.
- **Conditionals are atomic.** The form is
  `<boolean> conditional <if-true> else <if-false> <mood>`, with `fe` (return)
  typically a separate sentence at the end. Both branches sit inside one sentence,
  so they are mutually exclusive **by construction** and their writes cannot race.
  The conditional's write set is the union of both branches' writes and the unit
  is one ready-queue entry. No dominance or post-dominance analysis is needed.

Note on `do`/`tu`: these are the same mood in two surfaces — `tu` is the glyph
form (`htim`, deontic mood) and `do` the English Pyash form. `do` is also the
16-bit number opener (`0x327e`), so in a record that opens a numeric literal the
two readings collide. Keep the surface distinction explicit when documenting the
conditional's mood.

## Work items

### 1. Read/write sets from the case table (prerequisite for everything)

Implement normalization step 4: for each sentence, emit

```
read  = { identity, … }
write = { identity, … }
```

derived from the sentence's typed case roles and operation signature. In
particular, `toindex` is a read bound, not an output; `destination` is the
output case. `fromindex` is a loop-register read, and a `locative` current-loop
index can qualify a destination vector write by lane. Ten fields max per
sentence means the flat walk is cheap.

- Output location: derive at load/execute time so the `.pyac` volume is
  unchanged and stays byte-identical. Only serialise into the volume if
  profiling shows re-derivation is too slow, and then it is a v8 format change
  with both round-trip gates updated.
- Must survive encode→decode unchanged; the identity must not depend on
  addresses, allocation order, or timestamps.

**Implemented for the bounded subset:** case effects resolve to runtime frame
slots and writes receive sequential versions. Tests cover Sequence `fromindex`
and `toindex` reads, contextual `atindex`, accumulator destination reads,
structural slot identity, and versioned packet normalization. The generic wave
builder rejects duplicate writers to one version and unfulfilled reads.

**Still needed:** operation-by-operation coverage for vector, storage, and
control forms, plus an execution-time binding export that is called from the
main interpreter.

### 2. Single-writer enforcement, control-aware

Enforce "at most one writer per reference per execution". The generic wave
builder rejects duplicate writes to one version. Source writes to a mutable
slot receive distinct versions and are ordered by WAW edges. Conditional
exclusivity and branch write-set union are not implemented yet; such actions
must remain opaque and sequential.

- Reject: two writers in the same dependency region with no ordered effect.
- Permit: multiple readers; shadowing across scopes; both branches of one
  conditional writing the same name.
- **Return policy decision:** one terminal `fe` per flat routine. Branches
  return values to the join; early or multiple `fe` sentences require explicit
  control-flow lowering. The bounded action runner accepts only a caller-selected
  region of action sentences and does not yet validate the whole routine's
  return structure.

### 3. Counted-dependency scheduler

Runtime state per invocation:

```
ready          : sentence ids
pending_reads  : sentence → count of unfulfilled reads
waiters        : identity → sentences blocked on it
claimed_writes : identity → sentence (WAW guard)
fulfilled      : identity → bool
```

Admission: every read fulfilled **and** `write_set ∩ claimed_writes == ∅`.
On completion: mark writes fulfilled, release claims, decrement dependents,
push any that reach zero. Claiming must be **atomic** — a single scheduler
thread or a compare-and-set per identity; check-then-act reintroduces the race
being removed.

Full hazard set: RAW (wait for producer), WAW (one writer), WAR (reader before
overwriter). SSA-style versioning removes WAW and WAR, leaving only RAW.

**Implemented as a bounded wave plan integrated with the interpreter:**
caller-owned scratch holds the normalized graph and waves. The CPU opt-in
entrypoint and CUDA programlet/section path consume those waves through the
existing scalar action handlers. End-to-end tests compare the integrated
programlet result with source-order execution. The wave consumer remains one
thread; concurrency among ready actions and effect-channel derivation are
still needed. Ordered-channel and opaque-barrier graph tests cover the generic
planner, but no language case currently derives a channel.

**Parity gate passed:** the Housekeeper-routed `parity.sh` checked both the
scalar baseline and dependency-wave fixture against CPU on an RTX 3090. Replace
serial wave consumption with synchronized workers without changing those
results; parity must be rerun after that execution change.

### 4. Loop-level parallelism — implement first

Highest value, least machinery. The bounded programlet loops write distinct
lanes: the projection body selects row `i` and writes output lane `i`, so
iterations are independent. At run time the indices are concrete (`out@3` vs
`out@5`), so disjointness is trivial rather than undecidable. This needs no
dependency metadata and no φ machinery.

Accumulators are the exception: read-modify-write on the same slot is serial
unless versioned or recognised as a reduction. Do not parallelise a loop
carrying one.

### 5. Lane-level parallelism inside a section

Elementwise ops and reductions currently run serially inside one thread, and
`execute_pyac_sections` uses **one active lane per section** — the other 63 idle.
Either let all 64 lanes cooperate inside a section, or launch one workgroup per
section. Reductions (`kl6m psas`, argmax, variance) become tree reductions.

Constraint: the core is `#![no_std]` and must keep building for `nvptx64` and
`spirv`; `gpu_parity_shape` guards this. Synchronization must be abstracted so
both targets stay buildable.

### 6. Ordered effect channels

Narrow escape hatch for what dataflow cannot see:

- external state (files, network, device, stdout);
- control dependence (a branch gating whether a sentence runs);
- unprovable aliasing;
- intentional sequence (log lines, transaction steps).

An effect channel is the same mechanism as a reference in another namespace:

| | conflict | rule | resolution |
|---|---|---|---|
| reference | write ∩ (read ∪ write) | at most one writer | reject at compile time |
| effect channel | sets intersect | order by codelet position | add a scheduling edge |

A sentence carries a **set** of channels; two conflict iff the sets intersect;
within a channel, codelet order is preserved. The scheduler keeps
`last_on_channel[E]` alongside `fulfilled[ref]`.

Placement and guards:

- **Derive by default.** Storage writes are visible in the sentence; known I/O
  verbs carry their channel. Hand-annotation of every storage write is a failure
  mode — it becomes blanket serialisation with extra steps.
- It must live in the analysable normal form so the scheduler can trust it.
  Given this language, a case field naming the channel is the natural home; it
  falls out of normalization like any other role.
- **Not a mood.** See the vocabulary rule above.
- Effect channels **order**, they do not **exclude**. A genuine data race must
  still be caught as a reference conflict, not silently ordered into
  correctness.
- An undeclared channel name is a typo that looks like a distinct channel and
  silently un-serialises things — it must resolve to something.

**Decided: codelet order is authoritative for scheduling.** One source of truth
for the schedule. "And then" lowers to a single shared effect channel rather than
becoming a second scheduling concept, so a connector cannot disagree with the
emitted order.

Async/await already has some aspect machinery. It is out of scope for this
parallelisation step: do not route the scheduler through it, and do not extend it
here. The scheduler orders by codelet position; the aspect path stays as it is.

### 7. Flat paragraphs and calls

Goal: avoid nested `la … ko` bodies; a branch needing more than one sentence
calls another paragraph or `ksuh` declaration. This gives the classic two-level
model — dataflow inside a paragraph, control flow between paragraphs — which is
what makes SSA cheap (every intermediate gets a name; nothing to flatten).

- Callee returns via the declared result (`fe`), caller binds it. Frames are
  fresh per invocation and discarded on return, so callee-scope names cannot
  collide at a join.
- A **call is an ordered effect by default**; the callee can touch anything.
  The escape hatch is a **purity declaration on the paragraph** ("writes nothing
  but its return value"). Then a call to a pure paragraph has an empty effect set
  and can run concurrently; an unannotated call is opaque and serialised. One
  declaration per paragraph covers every call site.
- Needs per-paragraph summaries (reads these arguments, writes nothing else) or
  calls must be treated as opaque.
- Cost to accept: call overhead per branch (mitigate by inlining single-sentence
  branches at lowering, keeping the flat form as the semantic model) and name
  proliferation (this is why the dense-id form matters).

## Constraints that decide the design

- Single-writer, observable side-effect order, and paragraph/codelet boundaries
  must survive reordering, per §5.2.
- `CoreResult` is a fixed `[u32; RESULT_WORDS]` (32 words) returned by value
  through the CUDA boundary. Intra-program concurrency needs shared working
  memory plus barriers at evaluation boundaries, not per-thread return values.
- `no_std` core, two device targets; any synchronization must abstract across
  both.
- Only the CUDA cubin is proven. Vulkan's pipeline cache is unproven; do not
  claim parallel gains on a backend that has never been demonstrated.

## Suggested order

1. Read/write sets from the case table (+ conflict gate).
2. Loop-level parallelism on the projection body (biggest win, no metadata).
3. Counted-dependency scheduler with sequential-equivalence gate.
4. Lane-level parallelism inside a section.
5. Purity declaration + ordered effect channels.
6. Flat-paragraph call lowering and inter-procedural summaries.

Do not claim a parallel result without a sequential-equivalence test, and do not
claim a GPU result without the cubin parity run.
