# Vocabulary proposal — `wave` (VLIW ready-wave)

*Student research: vocab-wave-c123, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md` (commit 07bc245): research on an existing concept,
not a new-compound proposal.*

## English surface

**wave** — the VLIW sense: a batch of instructions ready for execution.
Blocks `record_dependency_waves` and `execute_wave` (×2 in the gate's scan
scope; plus trait/impl sites in `pyac-vliw-core`, listed below).

## Goal definition (from real code sites)

- A **wave** is a maximal batch of dependency-graph nodes (normalized
  instruction actions) with no unresolved dependencies among them — the ready
  set at one topological level. `build_dependency_waves`
  (`crates/pyac-vliw-core/src/semantics_runtime/dependency_scheduler.rs:118`):
  "Construct stable execution waves for a set of normalized sentences. … The
  single scheduler thread claims a complete ready wave before workers execute
  it; workers synchronize at the wave boundary before the next wave is
  admitted."
- `DependencyActionExecutor::execute_wave`
  (`dependency_execution.rs:12`): "Executes captured dependency actions.
  Synchronous workers receive a whole ready wave and return its results
  together."
- `DependencyActionExecutor::record_dependency_waves` (`dependency_execution.rs:48`):
  "Report the normalized graph's static topological depth for worker
  diagnostics."

## Code sites (measured)

Gate scan scope — `crates/pyac/src` (the 315-violation gate; output of
`cargo test --release -q --test naming_gate -- --ignored`, checked 856 names,
315 violations, 632 ungrounded tokens):

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/execution/formal_event.rs:224` | `execute_wave` (`CpuDependencyWaveExecutor`) | execute, wave |
| `crates/pyac/src/bin/pyac_dictionary/probes/dispatch.rs:476` | `execute_wave` (probe executor) | execute, wave |
| `crates/pyac/src/bin/pyac_dictionary/probes/dispatch.rs:497` | `record_dependency_waves` | record, dependency, waves |
| `crates/pyac/src/execution/formal_event.rs:391` | `cpu_contingentDependency_wave_worker_evaluates_the_independent_batch` (test fn; does not start with `test_`, so the gate scans it) | cpu, wave, worker, evaluates, independent, batch |

Same identifier family outside the gate scan scope (a rename must follow them):

- `crates/pyac-vliw-core/src/semantics_runtime/dependency_execution.rs:17,50,72`
  — trait `DependencyActionExecutor::{execute_wave, record_dependency_waves}`
  and `SequentialDependencyActionExecutor::execute_wave`
- `crates/gpu/worker/src/gpu/cuda.rs:1394,1603` —
  `CudaDependencyWaveExecutor::{execute_wave, record_dependency_waves}`
- test mocks in `crates/pyac-vliw-core/src/semantics_runtime/tests/dependency_normalizer*.rs`
  (5 files) and `tests/dependency_normalizer.rs`

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes):

1. `cargo run --release --bin pyac-dictionary -- search-dictionaryEntry kwon/reference.pyac en "wave"`
   → 12 entries carry "wave" as a **plain** translation.
2. `cargo run --release --bin pyac-dictionary -- lookup-entry kwon/reference.pyac "<key>"`
   on each of the 12 keys:

| Key | Unique translation | Definition | WordNet |
|---|---|---|---|
| `pram twis` | rapid-rise | something that rises rapidly | n:07367435-n |
| `kcek dlop` | undulating-curve | an undulating curve | n:13891583-n |
| `dlop hpoun` | undulating-hairdo | a hairdo that creates undulations in the hair | n:05266723-n |
| `dlop hdoun` | undulating-motion | (physics) a movement up and down or back and forth | n:07360193-n |
| `vran clic` | coiled-curl | twist or roll into coils or ringlets | v:01226180-v |
| `hsun crek` | wafture | the act of signaling by a movement of the hand | n:07288732-n |
| `hsun gwin` | brachiation | swinging by the arms from branch to branch | n:00284294-n, r:00488998-r, v:01449520-v |
| `hjen nwen` | women's-reserve-member | a member of the women's reserve of the United States Navy | n:10790734-n |
| `fr6n nwuk` | unusual-weather-condition | a persistent and widespread unusual weather condition (especially of unusual temperatures) | n:11544884-n |
| `hzat hqan` | aegir | a high wave (often dangerous) caused by tidal flow … | n:07418520-n, v:00039201-v |
| `hsot hcaut` | sudden-increase-wave | a movement like that of a sudden occurrence or increase in a specified phenomenon | n:00346921-n |
| `hriuc dlop` | moving-ridge | one of a series of ridges that moves across the surface of a liquid … | n:07366790-n |

