# Design handoff — dispatch, dictionary-as-API, heterogeneous operations

Date: 2026-11-27. Baseline: this repo (`~/pyac/pyac`), Rust-only compiled core.
The old `~/pyac/pyash` JS checkout is out of scope and not a conformance target.
Its `documentation/` is kept as historical reference, and
`documentation/suggest/` is where recent work has explored paths toward a
general-intelligence operating system (GI-OS); those notes are proposals
awaiting review, not accepted specifications.

## Rules (from AGENTS.md)
- Rust is normative.
- A word's identity is its spelling; WordNet/SUMO/English surfaces are citations, never keys.
- The dictionary volume is a reproducible build artifact (compile and decode→build byte-identical).

## Dispatch model (agreed)
- A sentence = a verb + a bundle of typed noun phrases in named cases.
- Case is compositional: `source | way | destination × context` — a 12×3 grid,
  not three flat cases. The contexts, in order, are `space`, `interior`,
  `surface`, `under`, `time`, `state`, `person`, `social`, `discourse`,
  `quantity`, `limit`, `sequence`; each `(context, axis)` cell is its own
  morpheme (`time.way = during`, `quantity.way = by`, `interior.way = in`; the
  source form selects `way` with `via`). The canonical contract is
  `~/pyac/pyash/program/library/compositionalCases.mjs`, documented in
  `~/pyac/pyash/documentation/compositional-cases.md`.
  - Eleven identities are intentionally unassigned: the `quantity.way` and
    `quantity.destination` cells, all three `limit` cells, all three `sequence`
    cells, and the `quantity`/`limit`/`sequence` context identities. Composition
    typing that crosses those cells is blocked until they are allocated. This is
    a dependency, not a detail.
- Case axis encodes direction: source = input, way = context, destination = output.
- Noun class = the concrete value class: number, name, text, vector, boolean,
  filename, mind, refinery, map, series, … (vector also names its element class).
- Dispatch identity = `verb + mood + sorted[(grammatical_case, noun_class)]`.
- Input vs output is the case axis, not mood.
- A new operation gets a new key when it has a new verb, or the same verb with a
  new **argument** noun class. Results are not in the key (below), so a
  difference only in the output noun class does *not* create a new key — it
  collides. That is the open question below, not a guarantee.

## Dictionary = machine-readable API reference
- Per operation an `OperationSignature` = verb + mood + parameters + results.
  - parameters = case-keyed inputs; each `ArgumentSlot { grammatical_case, noun_class }`, in the key.
  - results = outputs keyed by `noun_class` only (no case); not in the key.
  - the glyph signature clause carries each input's type and case directly;
    separate labels and descriptions duplicated that data and have been removed.
  - a result carries only its output noun class.
- Naming is layered, and the layers are not interchangeable:
  - Concept: **noun class**, the dispatch discriminator.
  - Dictionary model (`crates/pyac/src/dictionary/operation.rs`): `noun_class`
    (not "type"/`value_type`), `grammatical_case` (`gvak`), and `parameter`
    (`tlas hrut`). Guarded by `crates/pyac/tests/vocabulary_naming.rs`.
  - Packed runtime (`pyac-vliw-core`, `SignatureType`): the field is
    `value_type`, a descriptor that packs the noun class with quote sort, scalar
    width, and scalar/vector form. `software-documentation/design-specification/27-pyash-vliw-isa.md` §5.1 documents it
    at that layer; it is accurate there and is not a synonym to rename away.
  - `name` is the `name_` noun class (`gi`, 0x225e); never use it as a
    documentation field.

## Design topic in progress: many heterogeneous operations
- An "expert" = a new operation (new verb, or same verb with a new argument
  noun class) = a new key, so there is no dispatch collision among experts.
