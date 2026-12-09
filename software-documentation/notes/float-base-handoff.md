# Handoff 5 — numeric bases per float width

Date: 2026-11-30. Baseline `8872955`. Supersedes the numeric-format parts of
`software-documentation/notes/fixed-scale-handoff.md`; that file's Part A (the fixed-point `5040`
change) still stands and is independent.

Tool: `pyac-mantissa-base` (`crates/pyac/src/bin/pyac-mantissa-base.rs`). It
replaces `software-documentation/notes/best_mantissa_base.py`, which was deleted.

```
cargo run --release --bin pyac-mantissa-base -- --bits 10 23 25 52
cargo run --release --bin pyac-mantissa-base -- --bits 16 --primes 3 5 7
cargo run --release --bin pyac-mantissa-base -- --bits 16 --int
```

---

## What the tool decides, and what it refuses to decide

A base-`D` float is

```text
value = (-1)^s * (1 + m/D) * 2^(e-bias),   0 <= m < D
```

Two properties trade off, and they are different in kind:

- **step** = `1/(2D)`. Larger `D` is finer. A scalar.
- **coverage** = which `p/q` are exactly representable. A **set**, with no total
  order. Two bases covering different primes are incomparable on coverage alone;
  only a weighting makes them comparable, and the weighting is a claim about the
  workload.

The tool reports the Pareto frontier, the adjacent diffs, and the two ends of it.
It deliberately does **not** compute a single "best": a weighted score would hide
the choice rather than make it. The two ends are "maximum exactness" and "finest
step", and every row between them is a real trade.

### Dyadic factors are free in a float

The exponent supplies every power of two, so `1/2, 1/4, 1/8` are exact for **any**
`D`. Consequences that decide real answers:

- `1/6` is exact iff `3 | D`, not `6 | D`.
- `1/9` is exact iff `9 | D` — higher powers need matching powers.
- Coverage depends only on the **odd part** of `D`.

This is why fixed point and float get different answers at the same width: for
fixed point `D` must be even to represent `1/2` at all, so `840` was right there
and is wrong here.

It is **not** a reason to force `D` odd. An earlier version of the tool did, and
produced dominated answers — at 3 mantissa bits it returned `D = 3`, when `D = 6`
has the same odd part (3) and twice the resolution. The rule is: take the
**largest** multiple of the chosen base that fits, even or odd.

### Weighting

Satz (2024), arXiv:2403.12773, "Integers & Prime Numbers: Deriving Zipf's Law":
in a prime factorisation of integers the occurrence frequency of a prime is

```text
f(N, p) = N (1/p + 1/p^2 + ...) = N / (p - 1)
```

so primes follow a Zipf law by rank. Normalised over the primes below 173:

| p | share | cumulative | | p | share | cumulative |
|---|---|---|---|---|---|---|
| 2 | 37.26% | 37.26% | | 13 | 3.11% | 78.25% |
| 3 | 18.63% | 55.89% | | 17 | 2.33% | 80.58% |
| 5 | 9.32% | 65.21% | | 19 | 2.07% | 82.65% |
| 7 | 6.21% | 71.42% | | 23 | 1.69% | 84.34% |
| 11 | 3.73% | 75.14% | | 167 | 0.22% | 100% |

A prime present to power `e` covers `1 - p^-e` of that mass, so **breadth beats
depth**: a new prime contributes its whole share, while a higher power of an
already-covered prime contributes only the `p^-e` tail. `1/17` covers every
denominator divisible by 17 (2.33%); `7^2` covers only multiples of 49 (a 0.76%
tail on top of the already-covered 7).

**Caveat, printed by the tool itself:** this weighting is over *integers*,
measured and derived. It is a prior for "which denominators occur in nature", not
a measurement of trained tensor values. Verify against real tensors before
treating the coverage column as predictive.

---

## Results per width

`E` exponent bits, `M` mantissa bits, one sign, `1+E+M` total.

