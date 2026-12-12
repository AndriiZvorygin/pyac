# iWSP → IwspEvaluator → Gate-5: the evaluation half is already built

**Source:** synthesis — iWSP paper (arXiv 2611.18114) + the repo's existing iWSP material
**Captured:** 2026-12-12
**Status:** sorted

## TL;DR

The iWSP paper (arXiv 2611.18114) operationalizes the "fundamental shift" — an LLM agent
writes model weights as interpretable code, no backprop, scored by a fixed evaluator. The
repo has **already built the evaluation half** of this: the `IwspEvaluator` scores candidate
weight-programs against visible + held-out references behind a sealed held-out gate, and
`design-handoff.md` already analyzes the paper from the source. What's missing is the
**generation half** — an agent actually writing Pyac weight-programs against that evaluator
and climbing the seed ladder.

## The paper (verified)

- **arXiv 2611.18114**, "Interpretable Weight-Space Programming Builds Transparent
  Transformers and Brain-Encoding Models" (iWSP). Yash Mehta, Chandan Singh, Jianfeng Gao +
  Microsoft Research / JHU / Columbia / NYU, 13 Nov 2026.
- An LLM agent (the paper names **Claude Code**) hand-writes weights and features in code,
  no gradient-based training, iterating against a fixed evaluator.
- The 166-parameter / 13-algorithmic-task / 100%-accuracy claims check out (corroborated via
  the dair.ai and agihunt summaries of the paper).

## What the repo already holds

- **[design-handoff.md](../notes/design-handoff.md)** (2026-11-27) — a *source-read*
  analysis of the paper's precision claims: float64 only for Multiplication (190) and
  Smallest-prime-factor (181); the `1e17`/`1e22` is a softmax-sink mechanism, not storage;
  float64 is required there for *cancellation* (relative error < 5e-11). It explicitly notes
  it read the source "not from our summary," because a numeric-format decision was briefly
  built on a misreading.
- **[IwspEvaluator](../../crates/pyac/tests/iwsp_evaluator.rs)** — scores a candidate
  weight-program (a `PyacPack`) against visible + held-out references, with a `seal()` that
  exposes the held-out set only through a consuming evaluation. That is the anti-"teaching to
  the test" gate.
- A referenced **iWSP capability order** (scale → add → sum → max → softmax → attention →
  block) mapped against the VLIW core's kernel gaps — attention is not reachable until the
  matrix-matrix product (B2) exists.
- The framing that matters: *"the most useful thing iWSP offers is not numeric. It is a
  worked self-improvement loop with a non-scalar fitness signal"* — **Gate 5** of the GI-OS
  analysis (mutation → evaluate → select → keep), the gap
  [guard-integration.md](../design-specification/guard-integration.md) names.

## The gap

The **evaluation half is built** (IwspEvaluator + sealed held-out gate + the capability
ladder). The **generation half is not**: no agent yet writes Pyac weight-programs against
that evaluator. The concrete next rung is an agent climbing the seed ladder — starting where
the kernels already exist (scalar product, softmax, argmax) — gated by the sealed held-out
eval. That is the missing mutation → evaluate → select → keep loop, made real.

## Verification caveat on the shared summary

The user-shared summary of iWSP is consistent with the real paper, with a few specifics I
could **not** verify: the 1515 word-pattern neurons, the 200-word rebuild test, the $17,500
cost figure, and "Claude Opus 5.5" (the paper names the agent as *Claude Code*; the version
is unconfirmed). Given the repo's own note about catching a misreading, treat those as
unverified leads.

## Related

- Repo analysis: [design-handoff.md](../notes/design-handoff.md)
- Evaluator: [iwsp_evaluator.rs](../../crates/pyac/tests/iwsp_evaluator.rs)
- Gate 5: [guard-integration.md](../design-specification/guard-integration.md)
- Prior: [2026-12-12-sae-naming-pilot.md](2026-12-12-sae-naming-pilot.md)