- An operation = three parts:
  1. Declaration: signature `(verb, cases, noun classes)`, linked to a WordNet
     sense.
  2. Body: composition (ceremony/programlet over existing operations) first; a
     new primitive only when a composition is insufficient.
  3. Quiz: the behavior contract / fitness gate.
- Bootstrapping: the core stays fixed; grow only the dictionary and bodies;
  purely additive; each step gated by a quiz.
- Evolutionary programming: operates on declaration + body; the dictionary API
  is the map it reads; quizzes keep what passes (guard against teaching to the
  test).
- Composition typing: expert A's result `noun_class` must match expert B's
  expected parameter `noun_class`.

## What this inherits from the GI-OS analysis
`~/pyac/pyash/documentation/suggest/pyash-as-gios-foundation.md` reviews the
system against five gates and finds two unproven: Gate 3 (goal formation from
findings) and Gate 5 (a demonstrated mutation → evaluate → select → keep loop).
This handoff's evolutionary loop and quiz gate sit directly on Gate 5, so:
- A green quiz suite is necessary for safety but is not an improvement signal.
  "Keep what passes" needs a **held-out** evaluation and retained accept/reject
  evidence, or it teaches to the test.
- The dictionary is not the knowledge core. This handoff is the authored API
  (what a verb accepts and returns). `suggest/knowledge-core.md` (T0–T7) is the
  accumulated claim/evidence store — a different artifact that must not be
  conflated with the vocabulary.

## What the iWSP paper actually states about precision

Read from the source (`curl https://arxiv.org/pdf/2611.18114`, arXiv:2611.18114v1,
13 Nov 2026), not from our summary of it. This matters because a numeric-format
decision was briefly built on a misreading.

- **The paper names a format for two of seventeen models.** Multiplication (190)
  and Smallest prime factor (181) both say `float64`. The other fifteen state no
  format at all (Table A3 reproduces six of the seventeen).
- **`1e17`/`1e22` are a softmax-sink mechanism, not a storage requirement.** In
  Multiplication, "the sink dominates (scale about 1e17), softmax acts like a
  plain exponential", giving a ~27-nat logit gap and ~1e-12 attention leakage.
  The range arises in the arithmetic; nothing stores 1e22 as data.
  **Lemma:** leakage is the softmax tail, about `exp(-gap)`; `exp(-27) = 1.9e-12`
  reproduces both figures the paper quotes.
- **Why float64 is genuinely required there: cancellation, not range.**
  Multiplication computes `X = P − V + 0.5` with `P, V ~ 1e10` and `X` small, then
  takes `floor(X/place)`. Cancellation turns relative error into absolute, so the
  requirement is `relative < 0.5/1e10 = 5e-11`, i.e. **>34 bits**. float32 gives
  an absolute error near 596 in `X`; float64 gives 1.1e-6.
- **The remaining models are the opposite regime.** GCD states "huge logits
  (about 40)", `X=(A+B)/100`, `−(X−d−0.495)²`; TREC a "5-bit letter code" and
  integer salience; Smallest prime factor needs `cos` and `ln10`, i.e.
  transcendentals where *resolution* matters and divisors cannot help.
- **Denominators in play are powers of ten and `11111 = 41 x 271`.** `11111`
  cannot be exact in 32 bits (`11111 x 720720 = 8.0e9 > 2^25`) and the paper does
  not require it — it requires ~1e-12 relative accuracy.

Consequences for this repo:

1. **Do not justify a divisor-rich numeric base by iWSP.** Its float64 models need
   resolution, and a divisor-rich base trades resolution away. A divisor base is
   defensible for exact *verdicts* (`floor`, `argmax`, integer compare) in the
   integer-heavy authored models, and for determinism — not for matching float64.
2. **Format choice is per-model, not per-system.** The paper states no universal
   precision requirement, which is permission to select a format per packet — the
   runtime already supports several types.
