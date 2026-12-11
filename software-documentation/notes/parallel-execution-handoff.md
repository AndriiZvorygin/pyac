# Design handoff — parallel execution

Date: 2026-11-30. Baseline: this repo (`~/pyac/pyac`), Rust-only compiled core.
Written after reviewing `software-documentation/design-specification/27-pyash-vliw-isa.md` (§5.2), the shader
(`crates/gpu/shader/src/lib.rs`), the worker dispatch, and the programlet
executor. This is the accepted implementation plan; the ISA document remains
normative for encoding and sentence semantics.

Implementation status updated 2026-12-01: the counted-loop projection slice
remains implemented. The core has structural binding/version identities, a
bounded sentence normalizer, a stable dependency-wave builder, and caller-owned
scratch for flat local scalar and inline-vector actions. The normalizer uses
frame/slot identities rather than spellings, treats accumulator
`plus`/`subtract` as destination reads when `source` is absent, treats a literal
`atindex` as context, and derives a read for a named value in that case. Runtime binding
collection is called from the interpreter. Effect analysis extracts whole-vector
case reads and writes, and vector slots backed by the same working-storage entry
share one structural identity; ambiguous duplicate aliases decline scheduling.
Each symbolic reference effect now carries its resolved typed value category
alongside case role, access direction, and lane scope. Collected name bindings
also retain their runtime value category. An explicitly typed case that names
an incompatible binding makes the sentence opaque, leaving its type diagnostic
to the ordinary interpreter. Regression tests cover mismatched typed source and
destination bindings. The dependency-wave worker executes bounded scalar and
inline-vector actions; a separate lane worker dispatches float32
and float64 vector `plus`, `maximum`, and **minimum** (compound `psec bwit`,
*"the smallest possible quantity"*), vector-by-scalar `multiply`, `subtract`,
and `divide`, plus vector `exponential`, with one CUDA thread per lane after the
interpreter resolves cases: `source` + `comitative` (`mwah`) → `destination` for
binary/scalar actions, and `source` → `destination` for `exponential`. All seven
float32 and float64 lane operations pass CPU sequential-equivalence tests. A
wide float32 path now maps the same seven actions when the input exceeds the
16-lane inline frame, writing into declared invocation working storage. It
accepts counted quotes, rank-1 external storage, and invocation working-storage
inputs. CPU tests compare all seven actions above the inline width and chain
two exponentials over 65,535 lanes. SWAC Housekeeper parity passed with a
65,535-lane external-storage input chained through all seven actions and
invocation working-storage vectors; the full result matched and CUDA reported
458,745 lane executions.
Housekeeper CUDA parity covers the seven inline vector operations over 16
float32 lanes and four float64 lanes on SWAC's RTX 3060: 112 float32 lane values
and 28 float64 lane values. With dependency scheduling enabled, each fixture
reports six dependency actions and one lane-worker operation; all outputs match
the CPU reference. The staged float32 maximum and minimum reductions (minimum compound
`psec bwit`, *"the smallest possible quantity"*) each return their first
matching index or extremum value. They read counted type-6 quotes and rank-1
vectors in external or invocation working storage, so these paths are not
limited by the 16-lane local vector frame. CPU sequential-equivalence tests
pass through 65,535 lanes. Housekeeper parity passed for all four quote-backed
reductions and external-storage argmax/min-value at full width on SWAC's RTX
3060. Those storage fixtures return index 65,533 and value `-100`. CPU
equivalence tests also cover invocation working-storage vectors. Minimum reuses
the deployed maximum kernel by sign-bit inversion,
preserving exact float32 ordering and first-tie behavior. Float64 maximum and
minimum reductions now use a staged CUDA kernel over counted quotes through
65,535 lanes. The kernel compares each value together with its source index, so
argmax and argmin retain the first tied lane. Minimum flips the IEEE-754 sign
bit and reuses maximum; CPU equivalence tests and SWAC Housekeeper parity cover
full-width counted-quote argmax, argmin, and minimum value, each with 65,535
CUDA lane executions. Float64 argmin and minimum value also pass CPU
sequential-equivalence and Housekeeper parity over rank-1 external storage at
65,535 lanes, including first-tie selection. The wide float32 and float64 `sum`
(`kl6m psas`) paths also accept counted quotes through 65,535 lanes: they
stream values in source order and match the sequential interpreter without
allocating a width-sized local array. They deliberately do not use the CUDA
lane worker, so the specified addition order is unchanged. Variance and other
vector and storage operations remain on the sequential path. The CUDA worker
sets a 32 KiB context stack limit at
initialization because the compiled section interpreter entry uses a 9.4 KiB
frame; the default context setting caused `CUresult 700` during section runs.
Same-target scalar
conditionals are now a bounded exception:
the predicate and both branch read sets are unioned, and each arm must write
one matching typed destination.

