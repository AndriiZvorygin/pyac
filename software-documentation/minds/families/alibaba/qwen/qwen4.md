# Qwen 4 (Alibaba)

**Provider:** [Alibaba](../README.md)
**Generation:** 4
**Status:** active profile — needs more data

## Models in this generation

### Qwen4-35B-A3B
- **Type:** MoE — 35B total params, ~3B active ("A3B"); **~57B total** counting 20B n-gram embeddings + 2B MTP
- **Local RAM (4-bit):** ~32–35GB (n-gram table); ~22GB with SSD n-gram offload. Not for 16GB machines.
- **Performance:** oMLX on M5 Pro: 40–50 tok/s ("plenty fast for daily work")
- **Role fit:** worker — code gen, UI/design execution, bug fixing, code reintegration
- **Observed performance:** in side-by-side test vs frontier solo, quality comparable, ran smoother, orchestrator used 4x less window
- **Caveat:** long multi-layer debug loops clunky over MCP context bouncing
- **Deployment:** local (oMLX/macOS) or API — author recommends API now (faster, more reliable, cheaper)
- **Benchmarks:** [../../../benchmarks/qwen4-35b-a3b.md](../../../benchmarks/qwen4-35b-a3b.md) — full consolidated table. Highlights: GPQA Diamond **86.9%**, DeepSWE v1.1 **61.8%**, structured output **#1/48 (100%)**, cost/task **$0.55**; weak spots: SQL data analysis (30%), knowledge overall (42nd pct)

## Generation-level notes
- 35B-A3B MoE is the current sweet spot for worker role per source article

## Sources
- [bebuu_ai article](../../../../suggest/2026-12-09-gemini4-neon-local-qwen4-worker.md) (2026-12-06)