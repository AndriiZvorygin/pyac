# Handoff 4 — fixed-point scale 5040, and the default 16-bit float base 840

Date: 2026-11-30. Baseline `8872955`. Follows the parallel-execution handoffs;
independent of them.

Two parts, independent of each other:

1. **The 16-bit float base is 840, not 1024.** `fyih do` already *names* a
   16-bit float — `fyih` marks float, `do` is the 16-bit width word (a scalar's
   width defaults to `do`, per ISA §4.1.1). What does not exist yet is any
   arithmetic behind that name: `float.rs:52` rejects `scalar_bytes != 4` and
   `storage_vector.rs:193` accepts only widths 4 and 8. So the type designation
   is fine; the implementation is missing.
   Interim: use IEEE binary16 for `fyih do` until the base-945 path exists.
   See "Part B" below.
2. **`fixed16` scale: 46656 → 5040, signed.** See "Part A" below.

Part B is the larger change and is what makes `fyih do` usable for ML tensors.
Part A is small and corrects a live defect.

## Part A — the fixed-point defect

`FIXED16_SCALE = 46_656` (`crates/pyac-vliw-core/src/semantics_runtime/fixed16.rs:5`).
46656 = 2⁶·3⁶ is a hand-assembled factorisation, not a member of the
superior-highly-composite-number sequence. It fails on three counts:

1. **It cannot hold ±1 once signed.** `32767 / 46656 = 0.702`. If a sign bit is
   added, the current scale becomes unusable for *any* value reaching 1.0. This
   is a range failure, not a precision tradeoff.
2. **It misses the denominators that occur.** Coverage of `q` in 2..16:
   - 46656: `2,3,4,6,8,9,12,16` — **8 of 15**, missing 5, 7, 10, 11, 13, 14, 15
   - 5040: `2,3,4,5,6,7,8,9,10,12,14,15,16` — **13 of 15**, missing only 11, 13
3. **The error on those misses is systematic, not random.** `1/5`, `1/7`, `1/10`
   and `1/14` are off by a fixed amount of the same sign on every term, so the
   bias grows *linearly* with accumulation rather than as `√N`. Measured: 768
   terms of exactly `1/3` sum to `256` exactly under 5040, but to `256.0078`
   under a power-of-two scale — a bias 2.8× larger than the accumulated
   measurement noise it sits alongside.

## Part A — why 5040

`5040 = 7! = 2⁴·3²·5·7`, 60 divisors, the largest SHCN that still fits a signed
16-bit numerator with usable range.

| property | value |
| --- | --- |
| range (signed i16) | **±6.5014** |
| step | 1.984×10⁻⁴ |
| half-step (error bound) | 9.921×10⁻⁵ |
| divisors ≤ 16 | 13 of 15 (misses 11, 13) |
| exact | 1/2, 1/3, 1/4, 1/5, 1/6, 1/7, 1/8, 1/9, 1/10, 1/12, 1/14, 1/15, 1/16 |

Range ±6.5 covers the LLM quantities that matter: normalised weights (typically
within ±4), post-LayerNorm activations (≈±6), attention logits after scaling,
probabilities, mixing coefficients and normalised proportions. It does **not**
cover residual streams, 1e10-scale registers, or 1e17/1e22 sink scales — those
stay on float32/float64, as `software-documentation/design-specification/27-pyash-vliw-isa.md` B16 already says.

### Why not the alternatives

- `27720` (±1.18): finer step (3.6e-5) and 13/15 coverage including 1/11, but the
  range is too small for weights. Useful only for a probability-only section.
- `2520` (±13.0): 48 divisors, misses 11/13/16. The choice if a section needs
  ±8…13.
- `32768` (Q0.15, ±1.0): covers only 2,4,8,16 — 4 of 15. Correct only for
  float-derived data, which no 16-bit `D` can hold exactly anyway.
- `46656`: retired by this handoff.

**Why not keep it unsigned.** The corpus is full of signed quantities — weight
matrices, centred activations, logits, differences. An unsigned-only format
cannot represent any of them, and `SUBTRACT` with `left < right` being a domain
error (`fixed16.rs:60`) means subtraction is not closed. Signing is required for
the format to be usable at all.

## Part A — the arithmetic

Signed `i16` numerator `n` means the value `n / 5040`. All operations stay on
integers, so every result is bit-exact and reproducible — the property the
CPU/CUDA parity gates depend on.