The V1 dependency-scheduled path rejects routines without exactly one
terminal `fe` before executing any action. The source-order interpreter remains
the semantic reference for equivalence tests; it is not a fallback for an
invalid V1 return layout.

The bounded dependency scheduler treats a literal Sequence-way `atindex`
(`pwoh`) as contextual metadata with no value dependency. A named value in
`pwoh` is a read and participates in dependency ordering; an unrecognized form
makes the action opaque. CPU regression tests cover both literal and named
values, and the SWAC Housekeeper dependency fixture covers the literal case.
Unknown cases remain opaque; the change is limited to this existing Pyash case.

Ready scalar actions now cross a worker boundary. The core first validates the
whole graph to guarantee fallback before mutation on cycles or malformed
references. It captures operands according to their grammatical cases and
destination slots, then either dispatches ready waves to the synchronous CPU
reference or submits individual nodes to the CUDA worker. CUDA keeps up to eight
actions in flight on separate streams, uses pinned asynchronous copies and
per-action events, and lets the core commit each completed result and submit its
newly-ready successors while unrelated actions remain in flight. The dependency
graph is still statically derived from the bounded flat region; dynamic
producer nodes are not supported yet. The CUDA programlet kernel remains the
fallback for programs without a schedulable run; section bodies still use one
active thread each.

A core regression test compares scheduled execution against source-order
execution for every admitted scalar operator (`plus`, `subtract`, `multiply`,
`divide`, `exponential`, `xor`, `remains`, `invert`, and boolean copy), including
accumulator reads and the supported source, instrumental, and comitative
operand arrangements. A separate dependency test has two independent writers
feed named `SOURCE` and `COMITATIVE` operands; the planner emits waves `[0, 2, 3]`
and its result matches source order. Repeated `plus` accumulator writes to one
binding also match source order, with the next write waiting for the prior
destination version while an independent write runs beside it.

Vector-lane equivalence tests compare float32 vector `plus`, `maximum`, and
`minimum`, scalar `multiply`, `subtract`, and `divide`, and `exponential` with
the sequential interpreter. The same seven operations are covered for float64;
all operation fixtures assert that the lane worker is called and compare exact
result words with source-order execution. Maximum and minimum cases check tie
behavior; arithmetic tests cover divide-by-zero and exponential-domain errors.
Housekeeper parity runs all seven float32 operations at sixteen lanes each and
all seven float64 operations at four lanes each.

Conditional regression coverage checks both comparison outcomes, predicate and
branch dependencies, a later reader waiting for the joined version, step-budget
accounting, and fallback when branch targets differ. The CUDA worker submits the
conditional as one action after its operands become ready. The parity fixture
and gate require graph depth three and five CUDA actions including the
conditional; parity passed against the deployed service. The gate also runs two independent named sections
that return `1` and `2`; it compares results by source section index because
CUDA reports section completion order (the observed values were `[2, 1]`).

