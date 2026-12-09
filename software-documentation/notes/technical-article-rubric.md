# Technical Article Rubric (pyac)

Use this rubric when drafting or revising an article about the pyac work. It keeps the
criterion-section structure and the pass / revise / fact-check scoring of the source
rubric, but the audience is pop-tech rather than civic or academic. Score each criterion
**pass**, **revise**, or **fact-check**.

## Audience and language

- Write for the pop-tech crowd: technically literate people on Twitter/X (predominantly
  Chinese readers) and local-LLM communities on Reddit (r/LocalLlama and similar). They
  run models, know quantization, GPUs, and RAM budgets — but they are not pyac
  specialists and not academic systems researchers.
- They care about concrete, checkable things: what runs, on what hardware, at what cost,
  with what benchmark result, and whether they can reproduce it.
- Define pyac-specific terms the first time they appear (`Pyac`, `VLIW`, codelet,
  programlet, the dictionary volume, glyph source, strata). The audience will not know
  them; do not assume they do.
- The articles are in English, but a large share of the audience reads it as a second
  language. Keep it accessible to non-native readers: short sentences, plain
  constructions, no idioms that only a native speaker parses, and define jargon on
  first use.
- Give the numbers this crowd wants — tok/s, RAM in GB, model size and quantization,
  cost — but always with provenance and honesty (measured vs estimated).

## Narrative structure

- Hook first. Lead with the result the audience cares about — the savings, the
  capability, the benchmark — in the opening line. A Twitter reader decides in one line;
  a Reddit reader decides in one scroll.
- Put a TL;DR at the top. This crowd skims before it reads.
- Then answer the concrete question: what is it, why should you care, how does it work,
  what does it cost.
- Use short, punchy sections. On Twitter, structure as a thread; on Reddit, structure as
  a post with headers and code blocks.
- End with the honest boundary: what is demonstrated, what is not, what would change the
  answer. This audience respects candor and punishes overclaiming.

## Technical accuracy and evidence

- This audience is skeptical and technically sharp; they will run your numbers. Every
  substantive claim must be reproducible or cited to a source in this repo.
- For any benchmark, name the model, the quantization, the hardware, the date, and the
  result (tok/s, scores, RAM, cost). "It's fast" is not a benchmark.
- Separate measured results from projections. "The local Qwen4-35B worker completed the
  rename and the gate dropped 620→619" is a measurement; "this will scale to bigger
  tasks" is a projection. Label which is which.
- Attribute work to the right record: the commit, the model, the gate, the run. Do not
  fold a measured run into a different change's story.
- Respect the repo's standing rules and never write against them:
  - **Rust is normative.** The historical JavaScript interpreter is out of scope and is
    never a conformance target.
  - **A Pyac word's identity is its spelling.** Sense ids and glosses are citations,
    never keys.
  - **The volume is a build artifact.** It regenerates from the glyph source byte for
    byte.
  - **Vulkan is not a supported backend.** The shader compiles and its memory model is
    validated, but the pipeline cache has never been demonstrated. Do not claim GPU gains
    from it — this audience runs on NVIDIA and will notice.
  - **No JavaScript or Python for dictionary operations.** The Rust tooling is the
    normative path.
- When a number appears, name the measure, the baseline, the date, and whether it is
  measured, estimated, or projected. Do not treat different measures as interchangeable.

## Tone

- Engaging, direct, concrete. Pop-tech means punchy and shareable, not academic and not
  corporate.
- Technically credible: no dumbed-down hype, no hand-waving, no "game-changing" filler.
  The audience is smart; earn it with specifics.
- Honest about limits. "Here's what doesn't work yet" builds more trust with this crowd
  than a wall of claims.
- Active voice; name what does the work (the local worker, the kernel, the gate, the run).
- Use negative wording only when it defines a real boundary, and keep it brief.

## Layout and production

- Shape the article for its platform:
  - **Twitter/X thread:** hook tweet, numbered tweets each carrying one point, TL;DR,
    links to the repo and docs.
  - **Reddit post:** TL;DR, descriptive title, headers, code blocks for commands and
    benchmark output, no marketing tone.
  - **Long-form doc (if any):** the above expanded, with resolvable cross-references.
- Cross-references must resolve: check relative links between the article and the
  `design-specification/` or benchmark files it cites before publishing.
- Use code spans for identifiers, keys, file paths, model names, and gate names; link to
  the cited source file where one exists.
- Proof the final platform output (thread order, post formatting) before publishing.

## Scoring

- **pass** — the criterion is met; no change needed.
- **revise** — the structure, tone, or framing needs work; rewrite the section.
- **fact-check** — a claim needs verification against the repo before it can pass;
  confirm the source, measurement, or attribution.

An article is ready when every criterion is **pass** and no **fact-check** remains open.