- **literal**: `n` in `-32768 ..= 32767`, value `n/5040`
- **PLUS**: `a + b`, saturate or error at ±32768 (see decision below)
- **SUBTRACT**: `a - b`; now closed, unlike today
- **MULTIPLY**: `round_half_even(a·b, 5040)`
- **DIVIDE**: `round_half_even(a·5040, b)`; `b == 0` → `ERROR_DIVISION_BY_ZERO`
- **intermediate bounds** (verified): `|a·b| ≤ 32767² = 1,073,676,289` fits
  `u32`; `|a·5040| ≤ 165,145,680` fits `u32`. No widened intermediate is needed.

`rounded_fixed16` already implements round-half-to-even correctly for the
unsigned case; the signed version needs the sign extracted first (round on the
magnitude, re-apply the sign), because truncating division rounds toward zero.

## Part A — decisions to settle before coding

1. **Overflow behaviour.** Today: `ERROR_FIXED16_DOMAIN` on out-of-range
   (`checked_fixed16`, `fixed16.rs:92`). Options: keep the error, or saturate.
   Saturation is the DSP convention and keeps long sums running; an error is
   easier to diagnose and matches the current contract. **Recommendation: keep
   the error** — silent saturation is the one failure mode fixed point has that
   floats do not, and this project prefers named failure over silent wrongness.
   If saturation is chosen, it must be a distinct, documented behaviour and
   tested at both ends.
2. **Is this a new format or a change to the existing one?** Changing
   `FIXED16_SCALE` in place changes the meaning of every existing 16-bit codelet
   and every stored value. Two options:
   - **Change in place.** Simplest; the format has one meaning. Requires
     updating `crates/pyac/examples/vliw_reference.rs:14`,
     `crates/gpu/worker/src/gpu/result.rs:101,103` and `gpu/tests.rs:195`, which
     all hardcode `/ 46_656.0` and `"denominator": 46_656`.
   - **New format, new quote.** `VALUE_FIXED16_SIGNED` with a distinct
     `FIXED16_QUOTE` sort/header, leaving the old one for compatibility.
   **Recommendation: change in place**, with the old constant documented as
   retired. The format has no external producers, the volume is a build artifact,
   and two near-identical 16-bit formats is the kind of ambiguity that produced
   the original defect.
3. **Per-section scale.** 5040 is a global default. A descriptor-level scale
   (one more field where `element_type_of` already reads type and width) would
   let a probability section use 27720 and a weight section use 5040. **Out of
   scope for this handoff** — note it as the natural follow-up, do not build it
   now.

## Part A — files that must change

| file | change |
| --- | --- |
| `crates/pyac-vliw-core/src/semantics_runtime/fixed16.rs` | `FIXED16_SCALE` 46656 → 5040; signed read/write; signed rounding; signed range check |
| `crates/pyac-vliw-core/src/semantics_runtime/vocabulary.rs` | `VALUE_FIXED16` (kind 10) stays; add a signed range constant if useful |
| `crates/pyac/examples/vliw_reference.rs:14,16` | `46_656` → `5040`, and sign handling in the JSON |
| `crates/gpu/worker/src/gpu/result.rs:101,103` | same |
| `crates/gpu/worker/src/gpu/tests.rs:195` | same |
| `crates/pyac-vliw-core/src/semantics_runtime/tests/basic.rs:379-460` | rewrite the two fixed16 tests for signed values and the new scale |
| `crates/pyac/tests/pack_execution/numeric.rs:154` | signed pack path |
| `crates/pyac/src/lib.rs:106`, `execution/pack.rs:113`, `execution/programlet.rs:190` | `PyacValue::Fixed16(u16)` → a signed carrier (`i16`), so the host surface does not silently reinterpret negatives |
| `software-documentation/design-specification/27-pyash-vliw-isa.md` | state the scale, the range, the sign, and the rounding rule; note ±6.5 does not cover B16's wide dynamics |

Do not change `ERROR_FIXED16_DOMAIN` or its vocabulary word (`hgot hnuc`).

## Part A — gates

- **Exact rationals are exact.** `1/3`, `1/5`, `1/7`, `1/10`, `1/14`, `2/7`,
  `3/7`, `1/6`, `1/9`, `1/12`, `1/15`, `1/16` all round-trip to a value that
  multiplies back to the exact numerator. Table-driven; this is the whole point.
- **Accumulation exactness.** 768 terms of exactly `1/3` sum to exactly `256`.
  Also `1/7` and `1/5`, which fail under a power-of-two scale — assert those
  explicitly so the regression cannot return silently.
