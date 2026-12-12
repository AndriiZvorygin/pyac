# Mechanistic-interpretability pilot: smallest model + tooling (reconciled)

**Source:** DeepSeek's recommendation (shared by user) + my verification via SearXNG/docs/blog
**Captured:** 2026-12-12
**Status:** sorted

## TL;DR

The "smallest model" question has three valid answers that don't conflict: the **classic,
best-tooled** path (GPT-2 Small / Pythia, with pretrained SAEs + a known circuit to test
against), the **modern, same-family** path (Qwen2.5-0.5B / Qwen3-0.6B, or Gemma-3-1B /
Llama-3.2-1B, with `mi-crow` + Qwen-Scope as reference), and the **best-supported small
path** (Gemma 2 2B via Gemma Scope, with full-coverage SAEs and community tooling). All are
workable on a 3090. The pilot is about proving the *naming loop*, which is model-agnostic —
and the dictionary naming step is exactly our edge.

## The two paths

**Classic (best-supported):**
- **GPT-2 Small (124M)** — pretrained SAEs (Neuronpedia v5, Anthropic's "Scaling and
  evaluating sparse autoencoders" suite), feature browsers, and the **IOI circuit** as
  ground truth. The cheapest place to prove the loop works.
- **Pythia-70M / 160M / 410M** — EleutherAI's open SAE suite. 70M is the absolute floor
  (thin features); 160M–410M is the supported middle.

**Modern (same-family / more community):**
- **Qwen2.5-0.5B / Qwen3-0.6B** — leanest, fastest, lowest memory; strong for size. The
  trade-off: very small models can be "underpowered" for complex mechanistic analysis, so
  the features may be less robust.
- **Gemma-3-1B / Llama-3.2-1B** — a step up in capability and community/tooling. (GemmaScope
  covers Gemma 2 with 400+ SAEs; Llama-3.x is a common interpretability target.)
- **Qwen-Scope** (pretrained SAEs across the Qwen3/Qwen3.5 family) as a reference for what
  a well-trained SAE looks like.

## The well-tooled small path: Gemma 2 via Gemma Scope

A third path that stands apart from the modern options above — arguably the best-supported
small starting point, because of full coverage and community tooling:

- **Gemma Scope** (Google DeepMind, 2024) — an open-source SAE suite with **full coverage**:
  SAEs for all layers and sub-layers of Gemma 2 2B and 9B, plus select layers of 27B. Over
  **400 SAEs** and **30M+ learned features**. Uses **JumpReLU**, which beats plain ReLU at
  both detecting feature presence and estimating strength, cutting reconstruction error.
  Load via the `sae_lens` library:
  `SAE.from_pretrained(release="gemma-scope-9b-pt-att-canonical", sae_id="layer_0/width_16k/canonical")`.
  Widths 16k / 65k; explore features interactively via the Neuronpedia demo page.
- **Gemma Scope 2** (Sept 2025, arXiv 2509.21193) — the newer suite for **Gemma 3** (270M,
  1B, 4B, 12B, 27B), adding SAEs + transcoders / cross-layer transcoders / crosscoders for
  every layer and sublayer. It is not directly applicable to Gemma 2.
- The distinction matters: **Gemma Scope = Gemma 2**, **Gemma Scope 2 = Gemma 3**. For a
  small, well-covered pilot with community tutorials to follow, **Gemma 2 2B + Gemma Scope**
  is the sensible start; the newer family is covered by Scope 2.
- Community work standing on it: chain-of-thought feature analysis in Gemma-2-2B ("mathematical
  expressions," "punctuation," "specific process steps"), and the post-RLHF **"Override"**
  mechanism — base-model self-referential features replaced by a new set during generation.
  Even a 2B model yields meaningful mechanistic analysis with Scope.

## Tools (verified)

- **Qwen-Scope** — real. arXiv 2605.11887 ("Turning Sparse Features into Development Tools"),
  Qwen blog (`qwen.ai/blog?id=qwen-scope`), HF `Qwen/SAE-Res-Qwen3.5-27B-W80K-L0_50`. It
  provides layer-wise SAE features across Qwen3/Qwen3.5 backbones.
- **`mi-crow`** — real. Adam Kaniasty's engineering thesis at Warsaw University of
  Technology; a Python library for mechanistic interpretability — unified HuggingFace
  interface, TopK/L1 SAE training, concept manipulation via activation hooks. Saves the
  engineering effort of building the pipeline.
- **Neuronpedia / GemmaScope / Anthropic's GPT-2 suite** — existing pretrained SAEs +
  browsers, so you can skip SAE training and go straight to naming.
- **Rational SAE (RSAE)** — trains in ~25 min on a single consumer GPU. SAE training is no
  longer the bottleneck on a 3090.

## Suggested path (from the source)

1. **Reference first:** load the Qwen-Scope SAE and run its example code (hook a layer,
   extract feature activations) to feel how a trained SAE decomposes internal state.
2. **Pick a small model:** Qwen2.5-0.5B (max speed) or Gemma-3-1B (capability + tooling).
3. **Train:** use `mi-crow`'s `SaeTrainer` for a TopK SAE on one layer; collect activations
   on a small-but-diverse text dataset.
4. **Analyze:** inspect features that fire on specific inputs. The real test is whether you
   find interpretable concepts ("starts with a capital letter," "is a Python function,"
   "talks about weather"). Feature quality is the true measure of "big enough."

## Verification notes (what I checked)

- **Qwen-Scope, `mi-crow`: real** — confirmed via arXiv/blog/HF and Kaniasty's CV.
- **Gemma Scope / Gemma Scope 2: real** — verified (arXiv 2509.21193, "A Suite of SAEs and
  Transcoders for Gemma 3," Sept 17 2025; Google blog; `google/gemma-scope-2` GitHub;
  Neuronpedia). Scope 2 covers Gemma 3 270M–27B with SAEs + transcoders/crosscoders; Scope 1
  covers Gemma 2. The "30M+ features / 400+ SAEs" counts for Gemma Scope are consistent with
  the published suite.
- **Gemma-3-1B "tool-selection SAEs": not directly verified.** GemmaScope covers Gemma 2
  (400+ SAEs), not specifically Gemma 3; the "tool selection" behavior claim is plausible
  but I could not confirm it.
- **Model claims** (Qwen2.5-0.5B speed/low memory; Llama-3.2-1B zero-shot leader): plausible
  and consistent with known small-model benchmarks, but not independently verified here.
- **Qwen-Scope coverage nuance:** the source text said "pretrained SAEs for Qwen3-8B," but
  the actual Qwen-Scope spans Qwen3/Qwen3.5 backbones and the flagship HF example is 27B —
  8B is within the family, but not the marquee model.

## Relevance to us

- This is the bridge between our **grounded dictionary** and model interpretability: the
  naming step (SAE feature → dictionary word → rulings log) is the same skill our strata
  discipline already exercises. `mi-crow` + Qwen-Scope give us the plumbing; the dictionary
  gives us the *names*.
- **Model choice for us:** Qwen3-0.6B / Qwen2.5-0.5B ties the pilot to the strata family;
  GPT-2 Small is the cheapest to *prove the loop*; Qwen4-35B is saved for later (a heavy
  SAE over a 35B residual stream).
- The **"rulings log"** idea (the earlier `.en.pya` suggestion) is the right ledger for
  this: a chronological record of "this SAE direction → this dictionary name,
  accepted/rejected." That's the feature-naming audit trail.

## Related

- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)
- Prior landscape note: [agent-language-landscape.md](../notes/agent-language-landscape.md)