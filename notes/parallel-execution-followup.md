# Handoff 2 — parallel execution review fixes

Date: 2026-12-01. Follow-up to `notes/parallel-execution-handoff.md` at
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

CUDA Housekeeper parity for the resulting cubin is pending deployment and will
be recorded here after it runs.

## Broader roadmap remains open

- inter-procedural call summaries;
- automatic effect derivation for storage and I/O;
- cooperative section bodies;
- dynamic producers and a general ready queue over arbitrary control flow.

`docs/27-pyash-vliw-isa.md` §5.2 remains labeled partially implemented. The
bounded action subset does not imply that the unrestricted queue exists.
