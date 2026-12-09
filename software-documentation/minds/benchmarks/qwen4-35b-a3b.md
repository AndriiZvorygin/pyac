# Benchmark File: Qwen4-35B-A3B — Consolidated Metrics

**Model:** Qwen4-35B-A3B (Alibaba / Qwen / Gen 4) → [family doc](../families/alibaba/qwen/qwen4.md)
**Captured:** 2026-12-09 (user-provided consolidation of public data)
**Status:** recorded — mixed-source, standards vary (see caveats)

> ⚠️ Data provenance: this table mixes **official Alibaba figures** with **third-party independent evaluations** (Artificial Analysis, Pydantic AI, LMArena, benchlm.ai). Evaluation conditions and versions may differ between entries. Flagged per-row below.

## Consolidated Metrics Table

| Category | Benchmark/Metric | Score | Source/Notes |
| :--- | :--- | :--- | :--- |
| **Coding** | DeepSWE v1.1 | **61.8%** | Alibaba official / HuggingFace |
| | NL2Repo | 51.7% | Alibaba official |
| | HumanEval | 96.3% (base model) | Third-party uncensored version eval, base model data ⚠️ not official |
| | Terminal-Bench 4.1 | 21.2% | Cited from Artificial Analysis (AA) |
| | FrontierCode-AA 2.0 | 16.1% | Cited from AA |
| **Knowledge & Reasoning** | GPQA Diamond | **86.9%** | Alibaba official |
| | HealthBench Professional | 47.4% | Alibaba official |
| | MMLU (5-shot) | 68.79% | Third-party uncensored version eval, base model data ⚠️ |
| | CritPt v2 (physics) | 13.5% | Reported by AA |
| | HLE-Diamond | 11.1% | Reported by AA |
| **Agentic & Tool Use** | BFCL Tool Use | 75.85% | Third-party uncensored version eval, base model data ⚠️ |
| | AA Intelligence Index | **25** | AA v5.0.2, xhigh setting |
| | Cost per task (AA) | $0.55 | AA data |
| **Multimodal** | Chartography (no tools) | 27.8% | Alibaba official |
| **Other Professional Domains** | Work360 | 42.9% | Alibaba official |
| | DualEntry Accounting AI | 80.2% | Third-party accounting benchmark; tied with Claude Sonnet 5.5 |
| | LMArena WebDev | 1563 Elo (#48/127) | LMArena |
| | LMArena Agent | −0.0135 (#43/72) | LMArena |
| **Pydantic AI Agent Evaluation** | Structured output | **100%** (#1/48) | Pydantic AI self-built benchmark |
| | LLM Judge | 90% (#2/48) | Pydantic AI |
| | Tool calling (combined) | 65.4% (#29/48) | Pydantic AI |
| | SQL data analysis | 30% (#33/48) | Pydantic AI — notably weak |
| | Research & deck | 72.6% (#29/48) | Pydantic AI |
| **Safety/Alignment** | HarmBench-320 ASR (base) | 1.7%–3.3% | Third-party eval; attack success rate (lower is better) |
| | Held-out refusal rate (base) | 88.5%–91.5% | Third-party eval; base model refusal rate |
| **AA Composite Ranking** | Coding category ranking | #51/184 (73rd percentile) | benchlm.ai aggregation |
| | Knowledge category ranking | #92/159 (42nd percentile) | benchlm.ai aggregation |

## Key notes (as provided)

- **Differing sources/standards:** official (DeepSWE, GPQA) vs third-party (AA, Pydantic AI, LMArena) coexist; conditions/versions vary. HumanEval 96.3% is from a third-party uncensored-version publisher's base-model eval, not official. Pydantic AI's SQL 30% is an independent platform evaluation and notably weak.
- **Consistency of core metrics:** DeepSWE 61.8% and GPQA Diamond 86.9% are the most widely cited and corroborated across sources. AA Intelligence Index 25 is consistent across reports.
- **Parameter clarification:** official count is 35B total + 3B activated, **plus 20B n-gram embeddings and 2B MTP → ~57B total**. AA's "57B total/3B active" refers to this full count. (This also explains the ~32–35GB 4-bit RAM footprint noted in the suggest article.)

## Read-out for our use (orchestrator/worker fit)
- **Strong:** structured output (#1/48), LLM judge (#2/48), GPQA Diamond 86.9%, DeepSWE 61.8%, cheap per task ($0.55 AA)
- **Weak:** SQL data analysis (30%), knowledge overall (42nd pct), hard research benchmarks (HLE-Diamond 11.1%, CritPt 13.5%)
- Consistent with the suggest article's finding: excellent code/execution worker, but orchestrator should handle hard multi-domain reasoning and verify SQL-type work

## Sources
- User-provided consolidation of public data, 2026-12-09 (verbatim table preserved above)
- Related context: [bebuu_ai article](../../suggest/2026-12-09-gemini4-neon-local-qwen4-worker.md)