An earlier Housekeeper-routed CUDA run passed on an RTX 3090: scalar `1 + 1`
returns `2`; the dependency-wave fixture returns `9` with three CUDA waves and
five CUDA actions. The five include the conditional join; the CUDA kernel
evaluates its selected branch on-device, and the CPU baseline evaluates the same
program in source order. The two-section CUDA result also matched the CPU
reference by section index. The deployed vector fixture adds two float32
vectors, multiplies by a scalar, subtracts a scalar, divides by a scalar, and
applies the interpreter's float32 `exponential`; all 80 CUDA lane executions
matched the CPU values exactly. Its cubin SHA-256 is
`d0b9ae4838a724e14a50cb96ba37edce0ede374be56af843ef1b3a34d314e3b4`, built
from clean revision `be635c60831ef36d5eb32597fa69748f1f0ef2f6`. The VLIW service
was independently reloaded and initialized the RTX 3090 runtime in 0.12 s. The
768x768 projection canary passed at 2.954 ms CUDA-kernel time versus 20.110 ms
CPU time; Housekeeper wall time was 2.377 s. The preceding clean-image build was
revision `d247d5641296de64004bd70324c4f823b77d3c79`, with cubin SHA-256
`f9b955015fada305497135c05ce14f283c3586cb45ead4611e483b705690c2f5`. It
independently reloaded the VLIW service, which initialized on the RTX 3090 in
0.16 s, and the Housekeeper parity suite passed six vector operations (96
lanes) along with scalar, dependency-wave, and sections fixtures. The new
projection canary measured 5.601 ms CUDA-kernel time versus 20.608 ms CPU time;
the follow-up timed run measured 3.305 ms kernel time and 5.389 s Housekeeper
wall time. These measurements establish parity and device-kernel timing, not an
end-to-end speedup. Dependency-wave and vector-lane dispatch overhead have not
been benchmarked.

The clean deployed image is revision `035b1125ac3f7f93c8165fe8170cbc83fa8ebc57`
with cubin SHA-256
`dfd67c59051b3a6a67ec9d0c161f2da30cd6d17e44026ed8d32ce8f1d9e69403`. Without
an explicit CUDA context stack limit, section execution poisoned the context
and the next allocation failed with `CUresult 700`. The worker now sets this
limit to 32 KiB. After deployment, the VLIW service initialized the RTX 3090 in
0.10 s, the 768x768 projection canary passed (3.328 ms CUDA-kernel versus
19.717 ms CPU; 1.789 s Housekeeper wall time), and the full Housekeeper parity
script passed: scalar, dependency-wave, two sections by source index, six
elementwise operations (96 lanes), 65,535-lane argmax (first maximum at index
65,533), 65,535-lane maximum-value reduction (100), and a trailing scalar
request.

Broader vector and storage effects, dynamic producers, automatic effect
derivation for storage and I/O, cooperative section scheduling, and
inter-procedural call summaries remain open. The float32 and float64 lane worker covers vector `plus`, `maximum`, and
`minimum` (compound `psec bwit`), vector-by-scalar `multiply`, `subtract`, and
`divide`, plus `exponential`. Elementwise minimum uses the comitative (`mwah`)
second vector and reuses the maximum kernel by sign-bit inversion. `sum` and
variance still execute sequentially.

Update 2026-12-01: flat dependency scheduling now also captures inline local
float32/float64 vectors (up to 16 lanes) into dependency-worker actions. The
accepted cases are `source` + `comitative` → typed `destination` for vector
`plus`, elementwise maximum (`gjat bwit`), elementwise minimum (`psec bwit`),
and vector-by-scalar `multiply`, `subtract`, and `divide`; `exponential` uses
`source` → typed `destination`. Maximum/minimum keep their two-word operation
surface. Results commit to the named vector slot only after worker completion.
Storage-backed vectors, vectors wider than 16 lanes, ambiguous aliases, a
single vector action, and repeated vector destinations stay on the established
interpreter/lane-worker path. The CPU probe compares the scheduled program
against the same `.pyac` program's source-order result; Housekeeper parity adds
the corresponding CUDA dependency fixture (seven elementwise actions followed
by a dependent add: 8 CUDA actions in 2 waves, with no vector-lane dispatch).

## What is parallel today

Three execution modes, three different grains:

| mode | grain | threads | status |
|---|---|---|---|
| `execute_pyac_pack` | one thread per codelet group | `threads(64)` | works |
| `execute_pyac_programlet` | one invocation runs the whole programlet | `threads(1)` | sequential fallback |
| `execute_pyac_dependency_wave` | one thread per ready scalar or inline-vector action | one action per nonblocking stream; up to eight in flight | per-action completion for bounded local scalar and ≤16-lane vector runs; graph depth is reported separately |
| float32 and float64 vector `plus`, `maximum`, `minimum` / scalar `multiply`, `subtract`, `divide`, `exponential` lane worker | one thread per vector lane | one 64-thread block; interpreter waits before continuing | inline-width operations parity-verified for both precisions; full-width float32 chain exercises all seven actions with working-storage output |
| float32 vector `maximum` / **minimum** reduction (`psec bwit` compound, "the smallest possible quantity"); argmax / argmin | one thread reduces each contiguous group; staged partials | one block per group, repeated launches until one result | accepts counted type-6 quotes and rank-1 external/working-storage vectors through 65,535 lanes; CPU equivalence covers all forms; SWAC parity covers quotes and external storage |
| float64 vector `maximum` / **minimum** reduction; argmax / argmin | staged groups of eight lanes | one CUDA block per group, repeated launches until one result | counted type-6 quotes and rank-1 external storage through 65,535 lanes; CPU equivalence covers both; SWAC parity covers quote reductions plus external-storage argmin and minimum value |
| float32 and float64 `sum` (`kl6m psas`) | source-order lane stream | sequential interpreter; no CUDA reduction | counted type-6 quotes through 65,535 lanes; CPU and SWAC parity match; parallel reduction order remains unspecified |
| `execute_pyac_sections` | one section per reusable CUDA frame (packet-sized metadata) | one launch; up to 256 blocks stride across section ordinals | works across sections; each section body is sequential |

The 768-wide projection also uses `execute_pyac_parallel_loop`, with one thread
per certified loop index. The CUDA section path launches one thread in each
section's block. Sections run independently; each section body is sequential
inside. This does not provide lane cooperation within one section.

The unrestricted dataflow model in §5.2 remains a target contract. The current
implementation derives and validates a bounded static graph for flat local
scalar and inline-vector actions, then discovers ready nodes incrementally.
The CUDA path can complete one node and dispatch its successor while an
unrelated sibling remains in flight; duplicate completions are rejected. The
CPU reference retains synchronous waves and is compared with source-order
execution. Dynamic producers and broader control-aware joins remain open.
Unsupported operations become opaque and keep source order.

## The agreed model (from this design session)

- **Cases carry semantic roles; the operation determines memory access.**
  `DESTINATION` names an output and `NOMINATIVE` declares a binding only in a
  declaration sentence. `SOURCE`, `ACCUSATIVE`, `INSTRUMENTAL`, and other
  operand roles are reads when they name values. Sequence `jlah` (`fromindex`)
  and `fwuh` (`toindex`) are both read bounds/registers; a literal in `pwoh`
  (`atindex`) is context, while a named value in `pwoh` is a read. `LOCATIVE` can select
  a vector lane, including the current loop index. The analyzer must normalize
  each operation's actual signature before deriving effects. `c3` was a
  placeholder and is gone.
- **Identity is structural, not spelling.** A local's identity is its frame
  slot plus version, never its spelling. Two variables both spelled `x` in the
  same region are the *same* identity, so one clobbers the other — that is the
  case the compiler must reject. Shadowing in distinct scopes is fine, and many
  readers of one writer is fine. This is the rule that prevents harmful lazy
  naming without banning harmless reuse.
