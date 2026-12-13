# Suggestions Index

Running log of articles, suggestions, and documents sorted through. Each entry links to its own doc in this folder.

| Date | Title / Topic | Source | Status | Doc |
|------|---------------|--------|--------|-----|
| 2026-12-09 | Gemini 4 Neon + Local Qwen4-35B orchestrator/worker pattern (4x usage savings) | [X article @bebuu_ai](https://x.com/bebuu_ai/status/2129594519897460892) | sorted | [gemini4-neon-local-qwen4-worker.md](2026-12-09-gemini4-neon-local-qwen4-worker.md) |
| 2026-12-09 | Comparison: bebuu pattern vs our DSH strata setup | [article](2026-12-09-gemini4-neon-local-qwen4-worker.md) + `~/pyac/pyac/software-documentation/notes/strata/teacher-handoff.md` | sorted | [compare-bebuu-vs-dsh-strata.md](2026-12-09-compare-bebuu-vs-dsh-strata.md) |
| 2026-12-10 | Mixture-of-Depths Attention (MoDA) — fact-check of the "10x smarter" post | [X post @CrazyShyyt](https://x.com/CrazyShyyt/status/2130921550362849720) + [arXiv 2603.15619](https://arxiv.org/abs/2603.15619) | sorted | [2026-12-10-moda-mixture-of-depths-attention.md](2026-12-10-moda-mixture-of-depths-attention.md) |
| 2026-12-10 | Qwen-SVG — real Qwen project (code as shared multimodal representation); reaction tweet oversold it | [X post @QwenDevs](https://x.com/QwenDevs/status/2131039897607946344) + [X post @heRiverYY](https://x.com/heRiverYY/status/2130983155314413882) | sorted | [2026-12-10-qwen-svg-code-multimodal.md](2026-12-10-qwen-svg-code-multimodal.md) |
| 2026-12-10 | Induced emotion & LLM decision-making (IGT) — real study, overstated framing | [X post @HowToPrompt__](https://x.com/HowToPrompt__/status/2130956936279687297) + [arXiv 2607.12631](https://arxiv.org/abs/2607.12631) | sorted | [2026-12-10-induced-emotion-llm-decision.md](2026-12-10-induced-emotion-llm-decision.md) |
| 2026-12-11 | Sage-Evolve-35B — real model (Shanghai AI Lab self-evolving MoE); post mostly accurate, two generous framings | [X post @heRiverYY](https://x.com/heRiverYY/status/2131229989391466555) + [HF internlm/Sage-Evolve-35B](https://huggingface.co/internlm/Sage-Evolve-35B) | sorted | [2026-12-11-sage-evolve-35b.md](2026-12-11-sage-evolve-35b.md) |
| 2026-12-11 | ISTA GSQ-RCO Qwen4 quants — real; 100.2% is IQ3_XXS only, not the family; likely faster decode + ~5GB more VRAM headroom than our UD-IQ4_XS | [X post @BaiZhongzh20198](https://x.com/BaiZhongzh20198/status/2131231837435703613) + [HF ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF](https://huggingface.co/ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF) | sorted | [2026-12-11-qwen4-gsq-rco-quants.md](2026-12-11-qwen4-gsq-rco-quants.md) |
| 2026-12-11 | NCM (Next-Concept Modeling) — real research (Stanford Hazy + Together AI), accurate numbers, hype framing on 2-month-old news | [X post @thesupermannx](https://x.com/thesupermannx/status/2131328490280493343) + [arXiv 2610.14162](https://arxiv.org/abs/2610.14162) | sorted | [2026-12-11-ncm-next-concept-modeling.md](2026-12-11-ncm-next-concept-modeling.md) |
| 2026-12-12 | Unsloth GGUF fine-tuning — real, freshly announced, unusually faithful; every claim traces to official docs | [X post @heRiverYY](https://x.com/heRiverYY/status/2131531980801995241) + [Unsloth docs gguf-training](https://unsloth.ai/docs/get-started/fine-tuning-llms-guide/gguf-training) | sorted | [2026-12-12-unsloth-gguf-training.md](2026-12-12-unsloth-gguf-training.md) |
| 2026-12-12 | Mechanistic-interpretability pilot — smallest model + tooling, reconciled (deepseek's rec + my verification); Qwen-Scope & mi-crow real | DeepSeek rec + SearXN verification (Qwen-Scope arXiv 2605.11887, mi-crow/Kaniasty) | sorted | [2026-12-12-sae-naming-pilot.md](2026-12-12-sae-naming-pilot.md) |
| 2026-12-12 | Gemma Scope feature map — claimed Gemma-2 features; general pattern (layer 12 = abstract) verified, specific IDs/numbers unverified | AI-generated content + SearXN verification | sorted | [2026-12-12-gemma-scope-feature-map.md](2026-12-12-gemma-scope-feature-map.md) |
| 2026-12-12 | iWSP → IwspEvaluator → Gate-5 — repo already built the evaluation half; generation half (agent writes Pyac weight-programs) is the gap | arXiv 2611.18114 (verified) + repo design-handoff/IwspEvaluator | sorted | [2026-12-12-iwsp-iwspevaluator-gate5.md](2026-12-12-iwsp-iwspevaluator-gate5.md) |
| 2026-12-13 | Semantic Gravity Fields (SGF) — tweet accurate on every number; "solved!" overstates single-author v1 on 2B model; 19 MB state at 4M context is real | [X post @swarogan](https://x.com/swarogan/status/2132071710950085093) + [arXiv 2612.17084](https://arxiv.org/abs/2612.17084) (verified) | sorted | [2026-12-13-semantic-gravity-fields.md](2026-12-13-semantic-gravity-fields.md) |

## Status legend
- `captured` — raw notes saved
- `sorted` — categorized/summarized
- `actioned` — decision made or change applied

## Related folders
- `../minds/` — LLM model profiles; suggest articles often feed stats into mind docs