| format | bits | E | M | **D** (knee) | factorisation | odd% | oddD | step cost | max-coverage alt |
|---|---|---|---|---|---|---|---|---|---|
| fp4 (e2m1) | 4 | 2 | 1 | **`2`** | 2 | 0% | 1 | 0% | — |
| fp8 (e5m2) | 8 | 5 | 2 | **`3`** | 3 | 12.4% | 2 | 33.3% | — |
| fp8 (e4m3) | 8 | 4 | 3 | **`6`** | 2·3 | 12.4% | 2 | 33.3% | — |
| fp16 (e5m10) | 16 | 5 | 10 | **`945`** | 3³·5·7 | 30.7% | **16** | 8.36% | — |
| fp16 (e5m11) | 17 | 5 | 11 | `1,995` | 3·5·7·19 | 27.2% | 16 | 2.66% | `945` @ 30.7% (+117%) |
| fp16 (e5m12) | 18 | 5 | 12 | `4,095` | 3²·5·7·13 | 32.2% | **24** | 0.02% | `3,465` @ 32.7% (+18%) |
| (width probe) | 25 | 8 | 16 | `65,520` | 2⁴·3²·5·7·13 | 32.2% | 24 | 0.02% | `51,975` @ 35.6% (+26%) |
| fp32 (e8m23) | 32 | 8 | 23 | **`8,378,370`** | 2·3³·5·7·11·13·31 | 38.2% | **128** | **0.12%** | `6,081,075` @ 39.1% (+38%) |
| fp32 (e6m25) | 32 | 6 | 25 | **`33,513,480`** | 2³·3³·5·7·11·13·31 | 38.2% | **128** | **0.12%** | `11,486,475` @ 40.7% (+192%) |
| (width probe) | 41 | 8 | 32 | `4,292,112,825` | 3²·5²·7·11·13·17·19·59 | 41.9% | 576 | 0.07% | `3,273,645,375` @ 43.4% (+31%) |
| fp64 (e11m52) | 64 | 11 | 52 | **`4,503,585,805,869,150`** | 2·3³·5²·7·11·13·17·19·23·29·31·499 | 46.7% | **6144** | **0.00%** | `3,506,298,768,697,725` @ 48.9% (+28%) |
| fp64 (e6m57) | 64 | 6 | 57 | **`143,758,249,516,606,725`** | 3⁴·5²·7²·11·13·17·19·23·29·31·37·41 | 49.9% | **23040** | **0.25%** | same (it is the maximum) |
| (width probe) | 71 | 6 | 64 | `18,401,055,938,125,660,800` | 2⁷·3⁴·5²·7²·11·13·17·19·23·29·31·37·41 | 49.9% | 23040 | 0.25% | `6,181,604,729,214,089,175` @ 50.7% (+198%) |

`oddD` is the divisor count of the **odd part**. It is the number that decides
float coverage, and the next section says why it is not the same as the divisor
count the HCN lists use.

The pick is the **knee**: walk from the finest `D` outward and keep every rung
where the *relative* gain in coverage is at least the *relative* cost in step
size. That is a one-for-one rule, not an invented constant, and it is the reason
`D = 6` wins at 3 mantissa bits (133% more coverage for 17% step) while the
coarse ends below are rejected (2% more coverage for 3-15% step).

**Every frontier extends past this knee, and its coarse end is always the worst
trade.** See "Do not take the coarse end".

### E=6 does buy fp64 coverage

`e6m57` is 64 bits with a 6-bit exponent, freeing five mantissa bits over IEEE's
`e11m52`. Those bits are worth spending: they reach further into divisor
structure, and coverage rises from 46.7% to 49.9%.

| format | D | odd% | oddD | step cost |
|---|---|---|---|---|
| e11m52 knee | `4,503,585,805,869,150` | 46.7% | 6144 | 0.00% |
| e11m52 max coverage | `3,506,298,768,697,725` | 48.9% | 11520 | 28.4% |
| e6m57 knee | `143,758,249,516,606,725` | 49.9% | 23040 | 0.25% |

