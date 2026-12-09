# Gemini 4 (Google)

**Provider:** [Google](../README.md)
**Generation:** 4
**Status:** active profile — needs more data

## Models in this generation

### Gemini 4 Neon
- **Type:** frontier (TBD arch)
- **Access:** API / subscription tier with "5-hour usage window" (per source author)
- **Role fit:** orchestrator — planning, task breakdown, delegation, reviews
- **Observed performance:**
  - Solo "Windows XP OS" build: 12% of 5-hour window
  - Orchestrating + local Qwen4-35B worker: 3% of window (4x less), quality comparable or better
- **Weaknesses:** burns rate-limit window fast when doing all execution itself
- **Benchmarks:** see [../../../benchmarks/](../../../benchmarks/) — none recorded yet

## Generation-level notes
- Frontier tier; best used as orchestrator in multi-model setups per suggest article findings

## Sources
- [bebuu_ai article](../../../../suggest/2026-12-09-gemini4-neon-local-qwen4-worker.md) (2026-12-06)