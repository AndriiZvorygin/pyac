# Needed vocabulary — concepts the dictionary is missing

*Compiled 2026-12-12 from the C110–C117 survey records (TSV rows + handoff
notes). This is the input for the human vocabulary decision: the naming gate is
at its structural floor (315 violations), and the remaining reductions need
dictionary entries that do not exist yet. **Pyac spellings/compounds are the
human's decision — this list gives concepts, code senses, and the current
dictionary state only.** Standing rule: never invent vocabulary.*

Gate: **315 violations / 632 ungrounded tokens.** The rename-driven approach is
exhausted (C113 single-word, C115 join branch, C117 individual branch — three
independent structural-floor confirmations).

---

## Group A — computing/data concepts with no fitting entry

These block co-carried compounds: every strong candidate has one clean token +
one blocked token (C117). Each needs a unique translation carrying the code
sense below.

| # | concept | goal definition (the code sense) | what the dictionary has now | blocks |
|---|---------|----------------------------------|------------------------------|--------|
| A1 | **violation** | a data-constraint breach: an entry with multiple/duplicate/missing unique translations | 11 heads checked — all moral/legal/behavioral/logical/astronomical (agreement-disregard, promise-breach, evildoing, accusing, enemy-attack, irregularity, illogicality, unusual-person, inconsistency, disagreement-between-facts) | `analyze_violations`, `fix_unique_violations`, `apply_unique_violations` |
| A2 | **atomic** | all-or-nothing (a write that either fully happens or not at all) | nuclear/chemistry only: kram hbis "nuclear", hdun kram "strange-particle", tlut gjat "atomic-degree" | `atomic_write`, `write_atomic` |
| A3 | **wave** | a VLIW ready-wave: a batch of instructions ready for execution | physical only: rapid-rise, undulating-motion, physics wave-front | `record_dependency_waves`, `execute_wave` (×2) |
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

## Group B — dead surfaces (no entry, or no matching sense)

Confirmed dead via `dict-view.sh` in C110–C113. Each is a sole carrier in ≥1
violation; grounding it (once an entry exists) clears its violations.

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

For each Group A/B/C concept: decide whether to (1) add a new entry carrying
the goal definition, (2) extend an existing entry's unique translation, or
(3) leave it (and accept the violation). Each decision that adds a fitting
unique translation clears the compounds it blocks. The spellings/compounds are
yours — I won't invent them.