- **Sign is round-tripped.** Negative literals, negative arithmetic results, and
  `SUBTRACT` with `left < right` producing a negative rather than a domain error.
- **Rounding is half-to-even** in all four quadrants (++, +−, −+, −−), including
  the exact-tie cases already covered for the unsigned format.
- **Both range ends report `ERROR_FIXED16_DOMAIN`** (or saturate, per decision 1)
  and the boundary value itself is accepted.
- **Division by zero** unchanged.
- **CPU/CUDA parity**: the existing fixed16 pack fixture must pass through the
  worker unchanged, and the JSON `denominator` field must report 5040.
- **`gpu_parity_shape`** still passes: core stays `#![no_std]`, builds for
  `nvptx64` and `spirv`.

## Part B — `fyih do`, the 16-bit float

> **Superseded by `software-documentation/notes/float-base-handoff.md`.** The base-840 recommendation
> below is correct for **fixed point**, where an even `D` is needed to represent
> `1/2`. For a **float** the exponent supplies every power of two, so an even `D`
> wastes mantissa bits; the float answer is **`945 = 3³·5·7`** (finer *and*
> better-covering than 840). See the newer handoff for the per-width table.


### What `fyih do` already is

`fyih` marks float; `do` is the 16-bit width word (ISA §4.1.1: "the width word
types the literal: `po` is 8-bit, `do` is 16-bit, `pu` is 32-bit, `tl6h` is
64-bit"). So **`fyih do` is the type designation for a 16-bit float and needs no
new vocabulary.** It is written in source as `do hyik fyih tyut` = float16(1.2).

What is missing is everything behind the name:

- `float.rs:52` requires `header.scalar_bytes == 4`, so a 16-bit float literal is
  rejected as malformed.
- `float.rs:167` accepts only `scalar_bytes` 4 or 8 for the vector path.
- `storage_vector.rs:193` accepts only `element_width` 4 or 8.
- No `VALUE_FLOAT16` exists; `vocabulary.rs` stops at FLOAT32/FLOAT64/FIXED16.

So the vocabulary is done and the runtime is absent — the same shape as the
`do`/`po`/`pu` lookup defect fixed earlier.

### The format: base 840, not 1024

```
value = (-1)^s × (1 + m/840) × 2^(e - 15)      s:1  e:5  m:10
```

Same 1/5/10 field split as IEEE binary16. **The only change is the mantissa
base: 840 instead of 1024.** IEEE is `(1 + m/1024) × 2^(e−15)`.

`840 = 2³·3·5·7` — 32 divisors.

### Why 840

In a float, powers of two are free: `1/2` is `1.0 × 2⁻¹`, `m = 0`, whatever the
base. So the mantissa base only has to supply the **odd** factors. Of the
denominators 3, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, the base `840` covers
**eight**, and `1024` covers **none**:

| value | decomposition | m | 840 | IEEE |
| --- | --- | --- | --- | --- |
| 1/3 | 1.3333 × 2⁻² | 280 | **exact** | 8.1e-5 off |
| 1/5 | 1.6 × 2⁻³ | 504 | **exact** | 4.9e-5 off |
| 1/6 | 1.3333 × 2⁻³ | 280 | **exact** | 4.1e-5 off |
| 1/7 | 1.142857 × 2⁻³ | 120 | **exact** | 3.5e-5 off |
| 1/10 | 1.6 × 2⁻⁴ | 504 | **exact** | 2.4e-5 off |
| 1/12 | 1.3333 × 2⁻⁴ | 280 | **exact** | 2.0e-5 off |
| 1/14 | 1.142857 × 2⁻⁴ | 120 | **exact** | 1.7e-5 off |
| 1/15 | 1.0667 × 2⁻⁴ | 56 | **exact** | off |
| 1/9 | needs 9 ∤ 840 | — | no | no |
| 1/11, 1/13 | — | — | no | no |

`840` is the best 10-bit base for this: `720` and `960` also reach 7 of 11 but
`720` misses 7, which is the most common of the odd denominators. `1008` and
`504` cover 7 and 9 but miss 5 and 10.

### The cost, measured

| | IEEE binary16 | base 840 |
| --- | --- | --- |
| octaves | 30 | 30 |
| max | 65504 | 32768 |
| steps per octave | 1024 | 840 |
| half-step at [1,2) | 4.88e-4 | **5.95e-4** |
| code use | 100% | 82% |
| exact 1/3, 1/5, 1/7 | no | **yes** |

**22% coarser** (`5.95e-4 / 4.88e-4 = 1.22`) in exchange for exact 3rds, 5ths,
6ths, 7ths, 10ths, 12ths, 14ths and 15ths. And `2^15/2^15` — the exponent field
is untouched, so the full 30-octave range survives.

Two consequences to state plainly:

- **184 of every 1024 mantissa codes are unused per octave.** They must be
  rejected, not silently mapped — an unused code is a bug signal, exactly like
  `do` reporting "no dictionary entry" was.
- **No subnormal trick.** IEEE uses `e=0` for gradual underflow; with base 840 the
  subnormal rule is still `m/840 × 2⁻¹⁴`, so it works, but state it explicitly
  rather than inheriting IEEE's implicit-leading-1 rule.

### Interim: IEEE binary16

Ship `fyih do` as IEEE binary16 first. It is a complete, testable path with the
same 1/5/10 layout, so the *plumbing* (value kind, literal decode, vector decode,
host carrier, JSON, parity) gets built and proven once. Swapping the mantissa base
afterwards touches only the encode/decode arithmetic and one rounding helper.

The interface between the two is a single function each way:

```
decode_16(bits) -> f64        // minutes to change
encode_16(f64)  -> bits       // the rounding rule lives here
```

Build both against these two signatures with an `enum Float16Base { Ieee, Base840 }`
selected by a build-time feature or an ISA profile constant. Do **not** ship both
in one binary without a format discriminator — that is the ambiguity that
produced the 46656 defect.

### Why compare before committing

Base 840 is a *prediction*: that the values a real model produces land on
small-denominator rationals often enough that exactness beats the 22% coarser
step. That is testable:

1. Run the same model in IEEE binary16 and base 840.
2. Measure final-task loss/perplexity, not per-value error — a 22% coarser grid
   may cost nothing if the model is noise-limited.
3. Measure how many activations and weights actually land on `p/q` with `q | 840`
   at each layer. If that fraction is near zero, base 840 is a pure loss and IEEE
   should stay the default.

If the comparison is inconclusive, keep IEEE — it is the interoperable choice and
the interim path already works.

### What the divisor base does NOT buy (checked against the source)

The case for base 840 was partly built on iWSP needing exact small-denominator
fractions. Reading arXiv:2611.18114v1 directly corrects that:

- The paper states a format for **two of seventeen** models: Multiplication (190)
  and Smallest prime factor (181), both "float64". The other fifteen say nothing.
- The `1e17`/`1e22` figures are a **softmax-sink mechanism** in one model, not a
  storage requirement — the sink makes softmax degenerate to a plain exponential,
  producing a ~27-nat logit gap and ~1e-12 attention leakage. Range comes from the
  arithmetic, not from storing 1e22.
- Multiplication needs **>34 bits**: it computes `X = P - V + 0.5` with operands
  near 1e10, so catastrophic cancellation turns relative error into absolute
  error, and `floor(X/place)` must be exact. Required relative accuracy is
  `0.5/1e10 = 5e-11`. No 32-bit format reaches this, and a divisor-rich base is
  *worse* than plain fp32 here (6.9e-7 vs 3.0e-8 relative) because it trades
  resolution for exactness.
- The denominators those models use are powers of ten and `11111 = 41 x 271`.
  `11111` cannot be made exact in 32 bits (`11111 x 720720 = 8.0e9 > 2^25`), and
  the paper does not require it to be — it requires ~1e-12 *relative* accuracy.

So the correct claim for base 840 is narrower: it makes a **core set of small
rationals exact at 16 bits**, at a 22% step cost, which helps exact-match verdicts
(`floor`, `argmax`, integer comparisons) in integer-heavy authored models — not
"matches float64 precision". Justify it by that, or by determinism, not by iWSP's
float64 models.

### Part B gates

- **Exact rationals are exact.** The eight in the table above, table-driven,
  asserted through both the literal path and the vector path.
- **Unused codes are rejected.** `m >= 840` is `ERROR_MALFORMED`, not rounded.
- **Round-trip on the representable grid.** Every `(s, e, m)` with `m < 840`
  decodes to a value that re-encodes to the same bits.
- **Range matches IEEE.** Same `e` field, so `65504 → 32768` is the only
  difference at the top; state the max explicitly and test both ends.
- **Cross-base agreement where both are exact.** Any value exactly representable
  in both bases must decode equal — this catches sign, exponent-bias, and
  normalisation errors without depending on the mantissa base at all.
- **`gpu_parity_shape`** still passes.
- **No IEEE-vs-840 mixing in one pack** without an explicit discriminator.

## Part B — what this does not do

- Does not add bfloat16 or FP8. Both need the same value-kind plumbing; do them
  after `fyih do` works.
- Does not change `fyih pu` (float32) or `fyih tl6h` (float64), which stay IEEE.
- Does not settle the default until the comparison in "Why compare before
  committing" is run.

## What this does not do (either part)

- Does not add bfloat16 or FP8; those need the same value-kind plumbing that
  Part B introduces for `fyih do`, so they are strictly later work.
- Does not add a per-tensor scale (Part A, decision 3).
- Does not change `VALUE_FIXED16`'s number, so existing type descriptors stay
  valid.
- Does not change `fyih pu` (float32) or `fyih tl6h` (float64).

## Order (both parts)

**Part A** (small, do first — it is a live defect):

1. Settle decisions 1 and 2 (overflow behaviour, change-in-place vs new format).
2. Change `FIXED16_SCALE` and sign the arithmetic; make the exact-rational and
   accumulation tests red first, then green.
3. Update the host/value surfaces that hardcode 46_656 (`examples`, `gpu/result`,
   `gpu/tests`) so the reported denominator is not stale.
4. Update `PyacValue::Fixed16` to a signed carrier.
5. Update the ISA doc: scale, range, sign, rounding rule, and the explicit note
   that ±6.5 does not cover B16's 1e10/1e17/1e22 registers.

**Part B** (larger, after Part A):

6. Add `VALUE_FLOAT16` and the 16-bit literal/vector decode paths, shipping
   **IEEE binary16** first. Do not change the mantissa base yet. This proves the
   plumbing: value kind, host carrier, JSON, parity, and the two
   `decode_16`/`encode_16` seams.
7. Relax `float.rs:52`, `float.rs:167`, and `storage_vector.rs:193` to accept
   `scalar_bytes == 2`, with the unused-code and range gates above.
8. Swap the mantissa base to 840 behind the seam; assert the eight exact
   rationals and the 82% code-use rule.
9. Run the comparison in "Why compare before committing" and record the result.
   Keep IEEE as the default unless base 840 measurably wins.

**Both:**

10. Full suite with `PYAC_REFERENCE_VOLUME`; all-target build; core with and
    without default features; `gpu_parity_shape`.

## Choosing a denominator: `software-documentation/notes/best_mantissa_base.py`

Do not pick a base by eye — 46656 was chosen that way. Run:

```
python3 software-documentation/notes/best_mantissa_base.py --bits 10  --require 2 12
python3 software-documentation/notes/best_mantissa_base.py --bits 16  --require 2 16
python3 software-documentation/notes/best_mantissa_base.py --bits 25  --require 2 16
```

It reports the **Pareto frontier** of (step, divisor count) rather than a single
winner, because the two pull against each other:

- **step**: a larger `D` gives finer spacing, `half-step = 1/(2D)`;
- **divisors**: a divisor-rich `D` makes more fractions exact.

It also names what a richer base actually gains and loses:

```
exactness lost by richest : none
exactness gained          : none
```

When both say "none", the extra divisors are decoration and the finer step wins.
That is the test that settled `33,153,120` (576 divisors, 98.8% code use) over
`32,432,400` (600 divisors, 96.7%) at 25 bits: both cover the requirement, so the
600-divisor option pays 2.2% step size for coverage above it.

`--require LO HI` is the **hard constraint**: the smallest denominator that must
be exact. It must come from what the workload computes, not from a guess. The
script fails loudly if the LCM does not fit the code space.

Reference answers for the widths in play:

| bits | requirement | best `D` | half-step | divisor-rich alternative |
| --- | --- | --- | --- | --- |
| 10 (`fyih do`) | 2..7 | 840 | 5.95e-4 | 1024 (no odd divisors) |
| 16 | 2..12 | 55,440 | 9.02e-6 | 27,720 (finer, 42% codes) |
| 25 | 2..16 | 33,153,120 | 1.51e-8 | 32,432,400 (600 divisors) |

## One caution for the reviewer

`1/11` and `1/13` remain inexact under 5040 **and** under base 840 — they need a
factor of 143 that no 16-bit denominator can hold alongside 5 and 7. If a tensor
is genuinely split eleven- or thirteen-ways, both formats inject the systematic
bias this handoff exists to remove. The correct fix there is a per-section scale
(Part A, decision 3), not a different global constant.