**None of the 12 carries bare "wave" as a unique translation** — every unique
translation is a compound or a different word, and all 12 senses are
physical/bodily/weather.

3. The term made for the wave-dispatch concept (task-file rule 6):
   `lookup-entry kwon/reference.pyac "hzat hfat"` →
   - unique translation: **wave-dispatch**
   - definition: "at each scheduled wave, a dispatcher decides whether to send
     out ready orders or wait and combine them with later orders"
   - source link: doi `10.1007/s00291-020-00607-8`, OR Spectrum 43 (2021),
     relation `described-in`
   - glyph record: `kwon/hz.pya:2340-2343` (`hzat hfat na tlat kwon ksuh`,
     `nwuk ryan` row for `wave-dispatch`, doi link, definition row)

Spelling note: the search output's `text` field renders keys with a leading
`su` and digit glyphs as `2`/`6` (e.g. "su dlop hpo2n"); the authored glyph
source carries the two-word keys above (`dlop hpoun`, …). `lookup-entry` on
the rendered forms returns found=false; on the glyph spellings, found=true.

## Gate question: does `hzat hfat` ground the token `wave`?

**No — measured, not inferred.** The gate (`crates/pyac/tests/naming_gate.rs`,
sharing `crates/pyac/src/dictionary/concept_word.rs`) builds the concept-word
set from **unique translations only**
(`concept_words_from_authored_informationSource`) and checks each `_`-split
identifier token (≥3 chars, non-stop-word) against (a) exact match as a
complete unique translation, or (b) `spells_compound_gloss` — a hyphenated
gloss with hyphens removed (the CamelCase path: `wave-dispatch` →
`waveDispatch`).

The gate's own verdict command:
`cargo run --release --bin pyac-dictionary -- grounding kwon wave waves wave-dispatch execute record dependency waveDispatch`:

| Token | Verdict |
|---|---|
| wave | un-grounded |
| waves | un-grounded |
| wave-dispatch | **grounded** |
| waveDispatch | **grounded** |
| execute | un-grounded |
| record | un-grounded |
| dependency | un-grounded |

So `hzat hfat` grounds the **compound** `wave-dispatch` (and its CamelCase
identifier form `waveDispatch`), not the bare token `wave`/`waves`. The
blocked identifiers fail on `wave`/`waves` **and** on
`execute`/`record`/`dependency` — grounding bare `wave` alone would not clear
them. What would clear them: a rename whose every token is grounded, i.e.
built on the grounded compound form (`waveDispatch`-style). That is an
identifier-side decision (human / rename loop), not a dictionary addition.

## External grounding

Two-tier rule: existing entry, so its own source links are the grounding;
verified to resolve.

- `hzat hfat` cites doi `10.1007/s00291-020-00607-8` (`described-in`). It
  resolves: https://doi.org/10.1007/s00291-020-00607-8 → Crossref metadata:
  Nils Boysen, Stefan Fedtke, Stefan Schwerdfeger, "Last-mile delivery
  concepts: a survey from an operational research perspective", *OR Spectrum*
  43(1):1–58, print March 2021, online 2020-09-21,
  https://link.springer.com/10.1007/s00291-020-00607-8. The citation in the
  entry matches the resolved article exactly.
- The survey's reference list (in the same Crossref response) carries the
  dispatch-wave literature the entry's definition describes: Klapp, Erera &
  Toriello, "The dynamic dispatch waves problem for same-day delivery", *Eur
  J Oper Res* 271:519–534 (2018); "The one-dimensional dynamic dispatch waves
  problem", *Transp Sci* 52:402–415 (2018). In that literature a dispatch wave
  is a batch of orders released together at a scheduled time — the
  batch-of-work sense the VLIW code uses.

