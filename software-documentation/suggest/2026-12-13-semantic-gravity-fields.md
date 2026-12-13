# Semantic Gravity Fields — 4M context, 19 MB state (tweet review)

**Source:** https://x.com/swarogan/status/2132071710950085093 (Swarogan, 2026-12-13)
**Primary:** arXiv [2612.17084](https://arxiv.org/abs/2612.17084) — "Fixed Memory,
Long Context: Semantic Gravity Fields for Unmodified Language Models", Curtis
Siemens (sole author), submitted 10 Dec 2026, 27 pp, 3 figs, cs.CL/cs.LG, v1
only, not peer-reviewed.
**Reviewed:** 2026-12-13
**Status:** sorted

## TL;DR

The tweet is accurate on every number it cites. SGF is a training-free KV-cache
replacement: a fixed-size ~19 MB resident "field" represents the whole history,
exact details go to disk ("orbital memory"), and are pulled back into context
when needed ("orbital recall"). On Gemma 4 E2B (~2B effective parameters,
trained to 128K), RULER finishes 87.1 at 128K vs 72.5 for full KV, and stays
86.3 / 80.7 / 82.4 at 1M / 2M / 4M, where a full-KV cache would need 25.8 GB.
The hype ("has just been solved!") outruns the evidence: single-author v1,
small model, and the paper's own caveats.

## Claim-by-claim vs the paper

| Tweet claim | Paper (abstract) | Verdict |
|---|---|---|
| 4M context tokens with 19 MB state | "~19 MB at every length from 4K to 4M tokens" | ✅ verified |
| Traditional KV cache would need 25.8 GB | "where a full-KV cache would need 25.8 GB" | ✅ verified |
| Fixed-size representation of whole history; details to disk, retrieved when needed | "fixed-size field that represents the whole history … orbital memory on disk … orbital recall" | ✅ verified |
| No additional training or weight modification | "training-free replacement for the KV cache of an unmodified model" | ✅ verified |
| RULER on Gemma 4 E2B: 128K 87.1, 1M 86.3, 2M 80.7, 4M 82.4 | exact match | ✅ verified |
| KV baseline 72.5% at 128K | "finishing at 87.1 against 72.5 at 128K" | ✅ verified |
| 20k turns / 8.4M tokens, stable memory + speed | "Two 20,000-turn conversations (8.4M and 9.2M tokens, two model families) run with flat memory, speed and hand-checked failure rate" | ✅ verified |

## What the tweet omits

1. **"Matches or beats full KV at five of six lengths up to the trained
   context"** — at one length ≤128K it does not. The tweet's 87.1-vs-72.5 is
   the 128K endpoint, not the whole curve.
2. **Model size**: Gemma 4 E2B is ~2B effective parameters. The author says
   misses come mostly from "how the model uses what orbital recall gives it,"
   so scores "should rise with larger models" — the numbers understate the
   ceiling but prove little about 30B/70B behavior (which the tweet itself
   asks for).
3. **The strongest comparison**: "At 2M the curve is within a point of the
   strongest published result, from a 9B model retrained on about 2T tokens."
   An unmodified 2B model within ~1 point of a retrained 9B at 2M is the
   headline-worthy claim, and the tweet doesn't mention it.
4. **Streaming-cache control**: "A streaming cache of the same size falls to
   10.6 by 128K" — favorable context omitted.
5. **Evidence grade**: sole author, v1, not peer-reviewed; "the only full
   RULER result we found for a method that does not train the model" at 4M is
   the author's own search. Single-lab, single-author result.
6. **The 4-year test**: "a four-year, 2M-token conversation with 424 questions
   about facts mentioned in passing, E2B answers 71% correctly with thinking
   on" — the most agent-relevant number, omitted.

## Verdict

**Accurate but hyped.** Every cited number checks out against the abstract.
"One of the biggest memory problems … has just been solved!" overstates a
single-author v1 on a 2B-effective model. The honest headline is *stronger*:
19 MB resident state letting an unmodified small model rival a retrained 9B at
2M context.

## Relevance notes (for us)

- **This is the runtime-side twin of the iWSP plan's A.12 KV-cache geometry.**
  A.12 treats sequence-axis compaction/pooling as an *authoring-time* design
  point ("a compaction of the sequence axis done at authoring time, not a
  runtime compact()"). SGF is the opposite choice: fixed resident field + disk
  offload + recall at *runtime*. Both answer "the KV cache is the memory
  problem"; they differ on where the compaction happens.
- **The orbital-recall pattern is the agent-memory pattern.** Write details to
  disk, retrieve when a later turn needs them — this is what session-search /
  prior-session tooling does for agents, moved inside the model's context
  management. For the housekeeper's 262144-context setup on a 24 GB 3090
  (weights ~20.5 GB already resident; snapshot shows 21.1/24 GB used), context
  is the binding constraint — a 19 MB resident state at 4M context would change
  that math completely.
- **Fits the "fundamental shift" thread**: training-free, unmodified model —
  the intelligence stays in the model + memory architecture, the same posture
  as iWSP (intelligence in the authoring agent, not the hand-written weights).
- **Watch item**: the promised 30B/70B confirmations. Until then it's one
  author's v1 on a 2B model.

Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)