3. **The most useful thing iWSP offers is not numeric.** It is a worked
   self-improvement loop with a non-scalar fitness signal, which is dimension 7 of
   `suggest/pyash-as-gios-foundation.md` and the gap `software-documentation/design-specification/guard-integration.md`
   names ("evaluation machinery present, improvement loop unproven"). One model —
   GCD (189), integer and ReLU arithmetic with a stated "zero errors on all 106
   pairs" claim — ported to Pyac would exercise stages 1, 2, and 7 at once.

## Seed ladder: what is actually reachable
The intended ladder is `scale → add → sum → max → softmax → attention → block`,
an iWSP capability order (`suggest/iwsp-pyash-implementation-plan.md`, Group B).
Measured against the shared VLIW core today:
- Present: B1 scalar product, B5/B6 softmax (including the numerically stable
  form), B7 argmax.
- Absent: B2 matrix-matrix product (`QKᵀ`, `AV`), B4 ReLU, B9 squared distance,
  B10 layer-norm, B11 residual add, B12 transcendentals (exp/log/sqrt), B15 log
  base 10, B17 cumulative sum, and B18–B20.
Consequence: the ladder is reachable through `softmax`, but **attention is not a
reachable rung** until B2 exists, and `block` needs B11 + B20. A rung is a rung
only when its kernel exists in the core; the ladder must show those gaps rather
than imply the whole order is climbable.

## Open decisions
- Birth contract for an operation: required fields, where the sense link comes
  from, how a quiz binds.
- Seed ladder: the first few operations so each unlocks the next, ordered
  against the kernel gaps above rather than the paper's order.
- Evolutionary loop + gate: proposal generation, acceptance, anti-overfit
  (held-out split and retained evidence, per Gate 5).
- Results keyed by noun_class only — enough, or add the destination case for
  symmetry? As written, two operations that differ only in output collide.
- Unassigned compositional cells: allocate the eleven identities before
  composition typing crosses `quantity`, `limit`, or `sequence`.

## Where things live (this repo)
- Operation/vocabulary model: `crates/pyac/src/dictionary/` (`operation.rs`, `decode.rs`, `volume*.rs`).
- Specs: `software-documentation/design-specification/27-pyash-vliw-isa.md` (§5.1 dispatch), `software-documentation/design-specification/28-pyash-vliw-targets.md`,
  `software-documentation/design-specification/pyac-vliw-dictionary.md`, `software-documentation/design-specification/pyash-vliw-decode-and-dispatch.md`.
- Compositional cases (historical checkout):
  `~/pyac/pyash/documentation/compositional-cases.md`, contract in
  `~/pyac/pyash/program/library/compositionalCases.mjs`.
- Dictionary source/volume: glyph files in `dictionary/`, `dictionary/SOURCES.md`, `dictionary/reference.pyac`.
- Constraints: `pyac-vliw-core` is `#![no_std]`; CPU/GPU parity; volume byte-identity.

## Historical and exploratory material (not in this repo)
Historical documentation: `~/pyac/pyash/documentation/`. GI-OS exploration:
`~/pyac/pyash/documentation/suggest/` — proposals awaiting review (cpu-arc
reasoning-as-code, sleep-framework, memo, swarm-telepathy, sparse-reward,
knowledge-core). The baseline does not import them; port a decision into
`software-documentation/design-specification/` only when it needs to bind.

**iWSP is the exception (migrated 2026-12-12).** The iWSP plan and its
vocabulary anchors now live here — `notes/iwsp-pyash-implementation-plan.md`,
`notes/iwsp-task-contract-terms.pya`, `notes/iwsp-transformer-terms.pya` —
because the implementation they describe is this repo's
(`crates/pyac-vliw-core/src/semantics_runtime/iwsp_vector_ops.rs`,
`crates/pyac/tests/iwsp_evaluator.rs`, verified in
`design-specification/rust-vliw-verification-ledger.md`). The runnable
fixtures are in `examples/pyash/` and `examples/vliw/`. pyash keeps its own
copies.
