# Gate-safe names: reflex terms → grounded Pyac names

Future coders reflexively reach for the words their pretraining taught them:
`compile`, `build`, `write`, `find`, `execute`. Most of those words are NOT
grounded in this repo's dictionary, so a function name built on them raises the
naming gate. This document maps each reflex term to the grounded name the repo
actually uses, lists the blocked terms, and gives the discovery workflow for a
new concept. Every mapping below was verified against the dictionary
(`kwon/reference.pyac`) before being written.

## How the gate judges a name

The gate is `crates/pyac/tests/naming_gate.rs` (`cargo test --release --test
naming_gate -- --ignored`). It scans every `fn <name>` in `crates/pyac/src`,
splits the name on `_`, skips parts under 3 letters and stop words (`new`,
`get`, `set`, `add`, `count`, `index`, `key`, `data`, `result`, `error`, …),
and requires every remaining part to be a **complete unique translation** of a
dictionary entry. A hyphenated unique translation becomes ONE camelCase part:
`computer-file` is `computerFile` (one part), never `computer_file` (two
parts, both of which would need grounding). The concept set is built from
unique translations only — not glosses, not lexical forms — by
`pyac::dictionary::concept_words_from_authored_source` over `kwon/`, and the
`grounding` CLI reads that same set:
`pyac-dictionary grounding kwon <word>…`. A gloss hit is NOT grounding.
Compound components must be root words, never grammar words: grammar entries
carry an explicit `(grammar)` prefix in their definition (the C1 `hkom cyoh`
revert). `test_*` names and `main` are skipped; the gate scans function names
only, not struct fields, variables, or CLI strings.

## The hot list

One row per reflex term. "Use instead" is the identifier form; the Pyac key and
unique translation are the grounded entry behind it; the example is a real
gate-passing identifier in `crates/pyac/src`.

| Reflex term | Use instead (identifier form) | Pyac key | Unique translation | Example in repo |
|---|---|---|---|---|
| compile (from existing material) | `existingMaterialCompilation` | `kcot hk6n` | existing-material-compilation | `existingMaterialCompilation_from_glyph` |
| render | `decode` | `hkom tyac` | decode | `decode_signatureMark` |
| parse (noun) | `parser` | `srit drec` | parser | `pyac_key_parser` |
| validate / expect | `validityConfirmation` | `syan hpot` | validity-confirmation | `validityConfirmation` |
| verify | `validityConfirmation` / `parallelExperimentCheck` | `syan hpot` / `tras drot` | validity-confirmation / parallel-experiment-check | `parallelExperimentCheck` |
| build (abstract structure) | `abstractBuilder` | `tlip plit` | abstract-builder | `abstractBuilder_lookup` |
| write (record data) | `computerDataRecord` | `pwic dzan` | computer-data-record | `computerDataRecord_declaration` |
| find / search / resolve | `locateAttempt` | `tsoc fret` | locate-attempt | `locateAttempt_dictionaryEntry` |
| execute | `implement` | `hrik kres` | implement | `implement_scheduled_probe` |
| typed | `specified` | `nwuk frat` | specified | `specified_vector` |
| plan | `planMaking` | `hrom syet` | plan-making | `planMaking` |
| root | `rootWord` / `etymon` | `hbis hrif` / `tlat hbis` | root-word / etymon | `is_rootWord`, `next_generated_ssa_etymon` |
| canonical | `orthodoxConforming` | `hrif hwaf` | orthodox-conforming | `orthodoxConforming_row` |
| string / sequence | `linearSequence` | `hkom jrac` | linear-sequence | `take_linearSequence` |
| spell | `spelling` | `jlin` | spelling | `key_spelling` |
| lemma | `subjectHeading` | `hti7c hnim` | subject-heading | `subjectHeading_count` |
| usage | `instructionalMessage` | `drut nyac` | instructional-message | `instructionalMessage` |
| forms | `wordForm` | `tlat hfam` | word-form | `lookup_wordForm` |
| file | `computerFile` / `computerFileName` | `kyut hfas` / `vlam` | computer-file / computer-file-name | `is_part_of_speech_computerFile`, `ruleSpecifiedDataProcessing_computerFileName` |
| shard | `separatePart` | `drec pfun` | separate-part | `separatePart_prefix` |
| profile | `metadata` | `hze2t` | metadata | `decode_metadata_line` |
| offset / offsets | `computerAddress` | `kyut hdiis` | computer-address | `with_computerAddress` |
| frame | `framedEnclosure` | `blit tram` | framed-enclosure | `framedEnclosure` |
| invert | `additiveInverse` | `qrat hcen` | additive-inverse | `additiveInverse_constituentUnit` |
| volume | `dictionary` | `kwon` | dictionary | `encode_dictionary` |
| legacy (bequest sense) | `bequest` | `hlen dlip` | bequest | `lookup_bequest_surface` |
| source | `informationSource` | `hpok hsoun` | information-source | `informationSource` |
| number / numeric | `numericalQuantity` | `tyus hnuc` | numerical-quantity | `take_numericalQuantity` |
| signature | `signatureMark` | `srim` | signature-mark | `decode_signatureMark` |
| text | `textualMatter` | `hwus tlat` | textual-matter | `push_textualMatter` |
| synsets | `synset` | `mr6t ksus` | synset | `known_synset` |
| sentences | `sentence` | `djes` | sentence | `sentence_at` |
| operation | `ruleSpecifiedDataProcessing` | `tsen hgut` | rule-specified-data-processing | `addenda_ruleSpecifiedDataProcessing` |
| toc | `tableOfContents` | `dvis hnok` | table-of-contents | `tableOfContents_parser` |
| codelet | `constituentUnit` | `hcen hsek` | constituent-unit | `vector_dependency_probe_constituentUnit` |
| range | `continuousInterval` | `hkic tri2k` | continuous-interval | `programlet_continuousInterval_names_use_the_sequence_cases` |
| sections | `section` | `pfun myoc` | section | `addenda_storage_section` |
| header (front-matter sense) | `frontMatter` | `hyif hwus` | front-matter | `is_frontMatter_sentence` |
| date (datetime sense) | `timestamp` | `tyi2m` | timestamp | `decode_timestamp` |
| location | `localisation` | `tcas pyap` | localisation | `localisation_parser` |
| normalize | `normalise` | `kyoc rwun` | normalise | `normalise_language_name` |
| export | `dataExport` | `hfat sroc` | data-export | `dataExport` |
| english | `englishLanguage` | `pyac qris` | English-language | `decode_to_englishLanguage` |
| subject | `logicalSubject` | `hpam syas` | logical-subject | `take_note_logicalSubject` |
| layout | `dataArrangementFormat` | `hfam hsuf` | data-arrangement-format | `encode_sentence_with_quote_dataArrangementFormat` |
| extremum | `extremePoint` | `trum pcoc` | extreme-point | `extremePoint_storage_probe` |
| code (error accessor) | `label` | `tyec dlut` | label | `label` |
| entry / entries | `dictionaryEntry` | `tlat kwon` | dictionary-entry | `tell_dictionaryEntry` |
| char | `letter` | `prih` | letter | `letter_at` |

