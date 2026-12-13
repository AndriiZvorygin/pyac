# Vocabulary proposal — `fix` (correct-a-data-error sense: to fix = to correct an error)

*Student research: vocab-fix-c131, 2026-12-12. Two-tier evidence rule in
`task-file-vocab.md`. Templates: C130 `mark.md` (compound-only grounding; carrier
census; survey correction), C129 `pack.md` (true GAP vs compound-only-grounded),
C128 `failure.md` (run plain + breadth), C125 `violation.md` (measure every
companion token), C123 `wave.md` (measure grounding first).*

## English surface

**fix** — the correct-a-data-error sense: **to fix (correct an error in
data/translations)**. It blocks `fix_unique_translations` and `fix_grammar_unique`,
the dictionary-migration tools that repair unique-translation data errors. Concept
#9 in the duty-file queue. C125 measured `fix` ✗ un-grounded (violation-family
companion token); the old survey (A9) said "no clean sense". Both re-verified here.

## Goal definition (from real code sites)

- `fix_unique_translations`
  (`crates/pyac/src/bin/pyac_dictionary/fix_unique_translations.rs:14`; CLI
  `fix-unique-translations` at `crates/pyac/src/bin/pyac-dictionary.rs:174`):
  *"Fix entries that have multiple unique translations"* — scans for entries with
  more than one `unique_forms` row and **keeps only the first**, then re-apportions
  and writes back. Data error fixed: an entry carrying multiple unique translations
  (the at-most-one constraint breach).
- `fix_unique_translations_impl` (`fix_unique_translations_impl.rs:16`): same
  family — *"Fix unique translation violations by keeping only the appropriate
  one"* (case markers → English prepositions, grammar words → short terms).
- `fix_grammar_unique` (`fix_grammar_unique.rs:11`; CLI `fix-grammar-unique` at
  `crates/pyac/src/bin/pyac-dictionary.rs:176`): *"Update grammar terms to use
  short grammar words as unique translations"* — for each grammar term (case /
  mood / gender / aspect / tense / context / number marker) it **replaces the
  unique translation with a short grammar word** (`ka`→`ob`, `ksuh`→`def`, …).
  Data error fixed: a grammar term's unique translation should be a short grammar
  word, not a long noun phrase.

