# Vocabulary research queue — not verified proposals

C110–C117 survey snapshot (2026-12-12): 315 violations / 632 ungrounded
tokens. These are historical search notes, not established gaps. The code
descriptions below are research questions, not sourced definitions. Earlier
reviews rejected physical senses too broadly; revisit those decisions.

## Evidence required before suggesting a term

- **Availability:** Search the reference dictionary's glosses with the Rust CLI,
  inspect full entries by Pyac spelling, and verify grounding. Report the exact
  key, definition, unique translation and source. Check every component and
  distinguish available roots from an attested compound. Never invent a term.
- **Published meaning:** Cite an encyclopedia, dictionary or published article
  with a link or precise bibliographic locator and a passage supporting the
  intended sense. For a physical-to-digital metaphor, the physical entry is
  acceptable if the source attests that digital use. Explain the shared property;
  a matching English word alone is insufficient. No separate digital entry is
  required solely because the medium changed.
- **Code fit:** Identify the actual behavior and compare it with that source.
  The repository shows what the code does, not what a term means generally.
  If either check lacks evidence, mark unresolved; do not recommend a name,
  declare a vocabulary gap, or narrow an atom to a specialized sense.

---

## Group A — computing/data uses to investigate

| # | search term | unsourced description to check | prior search notes (unverified) | reported identifiers |
|---|---------|----------------------------------|------------------------------|--------|
| A1 | **violation** | a data-constraint breach: an entry with multiple/duplicate/missing unique translations | 11 heads checked — all moral/legal/behavioral/logical/astronomical (agreement-disregard, promise-breach, evildoing, accusing, enemy-attack, irregularity, illogicality, unusual-person, inconsistency, disagreement-between-facts) | `analyze_violations`, `fix_unique_violations`, `apply_unique_violations` |
| A2 | **atomic** | all-or-nothing (a write that either fully happens or not at all) | nuclear/chemistry only: kram hbis "nuclear", hdun kram "strange-particle", tlut gjat "atomic-degree" | `atomic_write`, `write_atomic` |
| A3 | **wave** | a VLIW ready-wave: a batch of instructions ready for execution | **FOUND 2026-12-12**: `hzat hfat` carries unique translation `wave-dispatch` ("at each scheduled wave, a dispatcher decides whether to send out ready orders or wait and combine them with later orders"; OR Spectrum 43 (2021), DOI 10.1007/s00291-020-00607-8). Open question: does the gate accept this for `execute_wave`/`record_dependency_waves`? | `record_dependency_waves`, `execute_wave` (×2) |
| A4 | **record** | to record a dependency (a data-capture sense) | no matching sense found | `record_dependency_waves` |
| A5 | **layout** | memory/code layout (storage arrangement) | spatial/physical senses only | `return_layout_failure_pack_hex` |
| A6 | **failure** | a non-moral failure (an operation that did not succeed) | moral/behavioral senses only | `return_layout_failure_pack_hex` |
| A7 | **pack** | a data pack (a bundle of encoded data) | standing-blocked, would-clear=0; 7 sole carriers | `return_layout_failure_pack_hex` + 7 carriers |
| A8 | **mark** | to mark (to annotate/flag an item) | indicate/note/label all mismatched senses | `mark_unique_glosses` |
| A9 | **fix** | to fix (to correct a data error) | no clean sense | `fix_unique_translations`, `fix_grammar_unique` |
| A10 | **apply** | to apply (to put a rule into effect) | no clean sense | `apply_unique_violations` |
| A11 | **group** | a collection/group of items | singular `group`=su co "social or interpersonal context" — render trap for a collection | `duplicate_groups` |
| A12 | **profile** | a profile (a stored summary/representation) | C100 flagged hard; no clean fit | `write_profile` |
| A13 | **grounding** | data grounding (linking data to dictionary entries) | only "earthing"/electrical (tfef) | `tell_grounding_verdicts` |
| A14 | **verdict** | a verdict (a decision/judgment result) | no entry sense | `tell_grounding_verdicts` |
| A15 | **rebuilt** | rebuilt (constructed again) | no clean sense | `write_rebuilt_informationSource` |
| A16 | **form** | a word-form (a morphological variant) | pre-rejected C38 (unique-translation sense, not word-form sense) | `attach_unique_forms` |

## Group B — inconclusive searches from C110–C113

`gcd` (no entry at all), `json`, `nonce`, `iter`, `arguments`, `ancestors`,
`feasibility`, `candidates`, `indexed`, `authored`, `auth`, `reindex`,
`rejected`, `needs`, `hits`, `largest`, `regions` (geographic only),
`worker`/`user`/`assistant` (human senses — render trap as "reader"),
`wiktionary` (proper noun).

## Group C — plural/collection surfaces

The singular may be grounded, but the plural surface is a separate dead surface
(C38/C103/C104 collection rule): `glosses` (gloss itself IS grounded),
`translations`, `forms`, `waves`, `verdicts`, `groups`, `postings`, `versions`.
A vocabulary decision here is whether to add plural senses or whether the gate
should treat the singular's grounding as covering the plural.

## Group D — awaiting human dictionary decision (not gaps)

`pyac` (6 sole carriers) and `pyash` (1 sole carrier) — these are the project's
own names; the decision is whether they get unique translations or a gate
exemption. Not vocabulary gaps.

## Group E — gate-side false positives (not vocabulary at all)

These are scanner artifacts, not missing words — fixes belong on the gate side,
not the dictionary:
- `seek` — `std::io::Seek` trait impl.
- `default` — Rust `Default` trait impl (`impl Default for MindConfig`).
- fixture-string hits `flat`/`nested`/`first`/`hidden`/`plain`/`visible` in
  `pyac-complexity.rs` (fn-scanner artifacts inside test string literals).
- `sections` — collision with C40's `fn section(role)` in `lector.rs`.

---

## How to use this list

Only bring a proposal to human review with both dictionary evidence and
published support for the intended meaning. Record unresolved searches separately.
Verify gate impact independently: other parts of an identifier may still fail.