# ISTA GSQ-RCO Qwen4 quants: real; the 100.2% is one build, not the family

**Source:** X post by @BaiZhongzh20198 (老枪) — https://x.com/BaiZhongzh20198/status/2131231837435703613
**Model:** HuggingFace `ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF` — https://huggingface.co/ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF
**Captured:** 2026-12-11
**Status:** sorted

## TL;DR

The quants are real (ISTA-DASLab, two arXiv papers, 2.2M downloads). The post's headline
numbers — 69GB→14GB and 100.2% on five benchmarks — are true, but **for the IQ3_XXS build
specifically**, presented as if they characterize the whole family. The "4GB GPU minimum"
is the post's own extrapolation, not the card's. On token speed: no head-to-head is
published, but the IQ3_XXS build reads ~28% fewer bytes per token than our UD-IQ4_XS, so
a faster decode on the 3090 is plausible — and it would free ~5GB of VRAM.

## What it is

Non-uniform GGUF quantizations of Qwen4-35B-A3B (35B MoE, 3B active/token, 256 experts,
hybrid Gated-DeltaNet + sparse attention), produced by two methods from the Institute of
Science and Technology Austria's Deep Algorithms and Systems Lab:

- **GSQ** (Gumbel-Softmax Quantization, arXiv 2604.18556) — learns per-coordinate grid
  assignments + per-group scales, closing most of the scalar-vs-vector-quantization gap
  at 2–3 bits.
- **RCO** (Riemannian Constrained Optimization, arXiv 2605.00649) — assigns one quant
  type per tensor under an exact total-size budget, via gradient search on the task loss.

