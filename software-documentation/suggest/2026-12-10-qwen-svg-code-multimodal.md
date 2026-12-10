# Qwen-SVG: code as a shared multimodal representation

**Source (official):** X post by @QwenDevs (the official Qwen Developers account) —
https://x.com/QwenDevs/status/2131039897607946344
**Source (reaction):** X post by @heRiverYY — https://x.com/heRiverYY/status/2130983155314413882
**Captured:** 2026-12-10 (corrected same day)
**Status:** sorted

## What Qwen-SVG is

From the official @QwenDevs post: while working on Qwen-SVG (LLMs generating SVG images and
animations), the team asked whether audio could be expressed the same way. In their Rick and
Morty demo, the model takes a reference image and a text prompt and emits one SVG containing
both the animation and its audio: vector paths, gradients, and CSS keyframes, plus a series of
**quantized cosine coefficients** that a JavaScript decoder turns into a waveform.

The parallel they draw: an SVG Bézier curve is described by explicit control points; an audio
waveform is reconstructed from weighted, windowed cosine components. Both are explicit
parameters the model can read and modify. That is the rationale for **code as a shared
representation across modalities** — LLMs already understand and manipulate code well, so
expressing more of the multimodal world as code may reuse those capabilities.

The official post is measured: "We're using SVG as a starting point, though we're well aware of
its limitations." There is an interactive case library.

## The reaction tweet oversold it

The @heRiverYY post framed this as a "multimodal revolution" in which Qwen "isn't competing
with diffusion models over pixels" and "reconstructed multimodal from the ground up." The
official post makes no such claim — it presents SVG as a starting point with acknowledged
limitations, and says nothing about abandoning diffusion. The reaction added a revolution
narrative the source does not contain.

## Correction to an earlier pass

An earlier version of this note concluded the claim was "unverifiable / possibly fabricated,"
on the grounds that arXiv, HuggingFace, the Qwen blog, and web search all came up empty. That
conclusion was wrong: the announcement lives on X (the @QwenDevs and @Alibaba_Qwen accounts),
which that check never covered. Qwen-SVG is a real Qwen project. What remains true is that
there is **no published paper or released model yet** — it is an announcement and demo of work
in progress, not a shipped artifact.

## Verification status

| channel | result |
|---|---|
| @QwenDevs (official) | **real** — announcement + 60s video demo |
| arXiv (`Qwen-SVG`, `CodeAudio`) | no paper (yet) |
| HuggingFace | no official model (yet); only third-party SVG fine-tunes |
| Qwen blog | no post (yet) |

So: real project, official announcement, no published paper or model yet.

## Relevance notes (for us)

- "Code as a shared representation across modalities" is the interesting idea: explicit,
  readable, editable parameters instead of implicit latent spaces. That rhymes with this repo's
  posture (a word's identity is its spelling; the volume is a readable build artifact).
- The audio-as-quantized-cosine-coefficients trick (C-DCT into SVG `<cosine>` elements, decoded
  by JS) is a concrete, inspectable representation — worth a look if we ever touch media.
- Lesson recorded: a viral claim's absence from arXiv/HF/blog is not evidence of fabrication
  when the announcement channel is social. Check where the source actually lives.

## Related

- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)