Notes that change how you read the table:

- **One token can ground to different translations in different contexts**
  (C38 lesson). `verify` splits into `validityConfirmation` (confirm a
  volume's validity) and `parallelExperimentCheck` (check against a reference);
  `root` splits into `rootWord` (classification) and `etymon` (SSA-name sense);
  `legacy` grounds as `bequest` only at the bequest/index sites, not at the
  old-wire/codelet-shape sites.
- **The gate matches complete unique translations exactly, with no lemma
  handling.** Plural and inflected forms fail: use the singular grounded form
  (`synsets` → `synset`, C26; `offsets` → `computerAddress`, C63; `sections` →
  `section`, C40).
- **CLI command strings are a user-facing contract.** Rename the identifier,
  preserve the dispatch string (C25 `search-dictionaryEntry`, C46 `export`).
- **Already-grounded atoms need no rename.** `decode` (`hkom tyac`), `sentence`
  (`djes`), `synset` (`mr6t ksus`), `section` (`pfun myoc`), `label`
  (`tyec dlut`), `spelling` (`jlin`), `bequest` (`hlen dlip`), `letter`
  (`prih`), `specified` (`nwuk frat`) pass the gate as-is.

## Blocked terms

Words with NO grounding found after thorough sweeps. Do not build function
names on these; pick a different concept word instead. Definitions of what the
CODE means by each blocked/dead word live in
`software-documentation/notes/strata/records/word-definitions.md` (linked per
word below).

- **`pack`** — C71 BLOCKED: ~25 family sweeps found every candidate is a
  physical/container sense (face-pack, hunting-pack, cigarette-pack, back-pack,
  therapeutic-wrap-sheet). The codelet-group sense is already taken by `cluster`
  (`ksus`, B8); byte/value/hex packers have no fitting translation. Definition:
  [`records/word-definitions.md#pack`](../../software-documentation/notes/strata/records/word-definitions.md#pack).
- **`compare`** — C86 BLOCKED: all three sole carriers return
  `std::cmp::Ordering` (relative ORDER for sorting/binary search), while every
  dictionary comparison sense is likeness/similarity; gloss sweeps of
  order/arrange/rank/precede returned no ordering-compare verb. Definition:
  [`records/word-definitions.md#compare`](../../software-documentation/notes/strata/records/word-definitions.md#compare).
- **`rowwise`** — dead literal (C79/C87/C92/C94/C99): no entry carries the
  surface; the row family offers only quarrel/rowing/horizontal-strip senses.
  Code sense: row-at-a-time matrix orientation in the projection bench.
  Definition: [`records/word-definitions.md#rowwise`](../../software-documentation/notes/strata/records/word-definitions.md#rowwise).
- **`programlet`** — dead literal (C88/C98): no entry carries the surface. Code
  sense: the VLIW routine/program unit ("one ceremony's body, run over its own
  frame"). Definition:
  [`records/word-definitions.md#programlet`](../../software-documentation/notes/strata/records/word-definitions.md#programlet).
- **`locale`** — dead literal (C97): no entry carries the surface. Code sense:
  the OS locale setting (LC_ALL/LC_MESSAGES/LANG) that picks the dictionary's
  display language. Definition:
  [`records/word-definitions.md#locale`](../../software-documentation/notes/strata/records/word-definitions.md#locale).
- **`scheduled`** — dead literal (C98): no entry carries the surface. Code sense:
  wave-dispatched by the dependency scheduler (not time-based scheduling).
  Definition:
  [`records/word-definitions.md#scheduled`](../../software-documentation/notes/strata/records/word-definitions.md#scheduled).
- **`buffered`** — dead literal (C13/C98): no entry carries the surface. Code
  sense: position falls inside the read-ahead buffer (`Window::buffered`).
  Definition:
  [`records/word-definitions.md#buffered`](../../software-documentation/notes/strata/records/word-definitions.md#buffered).
- **`pyac`** — proper/project name; no dictionary entry carries the unique
  translation "pyac". Needs a gate exception or a human dictionary decision, not
  a rename (C72, handoff). Dictionary data (2026-12-12, `dict-view.sh language`):
  the atom `pyac` carries unique translation *linguistic-communication-process*;
  `byah` carries *language*; human insight "pyac means language technically" is
  recorded as DATA toward the pending exempt-vs-ground decision (the decision
  stays human). Definition:
  [`records/word-definitions.md#pyac`](../../software-documentation/notes/strata/records/word-definitions.md#pyac).
- **Rust primitive type names and fundamental keywords are EXEMPT** (human
  decision 2026-12-12, commit `293f900`): `u16`, `u32`, `f32`, `f64`, `float64`,
  `uint32`, `float`, and the other Rust primitives/keywords are no longer blocked
  terms — `naming_gate.rs:is_rust_vocabulary` skips them alongside stop words
  (gate 352→334). They are the language's own vocabulary, not project vocabulary.
  For "typed", use the grounded `specified` (`nwuk frat`).
- **`mood`** — only specific-mood entries exist (e.g. declarative-sentence);
  no bare "mood" unique translation (C11; `grounding` says un-grounded).
- **`cite`** — multi-sense mess: `hrec` (commend), `dlut hrec` (secondary),
  `hrec dlut` (reference relation) — none carries the record-a-source-citation
  sense (C10). The `rwoc hl6n` doc citation is *series-link*, not grounding.
- **`code`** — C8: the needed sense is "a short textual designation"; the only
  entries are cryptography/transmission (`hkom`) and body-of-law (`hfaf hkom`).
  Re-pointing would ground a different sense. The error-accessor `code()` was
  renamed to `label` (`tyec dlut`, C30) — that is the grounded path for this
  sense.
- **`render`** — the gate's own doc: the dictionary's senses of "render" are
  about fat, not decoding (`naming_gate.rs:6-9`). Use `decode` (`hkom tyac`).
- **`parse` (verb)** — only the noun `parser` (`srit drec`) is grounded; there
  is no grounded verb for parsing (rename-decisions). Use `parser` for the
  noun; for a verb, pick a different concept word (e.g. `read`, if the sense
  fits).
- **`format`** — no bare "format" unique translation (`grounding`: un-grounded);
  the only computing-adjacent sense is data-arrangement-format (`hfam hsuf`), a
  different word (C7). Use `dataArrangementFormat` for the data-arrangement
  sense; otherwise pick a different word.

## How to find the right name for a NEW concept

1. Run `scripts/dict-view.sh <word>` first. It prints, per matching entry, the
   Pyac spelling, its unique translation, and its definition(s).
2. Read DEFINITIONS, not surfaces. A word that surfaces is not necessarily
   grounded, and a grounded word may mean something else (the render trap).
3. When the literal view is dead, sweep glosses and families:
   `pyac-dictionary search-dictionaryEntry kwon/reference.pyac en "<term>"`,
   then search related family terms. C27 found *linear-sequence* for `sequence`
   by gloss search only — the entry's lexical surface is "string".
4. Check whether the affected module's doc comments already cite a Pyac key
   (the `**word**, Pyac key …` pattern). Aligning the identifier with the
   code's own citation beats coining (C41/C47/C58 pattern).
5. Check whether the codebase already has a gate-passing identifier for the
   concept. Completing an existing convention beats coining (C33/C47/C49/C51).
6. Verify with the `grounding` CLI: `pyac-dictionary grounding kwon <word>`.
   A gloss hit is NOT grounding — the gate matches complete unique translations
   exactly. Resolve a key's full entry with
   `pyac-dictionary lookup-entry kwon/reference.pyac "<spelling>"`.
7. Prefer the singular grounded form when the plural is ungrounded (C26).
8. Never re-point an entry or invent vocabulary — that is a human decision. If
   no existing unique translation fits after 5 candidates, report BLOCKED: the
   gap is a real finding, not a failure to paper over.

## Maintenance

- When a rename run grounds a new word, append a row to the hot list above.
- The run log is `software-documentation/notes/strata/records/auto-rename.tsv`
  (source of truth); verdicts live in `software-documentation/notes/strata/teacher-handoff.md`.