- **SSA names keep the existing Pyac grammar.** Generated versions continue to
  use `gi <root> <case>`. Keep the authored root when possible; when a new name
  is needed, take the successor in the codec-defined legal-root sequence. This
  is an algorithmic next-word operation over legal Pyac roots, not a
  dictionary-order lookup, phoneme guess, or ad-hoc suffix. Do not serialize
  numeric references or add a new reference marker.
  A name compactor may replace a generated multiword root sequence with its
  single headnoun root when the rename preserves the SSA identity, stays unique
  in its scope, and reduces the actual encoded codelet count. Every use must be
  rewritten to the same identity. Never shorten an authored Pyac
  name by dropping a meaningful modifier. Measure the actual serialized
  boundary: fewer words only count as a saving when they remove at least one
  codelet. Resolve equal-cost choices deterministically in favor of the
  ordinary successor name. Root succession itself remains the algorithmic
  next-legal-root scan; compaction is a separate, measured rename.
  Runtime scheduling may use compact structural ids internally; those ids do not
  replace source-level Pyac names or enter the volume. This preserves the
  readable glyph and `.pyac` relationship without a side name table. The core
  now exposes `first_legal_root`, `next_legal_root`, and
  `next_unassigned_legal_root`. They scan ascending packed HNUC identities,
  skip grammar and invalid identities, and let a caller skip names already
  used in its scope. The host crate exports `next_generated_ssa_etymon` for that
  same-scope collision check and `compact_generated_ssa_name`: the latter
  rewrites all explicitly supplied uses of one versioned identity to its
  selected headnoun only when each span is the actual `gi … <case>` name form,
  scope uniqueness holds, and the canonical encoded codelet count falls. The
  host crate also exports `emit_ssa_names`: it preserves each version-zero
  spelling, assigns a codec-order successor root to each later structural
  version, and atomically rewrites all supplied occurrences after validating
  their `gi … <case>` form and scope uniqueness. A compiler frontend still has
  to derive those versioned requests and occurrence spans from full program
  syntax; the sentence interpreter does not yet invoke this source rewrite.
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
and `toindex` reads, literal `atindex` context and named `atindex` reads,
accumulator destination reads,
structural slot identity, versioned packet normalization, whole-vector
`SOURCE`/`COMITATIVE` reads and `DESTINATION` writes, and working-storage alias
identity. Ambiguous duplicate names for one working-storage slot fall back
before scheduling. The generic wave builder rejects duplicate writers to one
version and unfulfilled reads.

**Still needed:** operation-specific vector/storage signatures, per-lane effects,
and worker actions that can execute the remaining forms. The lane worker now
handles case-resolved float32 and float64 addition, vector maximum and minimum,
scalar multiply/subtract/divide, and exponential. Pairwise minimum uses
compound `psec bwit`, with its second vector in the comitative (`mwah`) case.
The wide mapper only adds these seven float32 elementwise actions; other vector
and storage actions keep their sequential path.

### 2. Single-writer enforcement, control-aware

Enforce "at most one writer per reference per execution". The generic wave
builder rejects duplicate writes to one version. Source writes to a mutable
slot receive distinct versions and are ordered by WAW edges. A bounded scalar
conditional whose two branches each write the same typed target is one atomic
node with the union of its predicate and branch reads. Different or unsupported
write sets remain opaque and sequential; broader joins remain open.

- Reject: two writers in the same dependency region with no ordered effect.
- Permit: multiple readers; shadowing across scopes; both branches of one
  conditional writing the same name.
- **V1 return rule:** one terminal `fe` per flat routine. Branches return values
  to a join; early or multiple `fe` sentences are outside the V1 parallel
  syntax. The scheduler scans the complete routine before its first action and
  accepts it only when one zero-verb `fe` sentence with one nominative return
  field is immediately followed by the routine's closing paragraph. Other
  return layouts fail before execution in the V1 dependency-scheduled path:
  multiple returns produce `klok hwit` (`ERROR_EXCESS_RETURN`), while missing,
  malformed, or nonterminal returns produce `pret hwit`
  (`ERROR_INADEQUATE_RETURN`). Each identity occupies the existing u32 error
  field as two packed Pyac HNUCs. The source-order API remains the reference
  interpreter, not an implicit V1 fallback.
- The same packed-word representation covers every runtime result cause; the
  first word occupies the high half, and causes are labels rather than flags.
  Reduction kernels preserve the first nonzero label without bitwise merging.
  The full mapping is in ISA §5.2.1. Housekeeper parity checks expected CUDA
  failures for `dvis zron`, `klok hwit`, and `pret hwit` against the CPU cause.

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