## Metaphor analysis

The physical→digital bridge is already carried by the entry itself:
`hzat hfat`'s definition uses "wave" in the scheduling sense ("at each
scheduled wave … send out ready orders"), grounded in published OR literature
where dispatch waves are batches of orders. No new metaphor argument is needed,
and per the two-tier rule no external citation paperwork is required. The bare
physical senses in the dictionary (12 entries above) are **not** the grounding
for the VLIW use — and the gate would not accept them anyway: plain `ryan`
translations ground nothing; only complete unique translations do.

## Code fit (question b)

The entry's concept — wave-dispatch: at each scheduled wave, send out ready
orders or wait and combine them with later orders — is the mechanism family
these functions belong to:

- `build_dependency_waves` groups independent actions into topological ready
  waves; the dispatch loop (`dependency_execution.rs:410-479`) claims one
  complete ready wave per iteration, executes it, commits its results, and
  admits the next wave — at each scheduled wave the ready batch is sent out.
- The "wait and combine with later orders" alternative corresponds to the
  pipelined opt-in (`max_in_flight > 0`, completion-driven scheduling) that
  the same trait offers.
- `execute_wave` is the worker-side execution of a dispatched ready wave;
  `record_dependency_waves` reports the static wave count (topological depth)
  for diagnostics.

Fit verdict: the entry names the concept (wave dispatch in scheduling) the
human made the term for, and the code implements wave-boundary dispatch. The
two blocked functions are components of that mechanism rather than the
decide-and-send act itself — concept-level fit, which is what the naming gate
checks (identifier words point at real concepts).

## Candidate compounds

None. No new compound is proposed — the term already exists
(`hzat hfat` / `wave-dispatch`, grounded and externally cited). A new-compound
path would require full verification of every component; that path is not
taken and should not be re-chased.

## Rejected alternatives

- **Bare `wave` as a new entry/sense**: the 12 physical senses all carry
  compound or different unique translations; none grounds the token. Creating
  a bare "wave" unique translation would be a new-sense proposal needing full
  treatment — and unnecessary, since the human already made `hzat hfat` for
  this concept.
- **Physical-wave metaphor via plain translations**: the gate accepts only
  complete unique translations; the 12 plain "wave" translations
  (rapid-rise, undulating-motion, moving-ridge, …) are `ka ryan` rows and
  ground nothing. The metaphor route is moot for these identifiers.
- **`hzat hzak`**: verified via `lookup-entry` — unique translation
  "wind-rippled", definition "shaken into waves or undulations as by wind". A
  different entry (wind-rippled water), not the wave-dispatch term.
- **Plural `waves`**: un-grounded (Group C plural surface); no unique
  translation "waves" exists. A rename must avoid the plural surface or the
  gate-side plural decision must cover it.

## Verdict

**ALREADY-EXISTS.**

1. The concept has an existing grounded entry: `hzat hfat`, unique translation
   `wave-dispatch`, definition "at each scheduled wave, a dispatcher decides
   whether to send out ready orders or wait and combine them with later
   orders", grounded in OR Spectrum 43 (2021), doi 10.1007/s00291-020-00607-8
   (resolves; Crossref metadata matches the entry's citation exactly).
2. Gate question answered: the entry does **not** ground the bare tokens
   `wave`/`waves` inside `execute_wave`/`record_dependency_waves` (measured
   with the `grounding` command and the gate test itself). It grounds the
   compound forms `wave-dispatch` / `waveDispatch`.
3. No vocabulary action is needed for `wave`. Clearing the blocked identifiers
   is an identifier-side rename onto grounded components (human decision);
   note those identifiers also carry other un-grounded tokens
   (`execute`, `record`, `dependency`), so a wave-only fix would not clear
   them regardless.
4. Do not re-chase: no new "wave" entry, no bare-wave sense, and no
   physical-metaphor grounding search is needed.