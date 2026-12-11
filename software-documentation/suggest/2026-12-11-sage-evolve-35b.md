# Sage-Evolve-35B: real model, mostly accurate post, two generous framings

**Source:** X post by @heRiverYY — https://x.com/heRiverYY/status/2131229989391466555
**Model:** HuggingFace `internlm/Sage-Evolve-35B` — https://huggingface.co/internlm/Sage-Evolve-35B
**Captured:** 2026-12-11
**Status:** sorted

## TL;DR

The model is real and the post's numbers check out against the model card. Two
framings are generous: the LiveCodeBench Pro score is not actually the best, and
the "outperforms same-scale rivals" sweep is self-reported and under fact-check
scrutiny.

## What the model is

Sage-Evolve-35B is a 35B-parameter MoE (3B active) from Shanghai AI Laboratory /
InternLM, MIT-licensed, produced by **Sage Evolve 1.0** — an automated post-training
self-evolution framework. Autonomous research agents run a verifiable loop
(`diagnosis → planning → data construction → training → outcome validation`) under
"black-box dynamic capability observation": test items, task-construction strategies,
and scoring are hidden from the training side so observation can't be gamed. It starts
from Qwen3.5-35B-A3B-Base.

## Verification

- HuggingFace API: `internlm/Sage-Evolve-35B` exists (created 2026-12-03, MIT, tags
  `qwen3_5_moe`, `self-improvement`, `post-training`, `long-context`), plus
  bartowski/mradermacher GGUF quantizations (the bartowski build alone has ~38k downloads).
- The model card confirms the framework, the loop, the full 14-benchmark table, and the
  harness support (4 agent CLIs: Codex, Claude Code, OpenCode, DeepSeek; 5 training
  backends: XTuner, verl, slime, miles, AReaL).

## Claim by claim

| Post says | Card says | Verdict |
|---|---|---|
| Shanghai AI Lab open-sourced it | HF `internlm/Sage-Evolve-35B`, MIT | **accurate** |
| 35B MoE, 3B active | "35B total / 3B active" | **accurate** |
| MIT license | `license: mit` | **accurate** |
| self-evolution loop (diagnosis→…→training) | "diagnosis → planning → data construction → training → outcome validation" | **accurate** (post paraphrases; drops "outcome validation," adds "experience update") |
| supports Xtuner/verl/slime + Codex/OpenCode | 5 backends + 4 CLIs (superset of the post's list) | **accurate** |
| MRCR v2 (256K) 95.84, "far ahead of same-scale rivals" | 95.84 — best overall *and* best comparable-scale; next rival is 85.71 | **accurate** |
| LiveCodeBench Pro 81.16 "high score" | 81.16 — but Qwen3.8-27B (85.27) and DeepSeek-V4.1-Flash (86.97) are higher | **number accurate, framing generous** |

## The nuances the post omits

- **LiveCodeBench Pro is not its best.** 81.16 beats the 50.14 base and several rivals,
  but it is third-or-worse on that benchmark. The post calls it a "high score" without
  noting it isn't the top.
- **The "first among comparable-scale on 10 of 14 benchmarks" claim is self-reported.**
  The card's own table supports 10/14, but a fact-check piece ("the 9-of-13 Claim
  Checked") is scrutinizing it, and the technical report is still "Coming Soon."
- **No official blog post / press release.** The fact-check notes the release is the HF
  upload + project page + GitHub, not a dated lab announcement.

## Verdict

A real model with a genuinely interesting idea — black-box-isolated self-evolution that
resists score gaming. The post is mostly accurate; the headline numbers are real. But it
picks the two most flattering framings (MRCR "far ahead," LiveCodeBench "high score") and
omits that the LiveCodeBench number isn't the best and the sweep claim is unverified.

## Relevance notes (for us)

- "Black-box dynamic observation" — hiding test items from the training side so
  observation can't be gamed — rhymes with this repo's byte-identity gates: an evaluation
  the trained system can neither see nor optimize against.
- "Dynamic task banks that update when progress plateaus" is a concrete answer to
  benchmark saturation. Worth borrowing when we decide how to gate our own changes.

## Related

- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)