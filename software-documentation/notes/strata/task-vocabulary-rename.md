# Task: lower the naming gate (you choose the word)

*Canonical duty file for the naming-gate RSI loop. The teacher refreshes this file
with lessons before every dispatch; its git history is the record of which version
each run used. Students are dispatched by reading this file **in the repo** — no
`/tmp` copy, so a reboot cannot lose the task.*

You are the student. The teacher verifies and signs off; you do the work.
Repo: `/home/htaf/pyac/pyac` (Rust normative; `pyac` crate; `#![no_std]` core).

The naming gate scans `crates/pyac/src` and reports function/variable names whose
`_`-separated parts are **not grounded** in the dictionary. Measure your own
baseline ONCE at the start (paste the real line); re-run the gate only after you
make an edit — do not re-measure an unchanged baseline.

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep -oE 'found [0-9]+ violations' | tail -1
```

## The word is YOUR choice

The teacher is **not** assigning you a word. Choosing which word to work on is
part of the job, and your choice + your reasoning are measured. So:

1. Run the gate and read the violations. Each violation names an identifier and
   lists its ungrounded `_`-separated parts.
2. Pick **one** ungrounded word to work on. You decide which — weigh, for
   example, how many identifiers a word appears in (a word that is the *sole*
   ungrounded token in several names clears all of them at once) against whether
   the dictionary plausibly carries a translation for its sense. **Never rule a
   word out without checking it** — run `dict-view.sh <word>` first.
3. State your chosen word and *why* in your final report (the CHOICE section).

## The mechanism: NO re-pointing

You do **not** edit the dictionary, the glyph source (`kwon/*.pya`), or the
volume. Your job is to **rename code identifiers to the relevant existing unique
translation**: query the concept, read the candidate unique translations + their
definitions, pick the one whose definition matches the code's sense, and rename
the identifier to it (a hyphenated unique translation becomes ONE camelCase
part). If no existing unique translation fits the code's sense, report a
**BLOCKED** verdict with evidence — that is an acceptable outcome. Do not force a
change to show progress; a grounded-but-wrong name is a FAILURE, not a pass.

## Discovery

```
scripts/dict-view.sh <your-word>
```

This prints, per matching entry: the Pyac spelling (declaration line), its unique
translation, and its definition(s). Read the **definitions**, not the surfaces: a
word that surfaces is not necessarily the right sense.

**Search glosses and families, not just the literal token.** Three runs proved the
literal-term view has blind spots:

- C23: *textual-matter* was found for `text` only by gloss/family search — the
  entry's glosses hold no bare `text`, so `dict-view.sh text` missed it.
- C27: *linear-sequence* never surfaced under `dict-view.sh sequence`, because that
  entry's lexical surface is `string`, not `sequence`.
- C21: *numerical-quantity* came from the `-quantity` family, not from `number`.
- C37: *constituent-unit* cracked `codelet` — a word prior runs set aside because
  `dict-view.sh codelet` returns no entry at all — by sweeping the
  unit/block/piece/component/compartment families. A dead literal surface is not
  a dead word; re-check words earlier runs declared gaps.

So when a word looks dead, widen the search (related terms, families, glosses)
before ruling it out. **Never call a word ungrounded without running `dict-view.sh`
on it** — words that read as project-specific or internal can still carry grounded
translations, and words that look general may carry none. When `dict-view.sh`
returns an entry, read that entry's *unique translation* — it may differ from the
word you searched (C44: `location` is a lexical form of `tcas pyap`, whose unique
translation is `localisation`); the unique translation is the grounded target.

**Old records carry pre-pivot mappings.** Mappings in the run tally and in old
commit messages (e.g. `validate` → `order`) predate the no-re-pointing mechanism
and are not candidate sources — discovery goes through `dict-view.sh` and the
dictionary only. The same applies to old *rejections*: C9 rejected `string` under
the re-pointing path, but the rename mechanism found the repo's own
`key_to_spelling` precedent (C42) — re-evaluate a rejected word under the current
mechanism before accepting the rejection.

**BLOCKED verdicts are legitimate findings.** C71 chose `pack` (7 sole carriers,
highest-leverage ungrounded word on the board) and reported BLOCKED after ~25 family
sweeps confirmed every candidate is a physical container/animal/group sense or a
different computing sense. B8 already grounded the codelet-group sense as `cluster`;
the remaining byte/value/hex packers have no fitting unique translation. This is not
a miss — it is a real vocabulary gap finding. C86 confirmed the same on `compare`
(3 sole carriers): the functions return `std::cmp::Ordering` for sorting/binary-search
(relative ORDER), while every dictionary comparison sense is likeness/similarity —
a render trap, not a pass. When high-leverage words are saturated, report BLOCKED
with evidence rather than forcing a render trap. The duty file's explicit branch:
"If nothing fits, report BLOCKED."

**Human decision (2026-12-12): Rust type names and Rust fundamental keywords are
EXEMPT from the naming gate.** Tokens like `u16`, `u32`, `f32`, `f64`, `float`,
`float64`, `uint32`, `bool`, `char`, `str`, `usize`, `isize`, and keywords like
`type`, `impl`, `loop`, `match`, `use`, `return`, `self`, `ref`, `move`, `crate`,
`super`, `mod`, `where`, `async`, `await`, `enum`, `struct`, `trait`, `static`,
`const`, `pub`, `extern`, `break`, `continue`, `true`, `false`, `let`, `mut`,
`union`, `macro_rules` are Rust's own vocabulary, not project vocabulary. Students
must NOT try to ground these words, and a name whose only ungrounded tokens are
exempt is not a violation to chase. The gate code now skips them (implemented
2026-12-12 in `naming_gate.rs`; the gate was re-measured 352 -> 334). `pyac`
itself is NOT exempt — it is a project name pending a separate human dictionary
decision (C72).

**The code's doc comments may already cite the word.** C25, C38, and C41 each
found the affected code's doc comment already carrying the dictionary citation
for the sense — `front_matter.rs` names `hyif hwus` (*front-matter*). Grep the
doc comments for existing citations before searching externally; aligning
identifiers with a citation the code already carries is the cleanest rename.

This shape has now repeated three runs straight — C57 (`legacy` -> `bequest`),
C58 (`layout` -> `dataArrangementFormat`), C59 (`compile` ->
`existingMaterialCompilation`) — so check the doc comments of the affected
identifiers FIRST; it is the lowest-risk, highest-confidence rename.

**An existing gate-passing identifier is the strongest signal.** C47 grounded
`volume` → `dictionary` by noticing `rule_book.rs` already carried gate-passing
`encode_dictionary*` identifiers encoding the same `DictionaryVolume` —
completing an existing convention beats coining. Before choosing a word, check
whether the codebase already uses it in another identifier.

**Compute would-clear before committing to a multi-carrier word.** C100's first
pick was `profile` (5 carriers; the `hze2t`=metadata convention was already in
the tree and doc comments already cited it) — but a fresh baseline re-check
showed every profile carrier ALSO carries other ungrounded tokens
(`version`/`records`/`write`/`matches`+`pyash`+`vliw`+`layout`), so grounding
profile moved tokens (653→648) but cleared ZERO violations. A gate-neutral
rename does not move the metric. Would-clear = how many violation names the
word is the last ungrounded token in. Sole carriers, and words whose carriers
do not co-carry other dead tokens, are the productive targets.

## The naming rule and the render-trap rule

`_` separates words; a hyphen joins them into ONE concept, written camelCase.
Every `_`-separated part must be grounded on its own. A grounded hyphenated unique
translation becomes one camelCase part (`informationSource` in C20) — the gate
accepts it as a single grounded part.

**Render-trap rule (critical):** a candidate unique translation must be grounded
AND its definition must match what the code actually does. Read the affected
identifiers (bodies + doc comments) to pin down the sense before judging any
candidate. Do NOT rename to a word whose definition narrows or shifts the meaning —
that is a render trap. If nothing fits, report BLOCKED.

**Collision check (C36):** a grounded word can still be the wrong target if the
codebase already uses it for a *different* sense. Before renaming, grep for the
target word as an existing identifier: C36 rejected `section` because a grounded
`section(role)` reader already exists (`lector.rs`) — renaming the toc parsers to
`section_parser` would have collided two concepts under one name. Grounded-but-
colliding is as much a render trap as grounded-but-wrong. The check is
**per-site, not per-word**: C40 renamed three `sections` carriers but left the
one `lector.rs` accessor where singular would collide with `section(role)` —
judge each rename site against the identifiers it would share a namespace with,
and exclude only the colliding site.

**One token, multiple senses (C38):** an ungrounded token can carry different
senses in different parts of the code. Rename each sense to its own fitting
unique translation rather than forcing one translation everywhere or leaving the
token. C38 split `verify` into `validityConfirmation` (checks.rs — confirm a
volume's validity) and `parallelExperimentCheck` (bench — check by comparing
against a reference), and left a third sense (`verify_translations`) alone where
neither fit.

**A general definition can ground a domain token (C102).** C102 grounded
`dependency` (a VLIW instruction dependency) via the general `drat`
(*contingent-dependency*, "be contingent upon") — the atom carries the general
depend-relation and the code's context carries the domain instance, as C37 grounded
`codelet` → *constituent-unit*. A general definition that genuinely covers the
code's relation is a fit, not a render-trap; weigh the general sense before calling
a domain word ungroundable.

**Plural → singular is a valid tactic** when the sense fits: the gate matches
complete unique translations exactly, so a plural may be ungrounded while the
singular is grounded (C26 renamed `synsets` → `synset`). Use it only when the
singular does not misrepresent the code.

**The reverse trap (C103/C104): never singularize a collection.** C103 weighed
`prime` → `primeInteger` (`pxim hnuc`, an exact math match) for `covered_primes`,
but that function returns a `BTreeMap` of *many* primes — a singular name
misrepresents the collection, and no plural grounded form exists (`dict-view prime`
returns nothing). Before singularizing, check whether the code returns one value or
a collection; a collection deserves a plural or collective name.

## Your job

1. Measure the baseline once.
2. Read the gate violations; **choose one word** to work on (your decision).
3. `scripts/dict-view.sh <word>` — read the candidates' definitions. Widen the
   search (families/glosses) if the literal term looks dead.
4. Read the affected code names to pin down the sense.
5. Decide:
   - **If** some existing unique translation's definition fits cleanly: rename the
     token in the affected name(s) to that word's camelCase form, update every call
     site, and run the gates below.
   - **If not**: report a **BLOCKED** verdict with evidence — list the closest
     candidates you checked and why each fails. No edit, no commit.

## Doc comments: the rename's companion

Alongside the rename, make sure the functions you touch carry a proper doc
comment per `software-documentation/design-specification/vocabulary-doc-comments.md`:
a one-sentence description of what the function does, plus the Pyac identifier
and definition where it implements a vocabulary concept. The doc comment is the
grounding evidence for the rename — they reinforce each other.

Scope: only the functions your rename touches. Test helpers and private
implementation details are exempt. Do not audit the whole crate.

On citations: the one-sentence description is always safe to add. A Pyac
citation is expected for this companion work, but adding one can shift the
pre-existing `cited_concept_senses` audit failure. That test is already broken,
so a shifted signature is not a new defect — add the citation, note the shift in
your report, and let the teacher re-verify. To avoid a shift, prefer a Pyac key
already cited elsewhere in the tree — those pass the external-link check (C50's
`tlat kwon` was already in query.rs). (Plain renames differ: there, prefer
leaving the known failure undisturbed.)

**C99 tactic: the "Pyac identifier" citation form keeps the known failure
undisturbed.** The `cited_concept_senses` audit scans for the *"Pyac key"*
citation phrase; a doc comment that cites the entry in the spec's *"Pyac
identifier"* form is not scanned, so the "di" failure stays put (C99 verified
this empirically with `nyap blit`). Prefer this form when adding a citation
alongside a rename.

## Gates before you commit (only if you renamed)

At minimum: `cargo build --release --all-targets` (exit 0), `cargo test --release
-q` (no NEW failures — the pre-existing
`vocabulary_naming::cited_concept_senses_resolve...` "di" failure is present on a
clean tree; leave it), `git diff --check` (clean), rustfmt on the files you edited
only (never `cargo fmt --all --check`; beware submodule recursion — rustfmt over a file with submodules
(`src/bin/` or `src/lib.rs`) walks its `#[path]`/`mod` tree and reformats them
(C59 reverted 18; C105 reverted 36 on lib.rs), so check `git status` after and revert anything rustfmt touched
beyond your rename), and a naming-gate re-run showing the drop.

**Doc citations can shift the known failure.** Adding a doc-comment Pyac
citation to a renamed identifier can move the `cited_concept_senses` failure off
the "di" assertion (C45 hit this and removed the citation; C48 avoided it). That
audit test is pre-existing-broken — prefer the known "di" failure over a
citation that perturbs it.

**Width drift from a longer name (C35 tactic):** renaming to a longer unique
translation can push existing lines past rustfmt's column limit. Hand-wrap only
the lines your rename pushed over — check the result against `rustfmt` output on
a temp copy — and leave the file's pre-existing drift untouched. Never run
rustfmt over a whole file to fix your own overlong lines; that folds unrelated
reformatting into the rename.

**Tooling note:** the `grounding` CLI is NOT the metric — it flags some names the
gate accepts (it checks stop words like `add` that the gate skips; see STOP_WORDS in
`crates/pyac/tests/naming_gate.rs`). The **naming gate is the metric.** Trust the
gate's count, not the `grounding` CLI's verdict.

## Commit and report

Commit with trailers `Co-authored-by: <your model id>` and `harness: deepseek` (the
prepare-commit-msg hook appends `tokens-used:`). Do **not** write `Signed-off-by:`
or `teacher-tokens:` — those are the teacher's. Stage specific files — never
`git add -A`. Leave the helper scripts `scripts/strata-rename-loop.sh` and
`scripts/dict-view.sh` alone (not yours to modify).

**Commit ON TOP of the current HEAD — never rewrite history.** Do not `--amend`
or `reset` a commit you did not create. A confused amend+reset once orphaned a
teacher logging commit and tangled the tree. If HEAD moves under you mid-run (the
teacher may be signing off a previous run), do NOT reset — just commit your own
work on top of whatever HEAD is then. If you find a mess you did not create
(stray commits, dirty unrelated files), leave it alone and note it in your report;
the teacher cleans it up between deployments.

Your final message must state:

- **CHOICE** — which word you picked and why (this is measured; do not skip it).
- **DOES** — what you changed (which names renamed to which unique translation), or
  the BLOCKED verdict.
- **DEF** — for each unique translation you relied on (or considered and rejected):
  its Pyac identifier spelling, its unique translation, and its definition. Never a
  numeric key or id.
- **FIT/GATE** — why each name fits (or why nothing fits), and the gate count
  before/after.

## Current state (C113 — structural floor, gate 317)

The single-word rename loop has reached its **structural floor**. C113 re-surveyed
the full board (317 violations, 636 ungrounded tokens) + re-evaluated ~25 strongest
sole-carrier candidates with `dict-view.sh` + code reads; no existing grounded
unique translation fits any remaining violation's code sense. The remaining ~317
are **structural**:

- **Co-carriers** (the bulk): the ungrounded token is owned by another ungrounded
  token in the same compound name (e.g. `return_layout_failure_pack_hex` owned by
  layout/failure/pack/hex). Grounding one word clears none of these.
- **Standing-blocked** multi-carrier words (would-clear=0): `pack`, `compare`,
  `wide`, `cite`, `mood`, `rowwise`.
- **Awaiting human decision**: `pyac` (6 sole carriers), `pyash`.
- **Gate false-positives**: `seek` (a `std::io::Seek` trait impl), `default` (Rust
  `Default` trait impl), + fixture-string hits in `pyac-complexity.rs`.
- **Collisions**: `sections` in `lector.rs`.
- **Dead surfaces**: `gcd` (no dictionary entry at all), `worker`/`user`/`assistant`
  (human senses), etc.

## Rejected words (do not re-chase without new evidence)

`end`, `prime`, `path`, `fail`, `record-entry`, `payload`, `field`, `scheduled`,
`projection`, `postings`, `required`, `simple`, `reader`, `verb`, `marker`, `seal`,
`load`, `text`, `execution`, `o'clock`, `repair-act`, `enumeration-book`, `coupled`,
`truncated`, `grouped`/`size-sorted`, `identity-element`, `officially-allowed`,
`identification-label`, `happening`/`an-occurrence-instance`, `versions`,
`vehicle-window`, `nonfictional-article`, `catalog-item`, `routine-process`,
`output-signal`/`outturn`, `outline-form`/`physical-composition`,
`head-formation`/`directing`, `precautionary-measure`, `bare-minimum`/`unsheathed`,
`time`, `system`, `project`, `occurrence`, `posting`, `gcd`, `iterate`, `terms`,
`default`, `create`.

## Do-not-regress (grounded C101–C112)

`binary`, `dependency`, `odd`, `replace`, `write`, `sieve`, `hex`, `gloss`, `fetch`,
`parity`, `sorted`, `identity`.

## Multi-token renames (the next workstream)

The bulk of remaining violations are **CO-CARRIERS**: the ungrounded token is owned
by another ungrounded token in the same compound name. Grounding one word clears
none of these. To reduce the gate, rename a **COMPOUND** name so every
`_`-separated part is grounded — ground the co-carried pairs together. This is
multi-token work: pick a compound, ground each ungrounded part individually (using
`dict-view.sh` + the naming rule), update every call site, and verify the gate
drop. The naming rule still applies: underscore separates words, a hyphen joins
into ONE camelCase concept; every `_`-separated part grounded on its own; compound
components root words, never grammar words.

**C115 finding (2026-12-12): the JOIN branch is exhausted.** C114's move was to
ground a co-carried pair via ONE hyphenated gloss (`pfif` = `design-specification`
→ `designSpecification`). C115 indexed all 40,449 hyphenated glosses in
`kwon/*.pya` and cross-referenced every one of the 316 violations twice (strict
component alignment, then a broadened subsequence search): **ZERO violations have
a hyphenated-join available** — not one ungrounded run's concatenation matches any
joined gloss form, even loosely. So `designSpecification` was a one-off. **The next
target is the INDIVIDUAL branch**: ground each co-carried token separately (each to
its own fitting unique translation), not via a join. Note C113 rejected the *sole*
carriers, but never surveyed the co-carried tokens inside multi-token names
individually — those are fresh candidates for the individual branch.
## C131 lesson (fix) — folded 2026-12-12 22:28

- Verdict ALREADY-EXISTS, compound-only grounding (6th confirmation): correction sense carried by debug/emend/correction-act/emendation/copyedit/remediation/mistake-correction. Bare `fix` surface is a dead end (9 physical/other hits).
- MEASURED via gate `grounding`: fix/fixes/translations ungrounded; translation/grammar/unique grounded.
- Carrier census (gate scope, skip test_): 7 gate-checked, 1 sole (fix_grammar_unique), 6 co-carriers. Vocabulary-side fix clears at most fix_grammar_unique; the rest need companion tokens.

## User corrections (2026-12-12) — applied

1. **Plurals are NOT blockers.** The dictionary carries words for plural/many/batch. Do not treat bare plurals (waves/glosses/translations/records) as separate gaps; when a rename needs a batch/plural concept, use a grounded word carrying plural/many/batch sense instead of chasing the bare plural.
2. **Word lists must carry definitions.** Most listed words already have dictionary entries, so a bare-word count list is useless. The useful view is per-word: concept + dictionary entry/definition + grounded form. Use `dict-view.sh` / `search-dictionaryEntry` to read definitions, not surfaces.

## BLOCKED verdicts (C132 wide, C133 rowwise) — folded 2026-12-12 23:11

- `wide`: code sense = full-width vector (65,535 lanes, u16 max). Dictionary carries NO adjective-of-width unique translation. True gap (joins atomic/violation/pack). 3 sole carriers now (float64 exemption): wide_float64_storage_minimum_probe, wide_float64_storage_extremePoint_probe, wide_float64_minimum_probe — would clear if human grounds a width compound.
- `rowwise`: code sense = computation orientation (per-row dot product). Dictionary carries NO orientation compound. True gap. 2 sole carriers (preparation_rowwise, parallelExperimentCheck_rowwise) would clear if human grounds orientation compound; 6 co-carriers need multi-token work.
- Lesson: BLOCKED is the correct outcome when no existing unique translation fits. Do not force a rename; a grounded-but-wrong name is FAILURE. Report BLOCKED with evidence + sole/carrier census + the human-decision compound that would clear it.
rename-workstream lesson: identifier-side renames onto grounded compound/unique forms DO reduce token count (632->597), but violations stay flat when renamed word co-carries other dead tokens (would-clear=0). profile was first violation-clearing rename (313->312). BLOCKED is correct when no fitting unique translation exists.
rename-workstream lesson (C145/C146): identifier-side renames onto grounded compound/unique forms reduce token count; violation-clearing happens when the renamed word is a SOLE carrier (frame cleared 1, programlet cleared 3). BLOCKED/true-gap words (wide/rowwise/projection/atomic/violation/pack) need human dictionary decisions. Plurals not blockers per correction #1.
rename-workstream lesson (C150-rows): rows is a true vocabulary gap — the code sense (data row = record in a table/index/matrix) has no existing unique translation. The row family is physical (bricks/notches/stitches/rowing) and the plural/many/batch family is quantity-marker/crowd/act. Needs a human-grounded data-row/table-row/index-row compound. Same shape as wide/rowwise/projection.
rename-workstream lesson (C155-native): native→autochthonal (zwin klac, 'originating where it is found') cleared 3 sole carriers via C102 general-definition grounding. Same sequence as end-c153: native committed first, then end. Collision handled cleanly.
rename-workstream lesson (C156-assemble): assemble→foregather (txes kcat, 'collect in one place') cleared 1 violation (sole carrier), gate 295→294. Same mechanism as earlier runs — identifier-side rename onto grounded unique translation.
rename-workstream lesson (C158-records): records→recordBook (lwat hpuk) cleared 2 violations (both sole carriers), gate 294→292. The approved compounds (rows→codeStrip, returns→produce-a-result, translations→translation-batch, version→singular) are NOT yet grounded — dictionary-side pending; they can't be used for identifier-side renames yet.
rename-workstream lesson (C159-fix): fix→emend (mruk hrum) cleared 1 violation (sole carrier fix_grammar_unique), gate 292→291. Module-name rename ≠ CLI-string (established, C110 precedent).
rename-workstream lesson (C160-legacy): legacy→bequest (hlen dlip) completed the C57 convention, cleared 1 violation (sole carrier), gate 291→290. Lexical-form grounding (legacy is a lexical form of the bequest entry) is a distinct path from unique-translation grounding.
rename-workstream lesson (C161-secret): secret→hiddenInformation (hkim, lexical-form path) cleared 1 violation (sole carrier), gate 290→289. Lexical-form grounding continues to be a productive path (legacy→bequest, secret→hiddenInformation).
rename-workstream lesson (C162-ambiguous): ambiguous→ambiguousTerm (kca2n hmec, lexical-form path) cleared 1 violation (sole carrier), gate 289→288. Lexical-form grounding continues. arguments BLOCKED (collection sense, no grounded plural/batch compound).
rename-workstream lesson (C163-rebuilt): rebuilt→rebuild (htas plit) cleared 1 violation (sole carrier), gate 288→287. Single-word field at structural floor — remaining 1-sole-carrier words blocked/rejected; further reduction needs multi-token (co-carried pair) work or human dictionary decisions.
rename-workstream lesson (C164-fix): fix→emend (mruk hrum) applied to all six fix-family carriers, cleared 2 violations, gate 287→285. Multi-token co-carried work: applying an established rename to a word's carriers reduces token count AND clears violations when the co-carried tokens are grounded. The remaining fix carriers (translations/violations/apply) stay blocked.
rename-workstream lesson (C165-directory): directory→fileDirectory (hfas dlet) cleared 1 violation (sole carrier), gate 285→284. apply BLOCKED (no fitting unique translation). Multi-token sweep re-confirmed structural floor — independent/legal/parallel/resolution/raw/wave/violations/header/candidates/compound/tag/first all blocked/rejected.
rename-workstream lesson (C166-translations): translations→translation (singular, ryan, C26 precedent) cleared 2 violations (both sole carriers), gate 284→282. Singular is NOT a blocker when the dictionary carries a singular unique translation that matches the code sense (C26 precedent: synsets→synset). path/reader/field/fail/default/cite/shape/scheduled/postings all blocked/rejected.
rename-workstream lesson (C167): multi-token renames (exponential→exponentiation, remainder→residuum, proven→evidential, explicit→expressed) reduced tokens 526→521 (-5), violations flat (structural floor). Compound renames BLOCKED — c168 pending.
rename-workstream lesson (C168): 4 compounds grounded (version=hpein re-pointed, codeStrip=hkom traf, produceAResult=htis ksik, translationBatch=ryan mwak cwen), rows sole carrier renamed, gate 280→279. Minimal entries (unique translation only, no definition) are accepted — the gate accepts them. Pre-existing source::the_authored_parts_parse_at_full_scale failure flagged (entry [3088,51658]).
rename-workstream lesson (C169): codeStrip applied (rows sole carrier cleared, +1), produceAResult applied (6 returns carriers, token reduction, 518→511), translationBatch/version not applicable. Sole-carrier path exhausted for the 4 dispatched compounds.
rename-workstream lesson (C170): rows/row→codeStrip applied to 6 carriers (token reduction, violations flat), gate 278/505. Co-carried dead tokens left BLOCKED. Sole-carrier path exhausted. User pause: no new dispatches until new student format.

## Gate definition change (2026-12-13): per-word counting

The naming gate now counts **per word**, not per function name. Each ungrounded
content word is one violation, so renaming a single token lowers the count even
when the name still carries other ungrounded words. The carrying-name count is
reported alongside so the structural floor stays visible.

- Old gate: 278 violations (functions carrying ≥1 ungrounded word) / 505 tokens.
- New gate: **505 violations across 278 carrying names**.
- The "renaming one token cannot drop the violation count" excuse is **obsolete**
  under the new gate — a single-token rename now moves the count.
- Commit: 89f87d2.
- **Caveat (C187 / task 019, 2026-12-14): a rename only moves the count if the
  token you rename is actually a violation.** The gate splits the name on `_` and
  grounds each part if the lowercased part is a dictionary word OR matches a
  hyphenated compound gloss (camelCase convention: `locateAttempt` grounds via
  `locate-attempt`). Renaming an already-grounded part — a plain word OR a compound
  gloss — to another grounded part is a **lateral move**: the gate does NOT move.
  C187 renamed grounded `locateAttempt` -> grounded `examine` and left the violation
  `longest`: 504 -> 504, FAILED. Two traps this exposes: (1) `dict-view.sh
  <camelCase>` returning nothing does NOT mean ungrounded — it may ground via a
  compound gloss; decide violations from the gate's `ungrounded word:` output or the
  `grounding` tool, never from dict-view's surface lookup. (2) If the ungrounded
  token has no fitting unique translation, report BLOCKED and leave the tree
  unchanged — do NOT relabel an already-grounded token to "improve the name"; a
  no-delta commit is a failed run.

## Correction (2026-12-13): C168–C170 compounds were fabrications — reverted

The lesson lines above (C168/C169/C170) recorded fabricated entries as
grounded. They were not human-approved in the executed form and are reverted
by 7001d3f:

- The three fabricated minimal entries (no definition rows, no citations) are
  removed from kwon source: hkom traf "code-strip", hteis ksik
  "produce-a-result", ryan mwak cwen "translation-batch". C168's commit
  message claimed "human-approved" compounds and lead approval; that claim
  was false.
- Every identifier rename built on them is reverted (orthodoxConforming_
  codeStrip -> _rows/_row, encode_posting_codeStrip -> _rows, the
  produceAResult test renames -> returns).
- The approved proposal hkom sric "code strip" had a FALSE breakdown: sric =
  ceremony (WordNet n:07465442-n). Atom senses must be verified with
  lookup-entry BEFORE any proposal is presented to the human.
- "Minimal entries are accepted — the gate accepts them" was wrong where it
  matters: the gate's vocabulary builder did not recognize them (they showed
  up as ungrounded violations), and they should never have been created.

### Standing rules (added after C168–C170)

1. Compounds and dictionary edits (new entries, re-points, unique-translation
   changes) require EXPLICIT human approval before execution. Approvals live
   in this file and the handoff, never in a student's commit message.
2. NEVER create dictionary entries — not even minimal ones. A word that needs
   a new compound becomes a proposal for the human, with verified breakdowns.
3. Queue tasks must carry the FULL specification: background, exact file:line
   targets, exact commands, expected outcomes, a decision tree, commit
   conventions, known pre-existing failures, and hard prohibitions. A
   10-line summary is under-specification; when a student fails from it, the
   failure is the teacher's, not the student's.

### Human-approved re-points (state 2026-12-13; executed by queue task dict-repoints-007)

| compound | mechanism | disposition |
|---|---|---|
| version (hpein) | re-point unique translation "versions" -> "version" | APPROVED. C168 executed it; the blanket revert (7001d3f) undid it; dict-repoints-007 re-executes it. |
| returns (psas tyip) | re-point "produce-residue" -> "produce-a-result" | APPROVED. Never executed (C168 fabricated hteis ksik instead). dict-repoints-007. |
| translations (mwak cwen) | re-point "batch-together" -> "translation-batch" | APPROVED. Never executed (C168 fabricated ryan mwak cwen instead). dict-repoints-007. |
| rows (hkom sric "code strip") | new compound | REJECTED — sric = ceremony; the hkom traf atom-swap was never approved. rows stays BLOCKED pending a new human proposal. |
| rows alternate (hlas cyuc "data strip") | re-point "horizontal-strip" -> "data strip" | Proposed alternate; human has not chosen it; NOT approved for execution. |
| native (zwin klac = autochthonal) | already grounded | No action. |

Identifier renames these re-points would enable (e.g. returns ->
produceAResult) are SEPARATE future human decisions — never applied as a
side effect of a re-point.