**Implemented for bounded flat scalar and inline-vector actions:** caller-owned scratch holds the
normalized graph, stable topological order, and incremental ready-queue state.
The graph is validated before any frame mutation. The CUDA scheduler submits up
to eight ready actions on separate streams, captures completion events, commits
each successful result, and releases its successors immediately. Each CUDA
action runs one captured operation on-device; the worker uses pinned buffers for
asynchronous transfers. The CPU reference uses the same action evaluator and
source-order equivalence tests. Tests also verify that a failing pipelined
action cancels outstanding work, while the synchronous wave path preserves its
all-or-nothing wave commit. The Housekeeper parity gate additionally checks that the
dependency fixture reports graph depth four and at least five CUDA actions,
including its conditional join and two otherwise independent actions
ordered through a shared named Perlative (`lwah`) route. It also checks two
independent sections by source index and the vector fixture. The clean-image parity gate
first passed against revision `f675720`; revision
`be635c60831ef36d5eb32597fa69748f1f0ef2f6` passed the five-operation, 80-lane
fixture, and the current image passes all seven vector operations at 112 lanes.
The normalizer now maps a named Perlative field to its stable version-zero
binding identity; actions that name the same route receive a source-order edge.
The latest SWAC run reported maximum dependency concurrency 2 and one dispatch
while another action remained in flight. Dynamic producers, broader
control-aware joins, and automatic channel derivation for storage and I/O are
still needed.

The vector subset accepts the seven existing elementwise operations on inline
local float32/float64 vectors no wider than 16 lanes. Typed Pyash references are
captured from their grammatical cases and committed to the declared vector
destination after completion. Versioned vector writes to one destination are
serialized by the dependency graph; CPU regressions cover an accumulator chain
and a mixed scalar/vector region containing one vector action. A region needs
at least two total actions; it does not need two vector actions. The `.pyac`
parity probe compares source-order and scheduled CPU results, then sends its
existing fixture through CUDA: seven elementwise actions and a dependent add,
in two waves, with eight CUDA dependency actions and zero lane-worker actions.
The separate seven-operation vector fixture also writes successive results to
one destination; it now reports six dependency actions plus one lane-worker
operation for both precisions and matches CPU results. The one-vector mixed
scalar/vector region remains covered by the core CPU regression. Standalone
single actions and forms outside the inline dependency subset continue through
their existing interpreter/lane paths.

The 2026-12-01 follow-up build was deployed to SWAC from clean commit
`fb30db03d8cf944fe99c573bcbdef51279e84395`. Its cubin SHA-256 is
`e08160698fb257dcbc01e6d4c10a0e27fb288dcf2aae4e924b969360ee2106cd`.
The RTX 3060 loaded CUDA in 0.14 s. The 768×768 canary passed at 3.378 ms CUDA
kernel time versus 20.175 ms CPU time; Housekeeper wall time was 1.739 s.
The complete SWAC Housekeeper parity script passed. Its float32 and float64
vector checks count both dependency actions and lane-worker operations, since
the new scheduler moves eligible operations between those paths.

### 4. Loop-level parallelism — implemented for the certified projection form

This was the first CUDA parallel path and remains the widest proven one. The
bounded programlet loops write distinct
lanes: the projection body selects row `i` and writes output lane `i`, so
iterations are independent. At run time the indices are concrete (`out@3` vs
`out@5`), so disjointness is trivial rather than undecidable. This needs no
dependency metadata and no φ machinery.

The CUDA kernel launches one worker per loop index; the analyzer certifies the
narrow body and range first. The RTX 3090 768x768 Housekeeper canary passes
against CPU output. The latest clean-image run measured 2.954 ms CUDA-kernel
time and 20.110 ms CPU time; upload and Housekeeper scheduling dominate
end-to-end latency. These CPU values are from the unchanged sequential
interpreter reference; the CPU path was not parallelized by the scheduler work.

The original Nov 30 serial/interpreted CUDA path took 1,839.457 ms in the
kernel (19.724 ms CPU; 3.333 s Housekeeper wall). The counted-loop fast path on
the RTX 3090 reduced this to 3.759 ms kernel (19.253 ms CPU; 1.824 s wall):
about 489× faster kernel compute and 1.83× faster end-to-end in those runs.
Thus the over-one-second figure was real CUDA kernel time before that fast path,
not a labeling of Housekeeper wall time. The CPU reference remains sequential.