The `e6m57` knee is `3⁴·5²·7²·11·13·17·19·23·29·31·37·41` — one prime further
than `e11m52` reaches (`41` instead of `37`), with deeper `3`, `5`, `7`, and a
second power of `13` on the wider row. It is the same 64 bits as `e11m52`, so
this is coverage gained for free if the `e6` range (`±2^31`) is acceptable.

An earlier draft of this section claimed the extra five bits were absorbed into
powers of two and bought nothing. That was an artifact of an incomplete
candidate set, not a property of the width: the generator had no family that
produces this shape (see "Bugs the tool hit"). With the greedy family added, the
bits clearly pay.

The same caveat as every other row applies: this is the *knee*. The frontier's
coarse end at `M = 57` reaches 50.7% (`6,181,604,729,214,089,175`) but costs
~200% step for 0.87 points; at `M = 64` the equivalent trade costs 198% step.
Rejected, same pattern.

### Divisor count is the wrong criterion for a float

The Bielefeld HCN list ranks numbers by **total divisors**. That is the right
criterion for the integers it studies and the wrong one for a float, because
**the exponent supplies every power of two for free**:

```
840 = 2³·3·5·7    32 total divisors, but only  8 odd divisors, 25.2% coverage
945 = 3³·5·7      16 total divisors, and      16 odd divisors, 30.7% coverage
```

An HCN ranking picks `840`. A float must pick `945`, which has twice the odd
divisors and higher coverage. The `2³` in `840` accounts for 24 of its 32
"divisors" and buys nothing at all.

The same inversion appears at every width where an HCN is competitive:

| width | HCN | total divs | oddD | coverage | the float pick | oddD | coverage |
|---|---|---|---|---|---|---|---|
| M=10 | `840` | 32 | 8 | 25.2% | **`945`** | **16** | 30.7% |
| M=11 | `1,260` | 36 | 12 | 29.3% | **`1,995`** | **16** | 27.2% |
| M=23 | `7,207,200` | 432 | 72 | 37.1% | **`8,378,370`** | **128** | 38.2% |
| M=32 | `3,491,888,400` | 1920 | 384 | 42.6% | **`4,292,112,825`** | **576** | 41.9% |

Rank by `oddD`, not `divs`. The HCN list is still useful — it is a good
**candidate source**, and adding it to the tool is what surfaced `32,432,400` at
`M = 25`, a number no other candidate family reached. But "highly composite" is
not the property to optimise.

At `M = 25` the HCN `32,432,400` remains a live alternative to `33,513,480`:
600 total divisors (the most under `2²⁵`), 120 odd, 38.9% coverage, at 3.33%
step. The one-for-one rule rejects it (2.0% coverage for 3.3% step), but if a
workload values the divisor structure specifically, it is the number to take.


### What each width is actually worth

**fp4 — nothing.** One mantissa bit distinguishes 1.0 from 1.5. `D = 2` is the
ceiling and is the whole format: `m` is one bit, so there are two codes per
octave. No divisor structure is representable at all. Use IEEE semantics and do
not pretend otherwise.

**fp8 — marginal, and only `1/3`.** With `M = 3`, `D = 6` gives `1/3` at
`8.33e-2` — half the step of `D = 3` for the same coverage, which is the case
that exposed the odd-forcing bug. With `M = 2` there is no room and `D = 3` at
`1.67e-1` is the whole story. Both are coarse enough that IEEE is defensible;
whether one exact `1/3` earns a 1.6–2.5e-1 step depends on whether the workload
divides by three.

