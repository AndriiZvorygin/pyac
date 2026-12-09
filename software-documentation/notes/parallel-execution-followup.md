# Handoff 2 — parallel execution review fixes

Date: 2026-12-01. Follow-up to `software-documentation/notes/parallel-execution-handoff.md` at
baseline `05ad3ef`. This note records the accepted fixes and the evidence for
them; it is no longer an open implementation checklist.

## Changes

1. **Sequence-way `atindex` distinguishes literals from bindings.** A numeric
   or text quote in `pwoh` contributes context and no dependency. A named value
   is a read and enters the normal binding/version graph. An unrecognized value
   makes the action opaque. Tests retain literal scheduling and prove that a
   named value is not silently discarded.

2. **The wave-builder inputs are documented.** Perlative route channels reuse
   their version-zero binding identities. Those identities are fulfilled at
   region entry, so the entry-fulfilled set also validates known channels.

3. **Vector accumulator writes use version ordering.** The separate-destination
   restriction is removed. The graph adds edges between successive versions,
   and the executor commits a result before making successors ready. A
   same-destination two-operation vector chain checks the serialized result.
   The Housekeeper vector-operation fixture also writes successive results to
   one destination and now reports six dependency actions plus one lane-worker
   operation on CUDA, with the full result matching the CPU reference.

4. **A single vector action no longer disables a mixed region.** One eligible
   vector action may be scheduled with scalar actions. The normalizer still
   requires a region of at least two supported actions; a standalone action
   keeps its existing interpreter/lane-worker path.

5. **Vector shape recognition has one authority.** The runtime inline check
   calls the same exact verb-and-case predicate as the dependency normalizer,
   then checks frame state, types, widths, and inline/local storage. A fixture
   table covers all seven accepted operations and rejected field/type shapes.

6. **Lane writes are excluded from whole-vector commits.** Exact case-role
   matching rejects a `LOCATIVE`-qualified whole-vector shape and the
   dot-product store form that writes one destination lane. The regression
   checks both the structural normalizer and runtime eligibility predicate.

Unsupported, ambiguous, storage-backed, and oversized actions retain the
existing sequential fallback. This follow-up does not add general control-flow
scheduling, dynamic producers, storage/I/O effect derivation, or cooperative
section execution.

## Verification

The new regression tests were first run against the old implementation and
failed at the expected gaps: named `pwoh` had no read effect, same-destination
vectors and mixed scalar/vector regions declined, and runtime eligibility
accepted an extra `LOCATIVE` field. After the fixes, these gates passed:

- `cargo test --release -p pyac-vliw-core --lib -- --nocapture`: 213 passed.
- `cargo test --release -q`: workspace suite passed.
- `PYAC_REFERENCE_VOLUME=dictionary/reference.pyac cargo test --release -q`:
  workspace suite passed with the published volume.
- `cargo build --release --all-targets -q`: passed.
- `cargo fmt --all --check` and `git diff --check`: passed.
- The SWAC deployment canary passed on the RTX 3060. The worker loaded the
  fresh cubin in 0.14 s; the 768×768 projection measured 3.378 ms CUDA kernel
  time versus 20.175 ms CPU time (1.739 s Housekeeper wall time).
- The Housekeeper parity suite passed through SWAC for scalar execution,
  dependency waves, vectors, reductions, wide storage vectors, and expected
  error causes. The vector fixtures reported six dependency actions plus one
  lane-worker operation for both float32 and float64, and matched CPU results.
  The gate now counts both CUDA paths because eligible vector work can move
  from the lane worker to dependency actions.

Deployment details: source commit `fb30db03d8cf944fe99c573bcbdef51279e84395`,
image `liberit/pyac-vliw-runtime:cuda-sm86-e08160698fb257dc`, cubin SHA-256
`e08160698fb257dcbc01e6d4c10a0e27fb288dcf2aae4e924b969360ee2106cd`.

## RTX 3090 retest (2026-12-02)

The same cubin was deployed to Mriczo because its VLIW worker was stopped.
The worker became ready in 1.491 s and initialized CUDA in 0.18 s.
After one warmup, three Housekeeper-routed samples passed on the RTX 3090:

- CPU reference median: 21.260 ms.
- CUDA kernel times: 3.490, 3.206, and 3.135 ms; median 3.206 ms.
- Housekeeper wall times: 5.521, 5.094, and 2.917 s; median 5.094 s.

The previous recorded RTX 3090 sample was 2.954 ms CUDA, 20.110 ms CPU, and
2.377 s Housekeeper wall. The current kernel/CPU pair is about 6.6× for kernel
compute. End-to-end time remains seconds because it includes upload, Housekeeper
handling, and result return; it is not the GPU kernel duration. Queue and service
time varied across the three runs, so the wall-time comparison is not controlled.
The CPU measurement is the unchanged sequential interpreter reference; this
comparison did not include CPU parallel speedup.

For the before/after comparison: the Nov 30 interpreted CUDA path measured
1,839.457 ms in the kernel, 19.724 ms on the CPU reference, and 3.333 s
Housekeeper wall time. The counted-loop CUDA fast path then measured 3.759 ms
kernel, 19.253 ms CPU, and 1.824 s Housekeeper wall. That is about a 489×
kernel improvement and 1.83× end-to-end improvement in those canary samples.
The 1.839 s figure was kernel time, not Housekeeper wall time. This distinction
was misstated in the previous conversational summary.

## Current CPU status (2026-12-02)

The later host integration passes a CPU `DependencyActionExecutor` from the
default `pyac::execute_pack` path for eligible programlet bodies, including
section bodies when the worker budget permits. It evaluates each core-produced
ready wave across scoped host workers and preserves `execute_pack_sequential`
as the source-order reference. The 2026-12-01
statement above records the earlier GPU-only scheduler integration. See the
current implementation section in `software-documentation/notes/parallel-execution-handoff.md`.

## Broader roadmap remains open

- inter-procedural call summaries;
- automatic effect derivation for storage and I/O;
- cooperative section bodies;
- dynamic producers and a general ready queue over arbitrary control flow.

The single-vector-plus-scalars mixed-region behavior currently has a focused
core CPU regression. The Housekeeper suite covers the vector destination-version
chain but does not yet include a scalar action in that same region.

`software-documentation/design-specification/27-pyash-vliw-isa.md` §5.2 remains labeled partially implemented. The
bounded action subset does not imply that the unrestricted queue exists.
