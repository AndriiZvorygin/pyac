# Comparison: bebuu's Gemini+Qwen pattern vs. our DSH strata setup

**Sources compared:**
- Article: [2026-12-09-gemini4-neon-local-qwen4-worker.md](2026-12-09-gemini4-neon-local-qwen4-worker.md) (bebuu_ai, 2026-12-06)
- Our version: `/home/htaf/pyac/pyac/software-documentation/notes/strata/teacher-handoff.md` (DSH strata vocabulary rename loop)

**Date:** 2026-12-09 · **Status:** sorted

## TL;DR

We and bebu arrived at the same orchestrator/worker pattern independently, but our DSH version is what he *recommends people build instead of his own MCP workaround*: native multi-model routing, deterministic verification, and per-run telemetry. His article validates the pattern; our handoff doc operationalizes it with measurements he doesn't have.

## Side-by-side

| Aspect | bebuu (AntiGravity + MCP) | Ours (DSH strata) |
|---|---|---|
| **Orchestrator** | Gemini 4 Neon, "strictly orchestrator" role | Teacher = Glyph Cluster DSH session (frontier); dispatches/verifies/logs, barely edits code (two-line unblock exception) |
| **Worker** | Local Qwen4-35B on oMLX (M5 Pro, 40–50 tok/s) | Local `qwen4-35b-a3b-ud-iq4-xs` at `127.0.0.1:8081/v1` (OpenAI-compatible), warmable via Housekeeper |
| **Wiring** | Custom MCP server he built by hand inside AntiGravity — "a little messy", explicitly called a workaround | **Native**: DSH `subagent` tool with `provider`/`model`/`reasoning_effort` fields. No MCP, no skill-file workaround needed |
| **Worker control** | Prompt-level role assignment | Per-dispatch `reasoning_effort` (xhigh/high alternating) — a knob bebu doesn't have |
| **Task shape** | Whole features (animation, "Windows XP OS") in one shot | One rename per run, one commit; 5–15 min, 1–4M tokens each |
| **Verification** | Subjective ("ran super smooth", "more pixelated vibe", "felt like more features") | Deterministic: naming-gate violation count must strictly drop, build must pass, diff must be exactly the rename. "Teacher is the oracle, not the model" |
| **Telemetry** | % of 5-hour usage window (3% vs 12%) | TSV run log, `ratio.sh`, `measure-session.sh`, `commit-costs.sh` — per-run tokens/duration/calls |
| **Failure handling** | "Just tell your orchestrator agent to fix" | Explicit rules: reset to pre-run HEAD, never `git add -A` mid-run, log FAIL/DIRTY-RESET/BUILD-RESET/NOGAIN-RESET |
| **State persistence** | Session skill file | DSH goal (`goal-3e3d04ec...`) + handoff doc + TSV — resumable across sessions |
| **Stop condition** | None stated | 3 consecutive non-improving runs, or gate == 0, or human says stop |

## Where his caveats map onto our experience

1. **"Long debugging loops get clunky over MCP"** → Our design *sidesteps* this entirely: each run is scoped to a single rename with a deterministic gate, so there's no long context-bouncing loop. The clunkiness he describes is an artifact of open-ended tasks + MCP relay, not of the pattern itself.
2. **"How far down the model-size ladder?"** → We're running the A3B MoE at iq4-xs quant locally and it completes runs "reliably" at both high and xhigh. We have benchmark data on this exact model ([benchmarks/qwen4-35b-a3b.md](../minds/benchmarks/qwen4-35b-a3b.md)) — notably structured output #1/48, which matters for tool-calling worker reliability.
3. **"Don't force on 16GB"** → Consistent with the ~57B total param count (35B + 20B n-gram embeddings + 2B MTP) from the benchmark consolidation; our local endpoint's footprint matches that story.
4. **"Prefer native multi-model routing (e.g. OpenCode)"** → This is the big one: DSH's `subagent` provider/model routing *is* the native version. The handoff doc even records that a raw shell driver loop was aborted in favor of DSH dispatch because "dsh/sequence/loop guards matter for this model" — guardrails bebu's setup doesn't mention having.

## Where ours is measurably different in spirit

- **His metric is rate-limit burn; ours is a token ratio target (80:20 student:teacher)** with scripts to measure it. His 3%-vs-12% anecdote and our ratio goal are the same idea, but ours is instrumented and falsifiable.
- **His quality signal is vibes; ours is a gate.** 619 violations → 618 is objectively better; "pixelated vibe" isn't. For rename work specifically, the gate approach is strictly stronger.
- **Reasoning-effort finding:** after 6 runs, xhigh (8.5 min / 2.17M tok avg) vs high (7.9 min / 1.93M tok avg) show "no meaningful separation yet" — variance dominated by target difficulty. He doesn't test this dimension at all.
- **Failure discipline:** his failure advice is one line; ours is a full recovery protocol (reset rules, dirty-tree handling, untracked-work preservation).

## Takeaways / possible actions

1. **Validated pattern:** independent convergence on orchestrator(frontier)+worker(local 30B+) with ~4x orchestrator savings. Confidence in the pattern is high.
2. **We're ahead on engineering, behind on scale of claims:** his tests were whole-app builds (bigger quality claims); ours are narrow deterministic tasks. A "big feature" run through DSH subagents would be the interesting next experiment — it would test whether the deterministic-gate advantage holds when gates are fuzzy.
3. **Borrow his framing for the ratio story:** "quarter of the rate-limit burn at same quality" is a crisp external corroboration of our 80:20 target; worth citing in the strata notes.
4. **His API recommendation** ("Qwen4-35B via API is faster/more reliable/cheaper than local") is worth a one-off cost comparison against our local endpoint's electricity/time cost at some point — but local keeps data on-box, which API doesn't.