2026-12-02 retest of the same cubin on the RTX 3090: three post-warmup samples
measured 3.490, 3.206, and 3.135 ms CUDA-kernel time (median 3.206 ms), 21.260
ms CPU-reference median, and 5.521, 5.094, and 2.917 s Housekeeper wall time
(median 5.094 s). The prior recorded same-device run had 2.954 ms kernel time
and 2.377 s wall time. The current kernel/CPU compute ratio is about 6.6×;
Housekeeper wall time includes upload, scheduling, and response handling and
varied between runs, so it does not represent kernel speed.

Accumulators are the exception: read-modify-write on the same slot is serial
unless versioned or recognised as a reduction. Do not parallelise a loop
carrying one.

### 5. Lane-level parallelism inside a section

The section interpreter remains single-threaded. The lane worker handles
float32 and float64 vector `plus`, `maximum`, and `minimum` (compound
`psec bwit`), vector-by-scalar `multiply`, `subtract`, `divide`, and
`exponential`:
the interpreter validates the ordinary case semantics, captures the vectors or
scalar, and gives each lane's input to one CUDA thread. The kernel writes a
private result lane, and the interpreter resumes after the launch completes.
These paths need no shared scratch or reduction order. Float32 and float64
maximum and minimum reductions and argmax/argmin use staged contiguous groups;
equal extrema select the lowest source index, preserving the sequential result.
The float64 minimum path flips the sign bit and reuses the maximum kernel.
Housekeeper fixtures check full-width reduction values and indices for both
precisions. Sum
(`kl6m psas`) and variance remain serial because their parallel reduction order
has not been defined. The wide float32 mapper supports only the seven listed
elementwise operations and requires a declared invocation working-storage
destination; float64 keeps the existing inline-width path. Unlisted vector and
storage operations stay on their existing sequential paths. Extending
cooperation to them needs an operation-specific proof of disjoint writes or a
defined reduction, plus synchronization that builds for both `nvptx64` and
`spirv`.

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
In the V1 normal form, a Perlative route contributes only a channel identity;
it is not also inserted into the value-read set. Other cases retain their
ordinary data-read or output-write roles.

Placement and guards:

- **Derive by default.** Storage writes are visible in the sentence; known I/O
  verbs carry their channel. Hand-annotation of every storage write is a failure
  mode — it becomes blanket serialisation with extra steps.
- It must live in the analysable normal form so the scheduler can trust it.
  V1 uses a case field naming the route: Perlative `lwah` means an effect passes
  through a shared logical route. The route concept is Pyac `dwac hl6n` (OEWN
  `n:06271913-n`, “a means of communication or access”). The normalizer resolves
  its name to a stable version-zero binding identity; equal identities add a
  source-order edge. Other cases keep their ordinary data-read meaning.
- **Not a mood.** See the vocabulary rule above.
- Effect channels **order**, they do not **exclude**. A genuine data race must
  still be caught as a reference conflict, not silently ordered into
  correctness.
- An undeclared channel name is a typo that looks like a distinct channel and
  silently un-serialises things — it must resolve to something. V1 declines
  parallel scheduling when the named route does not resolve.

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
  through the CUDA boundary. Scalar dependency actions use captured action
  records and per-action results, so worker lanes do not mutate a shared
  `ProgramletStack`. Per-action completion events order commits and release
  dependents. Section-level cooperation still needs shared working memory and
  synchronization.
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

The typed-binding guard is implemented at source revision
`c2d77ba344fac006d6e2ec4bd7d7d6f2d86963fa`. Host tests, no-default-features
core tests, all-target builds, and formatting passed. The SWAC CUDA service was
independently rebuilt and reloaded with cubin SHA-256
`ef2523f52ae0affb34fe244314088982926eb214716fe9a8e0a32f3097798044`; the
768x768 projection canary and all 23 Housekeeper CPU/CUDA parity probes passed
on the RTX 3060. This validates the guard's deployment in the full runtime; the
source- and destination-mismatch regressions assert opacity at the CPU
normalizer boundary; they do not add separate end-to-end diagnostic fixtures.