Four builds: IQ2_S (2.75 bpw), Q2_K_XL (3.00), IQ3_XXS (3.25), IQ3_S (3.50). Each is a
standard GGUF, so it runs on llama.cpp with Qwen4 support (PR #33626) or the Strata Engine.

## Verification

- HF API: `ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF` exists (created 2026-12-05, Apache-2.0,
  2.24M downloads, 1525 likes), `base_model: Qwen/Qwen4-35B-A3B`, `pipeline_tag:
  image-text-to-text`. A large fork ecosystem hangs off it (abliterated/uncensored/Strata
  variants), which is itself evidence the quants are usable.
- The card's benchmark table (measured at reasoning effort `xhigh`, vs the BF16 base):

  | Build | bpw | On GPU | AIME25 | GPQA-D | LCB v6 | TB 2.1 | DeepSWE | Task avg | Recovery |
  |---|---|---|---|---|---|---|---|---|---|
  | Base (BF16) | 16 | 69.06 GB | 95.33 | 88.72 | 70.86 | 61.8 | 62.8 | 75.91 | 100.0% |
  | GSQ-RCO IQ2_S | 2.75 | 11.88 GB | 92.33 | 86.03 | 68.38 | 57.3 | 57.5 | 72.31 | 95.3% |
  | GSQ-RCO Q2_K_XL | 3.00 | 12.96 GB | 92.67 | 87.54 | 68.95 | 55.1 | 60.2 | 72.88 | 96.0% |
  | GSQ-RCO IQ3_XXS | 3.25 | 14.03 GB | 95.00 | 87.54 | 71.24 | 62.9 | 63.7 | 76.08 | **100.2%** |
  | GSQ-RCO IQ3_S | 3.50 | 15.11 GB | 94.33 | 86.20 | 72.19 | 59.6 | 61.1 | 74.67 | 98.4% |

## Claim by claim

| Post says | Card says | Verdict |
|---|---|---|
| Austrian IST released a high-precision quant of Qwen4-35B-A3B | ISTA-DASLab; GSQ + RCO; two arXiv papers | **accurate** ("high-precision" is loose — these are 2.75–3.5 bpw quants that *preserve* quality) |
| GPU weights 69GB → 14GB | Base BF16 = 69.06 GB on GPU; IQ3_XXS = 14.03 GB on GPU | **accurate for IQ3_XXS** (family spans 11.88–15.11 GB; post doesn't say which build) |
| Five-benchmark average = 100.2% of original | IQ3_XXS = 100.2%; but IQ3_S 98.4%, Q2_K_XL 96.0%, IQ2_S 95.3% | **number accurate, framing generous** (100.2% is the best build, not the family) |
| Runs on 4GB GPU + memory; 16GB recommended | Card states no 4GB minimum; on-GPU sizes are 11.9–15.1 GB | **4GB is the post's extrapolation** (via CPU offload); 16GB roughly fits IQ3_XXS/Q2_K_XL |
| Supports image recognition + coding | `image-text-to-text`, mmproj vision projector (0.90 GB); LCB v6 / Terminal-Bench / DeepSWE agentic-coding benchmarks | **accurate** |
| Connects to DeepSeek Harness for local agent tool-calling | Card names the **Strata Engine** (OpenAI-compatible localhost endpoint), not DSH | **functionally true, attribution loose** (DSH works with any OpenAI-compatible endpoint, as ours does) |

## The nuances the post omits

- **The n-gram table is a separate 20B-parameter download.** Qwen4-35B-A3B carries a
  20.5B-param n-gram embedding that ships as its own file — 40.96 GB (BF16) or 21.76 GB
  (Q8_0) — read from SSD, memory-mapped, never in VRAM. The post's "14GB" is the *weight*
  footprint only; total disk is larger. (It does not affect speed: one row lookup per
  token, and the table's type "has no effect on speed.")
- **100.2% is within noise of 98.4%.** The card itself says the IQ3_XXS↔IQ3_S gap is
  noise (one AIME25 answer = 0.33 pts; SE ≈ 2 pts on AIME25/GPQA), and Terminal-Bench /
  DeepSWE ran with a single seed.
- **Runtime is specific.** Needs llama.cpp with the Qwen4 support PR (#33626) or Strata —
  not any llama.cpp build.
- **MTP speculative decoding is the only speed number given:** 0.9–1.5× generation on an
  H200 (3 prompts, greedy), from the bundled multi-token-prediction layer (0.49 GB).

## Verdict

A real model from a real lab with real papers. The post is a mostly-accurate
popularization: its two headline numbers (69→14 GB, 100.2%) are true *for the IQ3_XXS
build* but presented as characterizing the family, and the 4GB-minimum claim is the
post's own, not the card's. Nothing fabricated; the framing just flatters.

## Token speed vs what we already have

Our local strata model is **UD-IQ4_XS** (unsloth dynamic ~4.5 bpw): 20.5 GB weights +
11.5 GB n-gram table (~32 GB disk), ~19.5 GB on GPU, served by the Strata-alesha fork on
the RTX 3090 (24 GB) at 262K context. No head-to-head tok/s is published for either
quant, so the honest basis is memory bandwidth:

- Decode on a 3090 (~936 GB/s) is bandwidth-bound. Bytes read per token ≈ 3B active ×
  bpw / 8. Same base model, so the ratio is just bpw:
  - UD-IQ4_XS ~4.5 bpw → ~1.7 GB/token
  - GSQ-RCO IQ3_XXS 3.25 bpw → ~1.2 GB/token (**−28%**)
  - GSQ-RCO IQ2_S 2.75 bpw → ~1.0 GB/token (**−40%**)
- So IQ3_XXS plausibly decodes **~20–30% faster**, IQ2_S ~30–40%, all else equal — less in
  practice, since KV-cache/attention overhead doesn't scale with bpw. Mixed-precision is
  not a penalty here: the types are standard GGUF quants, so kernels are the usual ones.
- **VRAM:** IQ3_XXS (14.03 GB on GPU) frees ~5 GB vs UD-IQ4_XS on the 3090 → more room for
  KV cache / context / batch.
- **Disk:** IQ3_XXS costs *more* disk (n-gram BF16 41 GB or Q8_0 21.8 GB vs our 11.5 GB),
  but that's SSD/RAM, not VRAM.
- MTP spec-decoding (0.9–1.5×) is available on the ISTA builds and could widen the gap.

## Relevance notes (for us)

- **IQ3_XXS is a candidate upgrade for the strata student model**: matches BF16 quality
  (100.2%), fits the 3090 with headroom, and likely decodes faster. Upstream Strata is
  stated to support these GGUFs — the open question is whether the *alesha* fork handles
  the non-uniform per-tensor allocation (the card ships a `tensor-allocation/*.txt` per
  build to audit it).
- Faster student decode directly helps the 80:20 student:teacher token-ratio goal — fewer
  student-seconds per rename run.
- The "token speed" comparison has no published measurement; the bpw/bandwidth argument is
  the defensible basis, not a benchmark. If we want a real number, the clean test is to
  load IQ3_XXS beside UD-IQ4_XS on the 3090 and time identical prompts — worth doing
  before swapping the strata provider.

## Related

- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)
- Prior local-model review: [2026-12-09-gemini4-neon-local-qwen4-worker.md](2026-12-09-gemini4-neon-local-qwen4-worker.md)