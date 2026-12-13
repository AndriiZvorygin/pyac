# Vocabulary research — task file

*Created 2026-12-12. This is the duty file for vocabulary-research students.
Read it before every dispatch. The naming gate sits at 315 violations (rename-
driven approach exhausted: C113/C115/C117). The remaining lever is vocabulary
itself — but only under the evidence rules the human set on 2026-12-12.*

## The evidence rules (HUMAN-MANDATED — do not violate)

1. **Physical-to-digital metaphors are ACCEPTABLE.** A word with a physical
   sense may be used digitally if that use is documented. Do NOT reject a
   physical sense merely because the repo use is digital.
2. **Never suggest a term without checking dictionary availability.** Search
   the reference dictionary first; report what actually exists (key,
   definition, unique translation, source links). An unavailable term is a
   finding, not a proposal.
3. **Digital senses need real grounding, not repo-internal invention.** Every
   proposed sense must be supported by an encyclopedia, dictionary, or
   published article — with a verifiable citation (URL or precise
   bibliographic locator) and the supporting passage. No fantasy vocabulary.
4. **Never invent Pyac spellings or compounds.** That is a human decision.
   Proposals name the CONCEPT and the EVIDENCE; the human chooses the word.
5. **Never narrow an atom** to a compound-specific sense (AGENTS.md rule;
   the `citations` gate enforces it).

## Proposal format (one concept per dispatch)

For the assigned concept, produce a proposal doc under
`software-documentation/notes/strata/vocab-proposals/<concept>.md` with:

| section | content |
|---|---|
| English surface | the word investigated |
| Goal definition | the exact sense the code needs (from real code sites) |
| Code sites | identifiers + files that would benefit (measured, not guessed) |
| Dictionary search | exact CLI commands run + results (keys found, definitions, unique translations, source links) |
| External grounding | citation(s) + passage supporting the intended sense (physical or digital) |
| Metaphor analysis | if physical→digital: the shared property + the published usage attesting it |
| Candidate compounds | ONLY from verified available roots; each component's definition quoted |
| Rejected alternatives | words checked and why they don't fit (evidence, not vibes) |
| Verdict | PROPOSABLE / UNRESOLVED / GAP — with reasons |

An UNRESOLVED verdict with evidence is a SUCCESS — it stops the next student
from re-chasing the same dead end.

## Tools (Rust only — no ad-hoc scripts)

- `cargo run --release --bin pyac-dictionary -- lookup-entry kwon/reference.pyac "<pyac spelling>"`
- `cargo run --release --bin pyac-dictionary -- search-dictionaryEntry kwon/reference.pyac en "<term>"`
- `kwon/*.pya` glyph source is the authored ground truth.
- External sources: web search/fetch of encyclopedias, dictionaries, published
  articles. Cite precisely; quote the supporting passage.

## Concept queue (in priority order)

1. `wave` — VLIW ready-wave: a batch of instructions ready for execution.
   Blocks `record_dependency_waves`, `execute_wave` (×2). Physical-wave
   metaphor candidate; check published parallel-computing usage.
2. `atomic` — all-or-nothing. Blocks `atomic_write`, `write_atomic`.
   Dictionary has nuclear/chemistry senses only; check published CS usage
   (the metaphor route).
3. `violation` — data-constraint breach. Blocks `analyze_violations`,
   `fix_unique_violations`, `apply_unique_violations`. Dictionary has
   moral/legal senses only; check published database/constraint usage.
4. `record` (verb, data-capture sense) — blocks `record_dependency_waves`.
5. `layout` (storage arrangement) — blocks `return_layout_failure_pack_hex`.
6. `failure` (non-moral) — same identifier.
7. `pack` (data bundle) — standing-blocked, 7 sole carriers; high leverage.
8. `mark`, `fix`, `apply`, `group`, `profile`, `grounding`, `verdict`,
   `rebuilt`, `form` — one at a time, in that order.

Group B (dead surfaces: `gcd`, `json`, `nonce`, `iter`, …) and Group C
(plural surfaces) come after Group A. See `needed-vocabulary.md` for the full
list — but treat its entries as UNVERIFIED search leads, not findings.

## Do NOT

- Do not edit `kwon/` (the dictionary) — proposals go to the human first.
- Do not edit `crates/` code — this is research, not renaming.
- Do not re-chase a concept already marked UNRESOLVED in
  `vocab-proposals/` unless new evidence exists.
- Do not propose a compound whose components you have not individually
  verified in the dictionary.
- Do not write `Signed-off-by:` or `teacher-tokens:` — teacher's job.
- Commit trailers: `Co-authored-by: <your model id>` + `harness: deepseek`
  (hook appends `tokens-used:`). Stage specific files only.
- Leave `scripts/strata-rename-loop.sh` and `scripts/dict-view.sh` alone.

## Gates

No code changes → no build gate needed. Your deliverable is the proposal doc
committed with the measured evidence. Keep it under 16 KB.