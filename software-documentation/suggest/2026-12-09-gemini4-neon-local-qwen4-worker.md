# Gemini 4 Neon + Local Qwen4-35B: Orchestrator/Worker Pattern

**Source:** X Article by @bebuu_ai — https://x.com/bebuu_ai/status/2129594519897460892
**Captured:** 2026-12-09
**Status:** sorted
**Verbatim source text:** [sources/2026-12-09-gemini4-neon-local-qwen4-worker-SOURCE.md](sources/2026-12-09-gemini4-neon-local-qwen4-worker-SOURCE.md) (user-provided paste, 2026-12-09)

## TL;DR
Using a frontier model (Gemini 4 Neon) as **orchestrator only** and delegating all code generation/execution to a local Qwen4-35B via MCP achieved ~similar output quality at **4x less usage** of the frontier model's rate-limit window.

## The Two Tests

### Test 1: Multi-Environment Pelican Animation
- Programmatic Canvas 2D animation of a pelican riding a bicycle across multiple environments
- Neon planned + orchestrated; local Qwen4-35B wrote all the code
- **Result:** ~1 hour, used ~8% of 5-hour usage window
- Reference: https://x.com/bebuu_ai/status/2129196321680904551

### Test 2: Windows XP OS — Neon Solo vs. Neon + Qwen4
Side-by-side comparison building a "Windows XP OS" (presumably a UI simulation):
- **Quality:** Way closer than expected. Both looked similar; the Neon+Qwen4 version ran smoother, slightly more pixelated vibe, felt like it had more features.
- **Usage gap: 4x** 🤯
  - Neon + Qwen4: **3%** of 5-hour window
  - Neon solo: **12%** of 5-hour window
- Reference: https://x.com/bebuu_ai/status/2129588817560830192

## The Setup (via AntiGravity + MCP)

1. Custom **MCP server** connected inside Google's AntiGravity IDE
2. Behind the MCP server: locally hosted **Qwen4-35B on oMLX** (hits 40–50 tok/s on M5 Pro — fast enough for daily work)
3. **Neon stays strictly orchestrator:** plans, breaks down tasks, delegates all heavy lifting (code gen, UI/design, reviews) to Qwen4 over MCP
4. **Qwen4 does almost all execution:** implementing, fixing bugs, code reintegration

### DIY version (no manual wiring)
1. Open AntiGravity, tell it to build a local MCP server connected to your locally hosted model
2. Have it generate a **skill file** documenting how to call that MCP server and use the local model as a worker agent
3. Pass that skill in every new session → main agent auto-takes orchestrator role, delegates heavy work to local model

## Caveats / What's Unstress-Tested

- **Long debugging loops:** multi-layer bugs with context bouncing between orchestrator ↔ worker over MCP get clunky fast (author's fix: just tell the orchestrator agent to fix it)
- **Smaller models unknown:** Qwen4-35B-A3B is strong enough for worker role; unclear how far down the size ladder you can go before orchestrator spends more tokens fixing worker mistakes than it saves. Author suggests trying Inklink 2 Mini or Qwen 3.8 27B.
- **Author's recommendation update:** use Qwen4-35B via API instead of locally — faster, more reliable, and cheaper

## What NOT to Do

- ❌ **Don't force on 16GB machines:** 4-bit Qwen4-35B-A3B needs ~32–35GB RAM (n-gram table; ~22GB with SSD n-gram offload). 16GB = swapping or heavy quantization with quality loss
- ❌ **Avoid the MCP workaround if possible:** it works but it's still a workaround. Prefer harnesses with **native multi-model routing** (e.g., OpenCode) for orchestrator + local worker setups

## Bottom Line
If you're hitting 5-hour rate limits constantly and have a machine that can run a decent 30B+ model, offloading execution to a local worker is the easiest way to stretch your usage window with minimal quality hit.

## Relevance Notes (for us)
- Directly relevant to DSH-style setups: orchestrator agent + local worker model routing
- The "skill file that documents MCP server usage" pattern maps well onto agent presets/skills in harnesses like DSH
- Author's own conclusion favors native multi-model routing over MCP hacks — worth checking what our current setup offers natively

## Minds updated from this article
- [minds/families/google/gemini/gemini-4.md](../minds/families/google/gemini/gemini-4.md) — Gemini 4 Neon profile
- [minds/families/alibaba/qwen/qwen4.md](../minds/families/alibaba/qwen/qwen4.md) — Qwen4-35B-A3B profile

## Related
- [Comparison vs our DSH strata setup](2026-12-09-compare-bebuu-vs-dsh-strata.md) — we're running the "native routing" version he recommends