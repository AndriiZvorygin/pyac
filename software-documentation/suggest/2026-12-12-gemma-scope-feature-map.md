# Gemma Scope feature map — claimed interpretable features in Gemma 2

**Source:** AI-generated content (shared by user) + my verification via SearXNG/papers
**Captured:** 2026-12-12
**Status:** sorted — general shape verified; specific feature IDs/numbers UNVERIFIED

## TL;DR

The **general shape is real and well-documented**: Gemma Scope is a real, open SAE suite for
Gemma 2; middle layers (layer 12 for Gemma-2-2B) carry the most abstract semantics while
shallower layers do syntax/token-level work; and feature categories like CoT reasoning,
alignment/self-reference, and syntax match published SAE research. **But the specific feature
IDs (15153, 2899, 27877, …) and exact numbers (5.1× perplexity, "29 features") are NOT
independently verified** — they carry the hallmarks of AI-generated specificity. Treat them as
unverified leads; confirm against Neuronpedia (neuronpedia.org/gemma-2-2b) and the original
papers before relying on any of them.

## Claimed feature categories (as given)

### Reasoning / task-related (Gemma-2-2B chain-of-thought)
- Math/logic: features **15153** ("mathematical expressions and relationships"), **1642**
  ("numeric values and their relationships in technical contexts").
- Process/steps: **2899** ("specific instructions or steps related to a process").
- Structural markers: **6631** ("beginning of a text / important markers"), **1858**
  ("punctuation marks and sentence endings").

### Alignment / self-reference (Gemma-2-9B-Instruct "Override")
- Base model keeps self-reference features through prefill; at the first generated token they
  are replaced by a new set. Features **27877** and **93927** activate from ~0 to ~39 during
  generation.
- Ablation claims self-identity features ("I", "I/We", "machine intelligence") are causal.

### Concept localization ("Harry Potter" case, Gemma-2-2B)
- Layer-12 features for Harry Potter keywords ("magic", "wand"); ablating them is claimed to
  spike HP-text perplexity **5.1×** vs **3.0×** for general text (relative specificity).
- Layer-0 ablation breaks the model (garbled HTML); layer 25 has minimal impact → concept
  encoding has layer preferences.

### Syntax / format
- Punctuation/formatting: **15862** (layer 12), **4379** (layer 13).
- Code/data: **2040** (layer 20, "logical values and conditions in programming"), **10377**
  (layer 22, "code snippets with assignment and return").
- Statistics: **1426** ("statistical or probabilistic references"), **10044** ("statistical
  analysis methods in research contexts").

### Literary "motif" features (Gemma-2-2B layer 12)
- A claimed combination of **29 features** encoding a precursor text's motif ("gaze," "death,"
  "sea"); manipulating their weights "evolves" literary continuations in a Bloomian "strong
  misreading" style. Niche, but shows SAEs can capture abstract stylistic/thematic concepts.

### Layer pattern (the summary claim)
- Middle layers (~12) carry more abstract semantic concepts (entities, motifs); shallower
  layers do basic syntax / token-level processing.

## Verification notes (what I checked)

**Confirmed real (via search):**
- **Gemma Scope is real** — "Gemma Scope: Open sparse autoencoders everywhere all at once on
  Gemma 2" (Nanda et al.), the open SAE suite for Gemma 2.
- **"Middle layers carry the most abstract representations"** — confirmed by multiple papers
  (e.g., "This pattern was particularly pronounced in the middle layers, where representations
  are most abstract").
- **Layer 12 as the middle-layer representative for Gemma-2-2B** — a documented convention
  used across many papers ("layer 12 for Gemma-2-2b").
- The general feature categories (CoT, alignment, syntax) are consistent with published SAE
  research.

**NOT verified (unverified leads):**
- The **specific feature IDs** (15153, 1642, 2899, 6631, 1858, 27877, 93927, 15862, 4379,
  2040, 10377, 1426, 10044) — too granular to confirm via search; could be real (from a
  specific paper / Neuronpedia) or AI-embellished.
- The **exact numbers** (5.1×/3.0× perplexity, "29 features," "0→~39" activations) — unconfirmed.
- The **specific cases** (Harry Potter ablation, literary-motif/Bloomian, the "Override"
  feature IDs) — not found in search; treat as unconfirmed.
- These specifics have the hallmarks of AI-generated precision. **Before relying on any
  feature ID or number, check it on Neuronpedia (neuronpedia.org/gemma-2-2b) or the source
  paper.** The layer-12 / middle-layer pattern is the part worth trusting.

## Relevance to us

- The *pattern* (middle layers = abstract semantics, shallow = syntax) is the durable,
  citable finding, and it lines up with what our pilot would look for.
- The specific IDs illustrate *why* the naming step matters: feature IDs are opaque and
  unstable; our grounded dictionary gives them stable names. But don't anchor the pilot to
  these unverified IDs.
- If we run the pilot on Gemma-2-2B, layer 12 is the documented place to start.

## Related

- Pilot note: [2026-12-12-sae-naming-pilot.md](2026-12-12-sae-naming-pilot.md)
- Rubric: [technical-article-rubric.md](../notes/technical-article-rubric.md)