**fp16 — the clear win at low cost.** `945` costs 8.36% of the step (`5.291e-4`
vs IEEE's `4.883e-4`) for `1/3, 1/9, 1/27, 1/5, 1/7`, and has **16 odd
divisors** against IEEE binary16's 1. The fifth and seventh are the point: no
binary16 can represent them at any exponent.

If a width has spare mantissa bits, the trade shifts and `1,995` becomes
attractive: 2.66% step for `3, 5, 7, 19` at 27.2%. `1,260` is the HCN there and
is the wrong pick — 36 total divisors but only 12 odd, and 29.3% coverage at a
1.6x step cost.

**fp32 — nearly free, and therefore worth doing.** `8,378,370` costs **0.12%** of
the step: you gain `3³, 5, 7, 11, 13, 31` over IEEE fp32's none, for a step
indistinguishable from the maximum. **This is the strongest argument in the
table** — at `M = 23` the divisor structure is essentially free, so there is no
reason to leave it on the table.

At `M = 25` the same structure appears as `33,513,480` at **0.12%** step cost.
Do **not** take `29,099,070`, the frontier's coarse end: it buys 1.6 more points
for 15.3% more step, a marginal value of +0.10 points per 1% — the worst rung on
that frontier by a factor of 40. `1/17` and `1/19` are not worth 15% of your
resolution.

**fp64 — coverage to `1/31`, essentially free.** `4,503,585,805,869,150` reaches
46.7% odd coverage at **0.00%** step cost (step 1.110e-16, IEEE's is 1.110e-16).
The frontier's coarse end, `4,476,510,139,701,600`, adds a single deeper power
(`31²`, +0.04 points) for 0.6% step — rejected as the worst rung, same pattern as
`M = 25`.

Note the scratch requirement: `2D - 1` exceeds `u32`, so the decode path needs
`u64` at this width — the tool reports `scratch u32:NO`. Worth it only if "no
numeric surprises under exact-match scoring" is the goal; otherwise IEEE fp64 is
fine, since at `1.11e-16` the representation error is below almost any task
tolerance.

### Do not take the coarse end

Every frontier's coarsest member maximises coverage and is **always its worst
trade**. This is structural, not a coincidence: the frontier extends until no
larger `D` adds any new prime, so the final rungs buy only tiny tails.

| width | knee (take this) | coarse end (reject) | cost of rejecting |
|---|---|---|---|
| M=25 | `33,513,480` at 38.2% | `29,099,070` at 39.7% | +1.6 points for 15.2% step |
| M=52 | `4,503,585,805,869,150` at 46.7% | `4,476,510,139,701,600` at 46.8% | +0.04 points for 0.6% step |

The tool prints a `pts/1%` column — coverage points gained per 1% of step size —
for exactly this reason. It is a warning sign, not the decision rule; the rule is
the one-for-one relative test above.

An earlier version of this handoff recommended the coarse end, and then a
weighted threshold (`+1 point per 1% step`) as the correction. Both were wrong in
different ways: the first picked the bad end, and the second needed an invented
constant that happened to reject `D = 6` at 3 mantissa bits, where 133% more
coverage for 17% of an already-useless step is obviously the right trade. The
one-for-one relative rule needs no constant and gets both cases right.

### Why fp32 has two rows

`E = 8` is IEEE's layout and reaches `1.7e38`. `E = 6` reaches only `2.1e9` but
frees two mantissa bits. iWSP's B16 wants `1e17`/`1e22` sink scales; those are a
softmax mechanism in one model, and the paper assigns that model to float64, so
`E = 6` is available for tensors that stay under `2e9`. Choose by what the tensor
holds, not by the format's maximum.

---

## Gates

- **Exactness on the advertised denominators.** Table-driven per width: the
  denominators in the table must round-trip to a value that multiplies back to
  the exact numerator.
- **No dominated candidate.** A regression guard. Forcing `D` odd produced
  `D = 3` at `M = 3` when `D = 6` dominates it; assert no selected base is
  strictly dominated by another with at least the same odd-prime coverage and a
  larger `D`.
- **Rank by `oddD`, not `divs`.** A regression guard for the criterion itself:
  at `M = 10` the pick must be `945` (16 odd divisors, 30.7%) and not `840`
  (8 odd divisors, 25.2%), even though `840` has more *total* divisors (32 vs
  16). Any ranking that prefers `840` is using the integer criterion on a float.
- **The greedy family is on the frontier.** At 57 bits the tool must include
  `143,758,249,516,606,725` and it must dominate the largest HCN
  (`112,201,560,598,327,200`): higher coverage and a smaller step. A tool that
  reports the HCN as the coverage maximum has lost the greedy family.
- **HCN enumeration is complete.** Cross-checked against an independent
  enumeration at 52, 57, and 64 bits: 132, 147, and 169 HCNs respectively,
  identical sets. Sixteen walk primes and a 64 exponent cap are sufficient — at
  most 13 distinct primes appear under `2^64`.
- **`D <= 2^M`.** `m` ranges over `0..2^M-1`, which is exactly `M` bits, so the
  maximum denominator is `2^M`, not `2^M - 1`. A tool or codec that stops one
  short silently loses the finest step at every width.
- **Unused codes are rejected.** `m >= D` is `ERROR_MALFORMED`, not rounded.
  Unused codes are a bug signal, not a rounding opportunity.
- **Round-trip over the representable grid.** Every `(s, e, m)` with `m < D`
  decodes to a value that re-encodes to the same bits.
- **Scratch width.** Decode as `(D + m)/D` and multiply back by `D`, so no
  reciprocal precision question arises; assert the scratch width per format and
  fail loudly when `2D - 1` exceeds `u32`.
- **Cross-base agreement where both are exact.** Any value exactly representable
  in both the chosen base and IEEE must decode equal. This catches sign,
  exponent-bias, and normalisation errors without depending on the mantissa base.
- **`gpu_parity_shape`** still passes: core stays `#![no_std]`, builds for
  `nvptx64` and `spirv`.

## Bugs the tool hit, so the gates exist

Recorded because each would have shipped a wrong answer silently:

1. **Infinite search.** Forcing an *odd* multiple of an *even* base decremented
   toward zero — 2^51 iterations at fp64 widths. An even base has no odd multiple
   at all.
2. **Odd-forcing as the over-correction.** Introduced while fixing (1); returned
   `D = 3` at `M = 3`, dominated by `D = 6`. The correct rule is the largest
   multiple, parity irrelevant.
3. **Dead LCM family in float mode.** An intermediate version reduced LCMs to
   their odd part, unnecessary once even `D` is allowed.
4. **Off-by-one limit.** The candidate space used `D <= 2^M - 1`, excluding
   `D = 2^M`. But `m` ranges over `0..2^M-1`, which is exactly `M` bits, so
   `D = 2^M` is representable and is the finest step the width can reach. The
   tool now reports `1024`, `8388608`, `33554432` as the finest rungs.
5. **HCN family missing.** Candidates came only from "largest multiple of a
   prime product" and "largest multiple of LCM(1..N)". Neither reaches
   `32,432,400 = 2^4*3^4*5^2*7*11*13` at `M = 25`, because the largest multiple
   of `LCM(1..13)` is a different number whose multiplier trades `3^4,5^2` for
   `31`. Adding explicit HCN enumeration surfaced it.
6. **The candidate generator under-explored at every width.** Every family took
   only the *largest multiple* of a base, which jumps over better shapes. At 11
   bits it produced `1,995` and never `945`; at 57 bits it produced nothing
   better than the largest HCN (48.95%) although `3^4*5^2*7^2*11*...*41`
   reaches 49.85% *and* is finer. Adding a greedy-coverage family fixes it: the
   knapsack is separable and concave, so marginal-value-per-bit greedy is exact.
7. **Total divisors as the criterion.** Divisor count rewards factors of two,
   which are free in a float. Ranking by total divisors picks `840` over `945`
   at 10 bits when `945` has twice the odd divisors and better coverage. The
   tool now reports `oddD` alongside `divs`.

## What this does not do

- Does not add float16/float8/float4 as runtime types. That is `fyih do` work
  tracked separately; this handoff only fixes which base each width should use.
- Does not verify the Zipf weighting against real tensor values. That is the
  obvious next measurement, and it is the one that could invalidate the whole
  approach for weights.
- Does not choose between `E = 6` and `E = 8` for fp32. That is a range decision
  per tensor, not a denominator decision.
- Ports nothing from Flammenkamp's `hcn_bene.c`. That generator computes HCNs at
  arbitrary scale with `long double` logs; the widths here need at most `2^25`,
  which the tool derives from divisor counts directly.