## 2026-12-02: Host CPU Counted-Loop Execution

The host `execute_pack` path now uses the same core loop planner as CUDA for the
certified dot-product projection form. It partitions independent output lanes
across available host workers, gives each worker private working storage, and
calls the core's per-iteration interpreter entry point. Other loop shapes fall
through to the programlet executor. `execute_pack_sequential` is
the explicit baseline, and `execute_pack_with_parallelism` allows a caller or
test to set the worker count. The projection benchmark checks exact result
equality and reports sequential and parallel CPU medians in addition to CUDA
and Housekeeper timings.

### 2026-12-02: CPU dependency-wave workers are the default for eligible programlet bodies

`execute_pack` selects the available CPU worker count. For each programlet body,
the host first tries the certified counted-loop path; if that does not apply and
the bounded dependency prefilter finds an action run, it passes a CPU
`DependencyActionExecutor` into the shared core interpreter. Each ready wave is
evaluated as a batch over scoped CPU workers, and the core commits results only
after the wave completes. `execute_pack_sequential` remains the source-order
reference. The explicit `execute_pack_with_parallelism` API controls this worker
count. Section packets divide the worker budget between concurrent sections and
per-section action waves or loop lanes.

The eligibility boundary remains the core's bounded normalizer. Opaque and
unsupported forms decline scheduling; valid data dependencies become graph
edges and execute in later ready waves. Malformed V1 layouts retain their
existing error behavior. This does not make the general ready-queue scheduler
unrestricted. The CPU parity probe exercises scalar and vector dependency
programs through the default `execute_pack` entry point and compares four-worker
results with the source-order reference. The worker adapter test checks that a
CPU ready-wave batch returns the expected values.

An initial paired run on the current host measured 21.506 ms sequential and
9.154 ms with 12 workers (2.35x), with all 768 output lanes matching exactly.
A later diagnostic added 1/2/4/8/12-worker timing and measured storage
preparation separately. Three sweeps measured sequential/12-worker times of
23.067/12.051 ms, 23.195/10.401 ms, and 33.557/10.902 ms; standalone storage
preparation took 5.875, 4.525, and 5.207 ms. The host reported a 23.51 load
average on 12 CPUs immediately after the sweeps, so these timings are noisy.
The first two curves were 1/2/4/8/12 workers at 23.067/16.545/13.722/12.478/
12.051 ms and 23.195/16.241/12.882/11.695/10.401 ms. This is full
`execute_pack` timing, including storage preparation; it does not establish
isolated interpreter-loop scaling. It is CPU-only and does not imply a new GPU
canary run.

### SWAC host CPU scaling check

The same generated 768x768 pack was run directly on SWAC with the release
`pyac-projection-bench` binary; no Housekeeper or GPU service was involved.
SWAC reports an AMD EPYC 7551P with 32 physical cores / 64 logical CPUs. Its
load average was 1.82 before and after the first run, then 1.50 after the repeat.

| Run | Sequential | 16 workers | 32 workers | 64 workers | Storage preparation |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 54.141 ms | 14.851 ms | **14.341 ms** | 16.428 ms | 10.336 ms |
| 2 | 51.029 ms | 14.500 ms | **13.706 ms** | 17.627 ms | 10.013 ms |

The full-pack best was 3.77x at 32 workers in run 1 and 3.72x in run 2;
defaulting to all 64 logical CPUs was slower. The full sweep was
1/2/4/8/16/32/64 workers: run 1 measured 54.141/30.559/21.726/17.703/14.851/
14.341/16.428 ms; run 2 measured 51.029/30.060/20.658/16.139/14.500/13.706/
17.627 ms. `execute_pack` repeats storage preparation on each call. As a rough
decomposition, subtracting its separately measured preparation median leaves
about 11x speedup at 32 workers in both runs; this is an estimate, not a direct
loop-only timing. It explains why the full-pack result is much lower than the
parallel execution portion. The benchmark now records this worker sweep,
preparation cost, and best worker count.