**Goal definition:** *to correct an error in the dictionary's data — to repair the
unique-translation records (drop a duplicate unique translation, or replace a
grammar term's unique translation with the correct short form).* That is the
**correction / repair-correct sense** of "fix" — **not** physical mending, **not**
the narcotic "fix", **not** "make fixed/stable/stationary", **not** "decide/fix
definitely".

## Code sites (measured)

Gate re-run 2026-12-12 (`cargo test --release -q --test naming_gate -- --ignored`):
**856** function names, **315** violations, **632** ungrounded tokens — matches the
task file. **7 gate-checked identifiers carry the `fix`/`fixes` token** (the gate
`crates/pyac/tests/naming_gate.rs` scans `crates/pyac/src` only, skips `test_` fns
and `main`, splits on `_`):

| # | Site | Identifier | Ungrounded tokens (gate) |
|---|---|---|---|
| 1 | `pyac_dictionary/fix_grammar_unique.rs:11` | `fix_grammar_unique` | **fix (sole)** |
| 2 | `pyac_dictionary/fix_prepositions.rs:11` | `fix_prepositions` | fix, prepositions |
| 3 | `pyac_dictionary/fix_root_words.rs:10` | `fix_root_words` | fix, root |
| 4 | `pyac_dictionary/fix_unique_translations.rs:14` | `fix_unique_translations` | fix, translations |
| 5 | `pyac_dictionary/fix_unique_translations_impl.rs:16` | `fix_unique_translations_impl` | fix, translations (`impl` = Rust keyword, exempt) |
| 6 | `pyac_dictionary/fix_unique_violations.rs:16` | `fix_unique_violations` | fix, violations |
| 7 | `pyac_dictionary/fix_unique_violations.rs:134` | `apply_fixes` | apply, fixes |

**Carrier census (measured — C129/C130 lesson):** **7 gate-checked carriers, 1
sole carrier, 6 co-carriers, 0 non-gate occurrences.** `strip_prefix`
(`pyac_wordnet.rs:175`) and the two `…_fixture` test fns contain the *substring*
"fix" but not the underscore token, so they are not carriers; no `test_` fn carries
`fix`, and no fn outside `crates/pyac/src` carries it. Unlike `pack` (C129: 7 sole
carriers), `fix`'s leverage is narrow: **only `fix_grammar_unique` is a sole
carrier** (`fix` its only ungrounded token — `grammar` ✓, `unique` ✓ already
grounded). The other six are co-carried with a second ungrounded token
(`prepositions`, `root`, `translations` ×2, `violations`, `apply`+`fixes`), so a
vocabulary-side `fix` fix clears `fix_grammar_unique` at most; the rest need their
companion tokens addressed too (C124/C125 multi-token lesson).

**Companion-token grounding (measured — C124/C125 lesson):** `fix` ✗, `fixes` ✗,
`translations` ✗ (confirms C130), but `translation` ✓, `grammar` ✓, `unique` ✓.
So `fix_grammar_unique` fails on **`fix` alone**, while `fix_unique_translations`
fails on **`fix` + `translations`**.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`; concept-word set:
64,515 unique translations). Search `text` renders keys with a leading `su` (C123);
authored glyph spellings are authoritative.

1. **Measure grounding FIRST:** `grounding kwon fix fixes translation translations
   grammar unique` → `fix` ✗, `fixes` ✗, `translation` ✓, `translations` ✗,
   `grammar` ✓, `unique` ✓. Confirms C125 (`fix` ✗) and C130 (`translations` ✗);
   adds `translation` ✓, `grammar` ✓.

2. `search-dictionaryEntry kwon/reference.pyac en "fix"` → **9 matches**;
   `lookup-entry` run on each. **None carries a correction sense** — the "fix"
   surface is a dead end: `twin hma2k` (narcotic-craving-fix, "something craved"),
   `bxin htis` (make-fixed, "make fixed, stable or stationary"), `bxin hret`
   (tissue-fixation, histology), `tcas pyap` (localisation), `tset hwit`
   (pay-back, vengeance), `hret kcat` (firm-attachment), `xr6t swan`
   (kettle-of-fish, "a difficult situation"), `hlaf mruk` (definite-set, "decide
   upon or fix definitely"), `hbu7c` (bushel). Only `hbu7c` carries repair
   lexical forms (fix/mend/repair/restore), but its sense is **physical mending**
   (SUMO GeneralAutomotiveRepair, FootwearAndLeatherGoodsRepair) and its unique is
   "bushel" — it grounds neither "fix" nor the data-correction sense.

3. **Semantic-field breadth searches (C126/C128 lesson — breadth finds the sense):**
   correct (9), repair (7), amend (2), rectify (5), remedy (3), restore (5), cure
   (5), emend (1), edit (2), revise (3), debug (1), troubleshoot (1), adjust (3),
   improve (1), update (3). **The repair/correction sense (not physical mending)
   is carried by multiple grounded entries:**

   | Key | Unique | Definition | WordNet / SUMO | Glyph |
   |---|---|---|---|---|
   | `dyek` | **debug** ✓ | "locate and correct errors in a computer program code" | v:00200606-v / ContentDevelopment | `dy.pya:1316` |
   | `mruk hrum` | **emend** ✓ | "make improvements or corrections to" | v:00208319-v / Writing | `mr.pya:6751` |
   | `hrum hwaf` | **correction-act** ✓ | "make right or correct" / "the act of amending or correcting" | v:00200023-v, n:01252688-n, a:00635278-a / IntentionalProcess | `hr.pya:12325` |
   | `hrok hrum` | **emendation** ✓ | "make amendments to" / "a correction by emending" | v:00998373-v, n:01252795-n / ContentDevelopment | `hr.pya:9673` |
   | `hrum krit` | **copyedit** ✓ | "edit and correct (written or printed material)" | v:00629787-v / Writing | `hr.pya:12348` |
   | `croc hrum` | **remediation** ✓ | "act of correcting an error or a fault or an evil" | n:00260020-n, v:00263435-v / Repairing | `cr.pya:4652` |
   | `hrum pcac` | **mistake-correction** ✓ | "the act of offering an improvement to replace a mistake" | — | `hr.pya:12399` |
   | `gwic hrum` | error-correction ✓ | "something substituted for an error" (noun — an ECC, not the act) | n:06440207-n | `gw.pya:1104` |
   | `hrum tsis` | defect-treatment ✓ | "treatment of a specific defect" | — | `hr.pya:12444` |

   Strongest fits: `dyek` (**debug**) is the CS error-correction sense; `mruk hrum`
   (**emend**) and `hrum hwaf` (**correction-act**) are the general correction
   senses; `hrok hrum` (**emendation**) and `hrum krit` (**copyedit**) are the
   text-correction senses (translations are text). None is physical mending.

4. **Compound-surface searches (C127/C128 lesson — run both; these can be empty):**
   `error-correction` → 1 (`gwic hrum`, the noun ECC); `correction` → 4 (fudge-
   factor, defect-treatment, mistake-correction, error-correction); **`data-
   correction` → 0, `translation-fix` → 0, `repair-data` → 0, `data-fix` → 0,
   `translation-correction` → 0, `error-fix` → 0, `fix-error` → 0, `data-repair`
   → 0.** No *data-specific* correction compound exists — the carrier was found via
   semantic-field breadth, not a compound surface (C128's lesson).

5. **Compound-grounding measurement:** `grounding kwon correction-act correctionAct
   emendation copyedit remediation mistake-correction mistakeCorrection error-
   correction errorCorrection defect-treatment defectTreatment correct correction
   amend amendment rectify rectification fixUniqueTranslations fixGrammarUnique` →
   **every correction compound GROUNDED** (correction-act, emendation, copyedit,
   remediation, mistake-correction, error-correction, defect-treatment + CamelCase
   forms; plus `debug` ✓, `emend` ✓); **every bare token UN-grounded** (`correct`,
   `correction`, `amend`, `amendment`, `rectify`, `rectification` ✗; `fix`/`fixes`
   ✗ from step 1). The correction concept grounds only its **compound/unique
   forms**, never the bare token — **compound-only grounding, confirmed a sixth
   time** (C123 wave-dispatch, C126 record-entry, C127 data-arrangement-format,
   C128 failed-event, C130 tagging-label/make-a-mark, now debug/emend/
   correction-act/emendation/copyedit/remediation/mistake-correction).

**Old-survey correction (`needed-vocabulary.md` A9):** the survey said `fix` = "to
fix (to correct a data error)" — **"no clean sense"**. **Partially stale.** It is
correct that the **"fix" surface** carries no clean sense (all 9 hits are narcotic /
make-fixed / fixation / localisation / pay-back / attachment / kettle-of-fish /
definite-set / physical-repair). But the survey missed that the **repair/correction
sense is carried under other surfaces**: `dyek` (debug, "locate and correct
errors"), `mruk hrum` (emend, "make improvements or corrections to"), `hrum hwaf`
(correction-act, "make right or correct"), `hrok hrum` (emendation), `hrum krit`
(copyedit), `croc hrum` (remediation), `hrum pcac` (mistake-correction). C124's
"trust measurement over stale lists" and C127's "old surveys go stale" apply —
the survey checked the "fix" surface only and stopped.

## External grounding

Not required — two-tier rule: existing entries, so their own source links are the
grounding. `dyek` carries WordNet v:00200606-v + SUMO ContentDevelopment at
`kwon/dy.pya:1316`; `mruk hrum` carries v:00208319-v + SUMO Writing at
`kwon/mr.pya:6751`; `hrum hwaf` carries v:00200023-v / n:01252688-n / a:00635278-a
at `kwon/hr.pya:12325`. Citations verified to resolve in the volume (`pyac-
dictionary source … wordnet "Open English WordNet 2025" "v:00200606-v"` → match).
Per rule 2, sense ids are citations, not keys.

## Metaphor analysis

No physical→digital bridge is needed. The carriers (`debug`, `emend`,
`correction-act`, `emendation`, `copyedit`, `remediation`, `mistake-correction`)
are already **abstract correction senses** (SUMO ContentDevelopment / Writing /
IntentionalProcess), applying directly to correcting data errors — no metaphor is
coined. The physical repair senses (`hrum` repair-act; `hbu7c` bushel's repair
forms) are the physical-mending senses the concept excludes, and neither grounds
"fix".

## Candidate compounds

**None — the new-compound path was considered and rejected.** The concept is **not
missing** (seven grounded entries carry the correction sense), so the full-
verification path is not needed (C126/C127/C128/C130 precedent). Rule 4: never
invent Pyac spellings — a human decision. A hypothetical *data-specific* compound
("data-correction") would be ungrounded and would ground only its own form, not the
bare token `fix`; the grounded correction compounds already give the rename loop a
path.

## Rejected alternatives

- **The 9 "fix"-surface entries** (step 2): narcotic-craving-fix, make-fixed,
  tissue-fixation, localisation, pay-back, firm-attachment, kettle-of-fish,
  definite-set, bushel. None is the correct-a-data-error sense; none grounds "fix".
- **`hbu7c` (bushel)**: repair *lexical forms* but a **physical-mending**
  definition ("repair my shoes") and unique "bushel" — grounds neither.
- **`hrum` (repair-act)**: "putting something in working order again" — physical
  repair, not data correction.
- **`gwic hrum` (error-correction)**: "something substituted for an error" — a
  **noun** (an error-correcting code), not the act of fixing.
- **`croc hrum` (remediation)**: "correcting an error" fits, but the redress/"evil"
  framing (SUMO Repairing + SubjectiveAssessmentAttribute) is moral/restorative —
  a weaker fit than debug/emend/correction-act. Recorded, not the primary carrier.
- **Grounding bare "fix" alone**: not possible (no entry carries it), and would not
  clear `fix_unique_translations` anyway (also fails on `translations`, measured).

## Verdict

**ALREADY-EXISTS** (compound-only grounding — sixth confirmation).

1. **The concept has existing grounded entries.** The repair/correction sense (to
   fix = to correct an error, *not* physical mending) is carried by `dyek`
   (**debug**, "locate and correct errors in a computer program code"), `mruk hrum`
   (**emend**, "make improvements or corrections to"), `hrum hwaf`
   (**correction-act**, "make right or correct"), `hrok hrum` (**emendation**),
   `hrum krit` (**copyedit**), `croc hrum` (**remediation**), and `hrum pcac`
   (**mistake-correction**). The code site's correct-a-data-error use is the
   correction sense applied to dictionary translation data (rule 1: the abstract
   correction sense applies directly; no metaphor coined).
2. **Gate question answered (measured).** These entries ground their
   **compound/unique forms** (debug, emend, correction-act, emendation, copyedit,
   remediation, mistake-correction — all ✓), **not** the bare token `fix` (✗) —
   the compound-form grounding pattern, **confirmed a sixth time**. `correct`/
   `correction`/`amend`/`rectify` are un-grounded too.
3. **Nuance recorded (honest fit).** No entry carries a *data-specific* "correct a
   data error" sense (`data-correction` → 0). The carried senses are general
   correction (correction-act, emend), text correction (emendation, copyedit), and
   CS code-error correction (debug). The data/translation application is a scope
   use, not a distinct missing concept — so this is **compound-only-grounded**
   (like C123/C126/C127/C128/C130), **not a true gap** like C129 pack.
4. **Census (measured).** 7 gate-checked carriers, **1 sole carrier**
   (`fix_grammar_unique` — `fix` its only ungrounded token), 6 co-carriers, 0
   non-gate occurrences. A vocabulary-side `fix` fix would clear at most
   `fix_grammar_unique`; the other six also fail on `prepositions`/`root`/
   `translations`/`violations`/`apply`+`fixes` (separate concepts).
5. **Identifier-side fix is a human decision, recorded not chased.** Clearing
   `fix_grammar_unique` means renaming its `fix` token onto a grounded correction
   form (`grammar` and `unique` are already grounded, so a grounded first token
   would clear it); the rest need companion tokens addressed too. The rename loop /
   human chooses the word (rule 4).
6. **Old survey A9 corrected.** "No clean sense" is right for the **"fix" surface**
   but misses the correction senses carried under debug/emend/correction-act/
   emendation/copyedit/remediation. Verify against the current dictionary.
7. **Do not re-chase.** No new "fix" entry, bare-fix sense, or metaphor search is
   needed. A fix-concept decision touches the 7 carriers above (1 sole, 6
   co-carried). Not PROPOSABLE (concept not missing, rule 4), not GAP
   (compound-only-grounded), not UNRESOLVED (resolved definitively).