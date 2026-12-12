# Unsloth GGUF training: real, freshly announced, and unusually faithful to the source

**Source:** X post by @heRiverYY (HE胖虎) — https://x.com/heRiverYY/status/2131531980801995241
**Docs:** Unsloth "Train and Fine-tune GGUFs" — https://unsloth.ai/docs/get-started/fine-tuning-llms-guide/gguf-training
**Captured:** 2026-12-12
**Status:** sorted

## TL;DR

Real and genuinely new (Unsloth v0.1.929, ~Dec 5 2026; Unsloth's own announcement Dec 8).
Nearly every claim in the post checks out against the official docs: the `offload_layers
= "auto"` mechanism, the 8GB-VRAM + 32GB-RAM figure for Qwen4-35B-A3B, the 1.966-vs-1.965
loss match, and llama.cpp deployment. Minor omissions: the 2-bit GGUF caveat, "engram
offloading," and which quant the 8GB figure assumes. This is the most accurate post in the
series so far.

## What it is

Unsloth now fine-tunes LoRA adapters **directly on GGUF-quantized models**, keeping the base
weights quantized during training instead of dequantizing to full precision. Large models
train on small GPUs via `offload_layers = "auto"` (automatic SSD / RAM / engram offloading
through custom Triton kernels), and the resulting LoRA deploys in llama.cpp with `--lora`.

## Verification

- Official docs page exists ("Train and Fine-tune GGUFs"), listing Qwen4, DeepSeek-V4.1-
  Flash, Qwen3.8-Flash-Next, Qwen3.8-27B, Inkling-2-Mini, gemma-4, Llama, gpt-oss.
- The post's two screenshots are genuine Unsloth material: (1) Unsloth's own Dec 8
  announcement ("from 1-bit to BF16... Qwen4 35B A3B on just 8GB VRAM, or DeepSeek V4.1
  Flash on 16GB"); (2) their loss chart (Qwen3.8-27B BF16 vs Q@4bit overlapping at ~1.97).
- Corroborated by r/unsloth ("Unsloth Studio can now train directly on GGUF... exports the
  LoRA as a llama.cpp LoRA GGUF") and third-party write-ups (Dec 5–11, 2026).

## Claim by claim

| Post says | Docs / source says | Verdict |
|---|---|---|
| Unsloth officially supports LoRA fine-tuning on GGUF (1-bit to BF16) | "You can now train and fine-tune GGUF models locally with Unsloth"; announcement says "1-bit to BF16" | **accurate** (docs examples run IQ2_XXS→BF16; "1-bit" is Unsloth's own framing) |
| `offload_layers = "auto"` tiered offload (VRAM→RAM→SSD) | `offload_layers = "auto"` does "automatic SSD, RAM & engram offloading" via Triton kernels | **accurate** (post omits the "engram" tier) |
| 8GB VRAM + 32GB+ RAM fine-tunes Qwen4-35B-A3B | "Qwen4-35B-A3B UD-Q4_K_XL fits in 8GB via RAM and SSD offloading! >=32GB RAM and 8GB VRAM... runs great" | **accurate** (post omits it's the UD-Q4_K_XL quant) |
| ~16GB VRAM handles DeepSeek-V4.1-Flash | Docs list DeepSeek-V4.1-Flash-1017 for small-GPU training; Unsloth announcement says "on 16GB" | **accurate** (per Unsloth's announcement) |
| Qwen3.8-27B compressed loss 1.966 vs BF16 1.965 | "Qwen3.8-27B UD-Q4_K_XL reached 1.966 vs 1.965 for BF16" | **accurate** (exact match; confirmed by the chart) |
| Trained LoRA drops into llama.cpp | "Deploy trained LoRAs in llama.cpp with `--lora` and Unsloth Desktop" | **accurate** |

## The nuances the post omits

- **The 2-bit caveat.** The docs warn: "a LoRA trained on 2-bit GGUF mainly just fixes the
  rounding errors of that file, so use it for inference on that specific file rather than
  transferring it." Only 4-bit-trained LoRAs transfer cleanly (to Q8_0/BF16). The post's
  blanket excitement doesn't mention that low-bit training is narrower than it sounds.
- **"Same losses to BF16" is one comparison.** The 1.966/1.965 match is Qwen3.8-27B at
  UD-Q4_K_XL — one model, one quant. Unsloth's announcement generalizes it to "no accuracy
  loss"; the docs are more measured and show the caveat above.
- **Engram offloading** (a third tier beyond RAM/SSD) is part of the mechanism and is
  dropped.
- **It's Unsloth's proprietary stack** (custom Triton kernels, Unsloth Desktop/Studio), not
  a general llama.cpp capability.

## Verdict

Real, freshly announced (within the week), and — unusually for this series — a faithful
summary. Every specific number and mechanism in the post traces to the official docs or
Unsloth's announcement. The only generous framing is the headline excitement and the
implicit "no accuracy loss" universalization, which the docs themselves qualify. Accurate
news, light hype.

## Relevance notes (for us)

- **Directly relevant to the strata setup.** We serve Qwen4-35B-A3B UD-IQ4_XS on a 3090
  (24GB), which exceeds the 8GB+32GB-RAM bar — so we could fine-tune a task-specific LoRA
  (e.g., for the vocabulary-rename loop) directly on the quantized model without
  unquantizing, then deploy it via llama.cpp `--lora` on the same base.
- Feeds the user's earlier point that "developing those agents is part of the process":
  local fine-tuning on quantized weights lowers the cost of building agent specializations.
- Caveats before trying: the loss-match is demonstrated on Qwen3.8-27B/Q4_K_XL, not our
  UD-IQ4_XS; 2-bit training is narrow; and it's Unsloth's stack (verify our serving path
  — Strata-alesha — can consume the exported LoRA).

## Related

- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)
- Prior post by same author: [2026-12-11-sage-evolve-35b.md](2026-12-11-sage-evolve-35b.md)