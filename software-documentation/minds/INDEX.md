# Minds Index — LLM Model Profiles

Stats, benchmarks, and notes on different "minds" (LLM models). Organized as: **provider → model line → generation**, with benchmark data in `benchmarks/`.

## Structure
```
minds/
├── INDEX.md                      ← this file: quick-reference
├── families/
│   └── <provider>/               ← one folder per provider (google/, alibaba/, ...)
│       ├── README.md             ← provider overview + model-line table
│       └── <line>/               ← one folder per model line (gemini/, qwen/, ...)
│           └── <line>-<gen>.md   ← one file per generation (gemini-4.md, qwen4.md, qwen3.md)
└── benchmarks/                   ← benchmark suites / test runs, cross-linked from generation docs
```

## Provider quick-reference

| Provider | Lines | Generations tracked | README |
|----------|-------|---------------------|--------|
| Google | Gemini | 4 (Neon) | [families/google/](families/google/README.md) |
| Alibaba | Qwen | 3.x (pending), 4 (35B-A3B) | [families/alibaba/](families/alibaba/README.md) |

## Model quick-reference

| Model | Provider / Line / Gen | Params / Arch | Runs On | Strengths | Weaknesses |
|-------|----------------------|---------------|---------|-----------|------------|
| Gemini 4 Neon | Google / Gemini / 4 | ? | API (5-hr window tiers) | Planning, orchestration, task breakdown | Burns rate-limit fast when executing everything |
| Qwen4-35B-A3B | Alibaba / Qwen / 4 | ~57B total (35B + 20B n-gram emb + 2B MTP), ~3B active | Local (oMLX, 32GB+ RAM) or API | Structured output #1/48, GPQA-D 86.9%, DeepSWE 61.8%, $0.55/task | SQL analysis (30%), knowledge (42nd pct), clunky long debug loops over MCP |
| Qwen 3.8 27B | Alibaba / Qwen / 3.x | 27B (TBD) | TBD | TBD (candidate worker model) | No data yet |

## Generation docs
- [google/gemini/gemini-4.md](families/google/gemini/gemini-4.md)
- [alibaba/qwen/qwen4.md](families/alibaba/qwen/qwen4.md)
- [alibaba/qwen/qwen3.md](families/alibaba/qwen/qwen3.md) *(placeholder)*

## Benchmarks
See [benchmarks/README.md](benchmarks/README.md) for the benchmark file index.
- [qwen4-35b-a3b.md](benchmarks/qwen4-35b-a3b.md) — consolidated multi-suite metrics for Qwen4-35B-A3B (2026-12-09)

## Fields convention
- **Provider / Line / Generation** — e.g. Alibaba / Qwen / 4
- **Params / Arch** — size and architecture (dense vs MoE, active params)
- **Runs On** — local runtime/hardware or API provider
- **Strengths / Weaknesses** — observed or reported; always cite source in the generation doc

## Related folders
- `../suggest/` — articles and suggestions that feed stats into these profiles