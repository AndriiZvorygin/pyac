# Vocabulary proposal — `atomic` (computing sense: all-or-nothing)

*Student research: vocab-atomic-c124, 2026-12-12. Follows the two-tier evidence
rule in `task-file-vocab.md` (commit 07bc245). Methodological template: C123's
`wave.md` (measure grounding first, eyeball existing senses, check-existing-before
-researching, never invent Pyac spellings).*

## English surface

**atomic** — the computing sense: all-or-nothing, an operation that either fully
happens or does not happen at all. Blocks the identifiers `atomic_write` and
`write_atomic`.

## Goal definition (from real code sites)

The code needs the crash-safe / all-or-nothing file-write sense:

- `atomic_write` (`crates/pyac/src/bin/pyac-dictionary.rs:117`, and the identical
  `crates/pyac/src/bin/pyac_curation.rs:1136`): writes bytes to a temporary file
  beside the target, `sync_all()`s it, then `fs::rename`s it over the target; on
  any error it removes the temp. Because `rename` is atomic on POSIX filesystems,
  the target path always holds either the complete old contents or the complete
  new contents — never a partial or corrupt intermediate. If the write fails
  partway, the original file is left untouched.
- `write_atomic`
  (`crates/pyac/src/dictionary/lookup_index/purpose_built_path.rs:102`): the same
  temp + write + `sync_all` + rename pattern, used to rebuild the sidecar lookup
  index.

**Goal definition:** *write a file such that a concurrent reader observes either
the complete previous contents or the complete new contents, never a partially
written file; if the write fails, the original is left unchanged.* That is the
all-or-nothing / atomicity sense — not the nuclear/chemistry sense of "atomic".

## Code sites (measured)

Gate scan scope — `crates/pyac/src`. Output of
`cargo test --release -q --test naming_gate -- --ignored` (checked 856 names,
315 violations, 632 ungrounded tokens):

| Site | Identifier | Ungrounded tokens (gate output) |
|---|---|---|
| `crates/pyac/src/bin/pyac-dictionary.rs:117` | `atomic_write` | atomic, write |
| `crates/pyac/src/bin/pyac_curation.rs:1136` | `atomic_write` | atomic, write |
| `crates/pyac/src/dictionary/lookup_index/purpose_built_path.rs:102` | `write_atomic` | write, atomic |

Call sites a rename must follow (not separately gate-flagged; the gate checks
function names): ~15 call sites across the dictionary tools —
`verify_translations.rs`, `unique_forms.rs`, `translate_corpus.rs`,
`apply_translations.rs`, `substituted_grammar_unique.rs`,
`fix_unique_translations.rs`, `source.rs`, `fix_grammar_unique.rs`,
`fix_root_words.rs`, `fix_prepositions.rs`, `mark_unique_glosses.rs`,
`pyac_curation.rs`, `purpose_built_path.rs`.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes):

1. **Measure grounding FIRST** (C123 lesson — the gate's own measurement tool):
   `cargo run --release --bin pyac-dictionary -- grounding kwon atomic atomic_write write_atomic atomic-write writeAtomic`
   → all 5 tokens **un-grounded** (0/5 grounded). The old survey's
   "nuclear/chemistry senses only" still holds for grounding: `atomic` is not
   grounded today. Companion token checked too:
   `grounding kwon write writes write-write writeWrite` → all 4 **un-grounded**.

2. `cargo run --release --bin pyac-dictionary -- search-dictionaryEntry kwon/reference.pyac en "atomic"`
   → exactly 3 matches; `lookup-entry` run on each key:

| Key | Unique translation | Definition | "atomic" role | WordNet |
|---|---|---|---|---|
| `kram hbis` | nuclear | (weapons) deriving destructive energy from the release of atomic energy | plain lexical form only | a:00612923-a, v:01135406-v |
| `hdun kram` | strange-particle | of or relating to or comprising atoms | plain lexical form only | a:02895923-a, n:09470955-n |
| `tlut gjat` | atomic-degree | a degree in a continuum of size or quantity / immeasurably small | plain lexical form only | n:05098520-n, r:00498208-r, s:01395023-s |

**None of the 3 carries "atomic" as a unique translation** — every one is a plain
`ryan` translation, which grounds nothing (C123's gate mechanics: the concept-word
set is unique translations only). All 3 senses are physical (nuclear weapons,
atoms/strange particles, order of magnitude). None carries an all-or-nothing /
indivisible sense.

3. Metaphor-route searches (atomic = indivisible / all-or-nothing):
   - `search-dictionaryEntry ... en "indivisible"` → 0 matches.
   - `... en "transaction"` → 0; `... en "all-or-nothing"` → 0;
     `... en "uncuttable"` → 0; `... en "irreducible"` → 0;
     `... en "atomicity"` → 0.
   - `... en "inseparable"` → 1 match: `sra7n`, unique translation "inseparable",
     definition "not capable of being separated; inseparable pieces of rock" — a
     general geological sense, not the CS all-or-nothing sense, and it does not
     ground the token "atomic".

**No entry carries an all-or-nothing / indivisible sense.** The metaphor route has
no dictionary anchor to attach to.

## External grounding

Not required (no NEW compound or sense is proposed — see verdict). Recorded as a
finding because the task file asks to check published CS usage (the metaphor
route): the all-or-nothing sense is well attested in published/encyclopedic CS
usage. Wikipedia's *Linearizability* article (the former title of "Atomicity
(programming)") states: "A common theme when designing linearizable objects is to
provide an **all-or-nothing interface: either an operation succeeds completely, or
it fails and does nothing.** (ACID databases refer to this principle as
atomicity.)" and "This property of occurring instantaneously, or **indivisibly**,
leads to the use of the term *atomic* as an alternative to the longer
'linearizable'." This is the grounding a human would cite if creating a new
sense/entry; recorded here as data, not as a proposal.

## Metaphor analysis

Physical→digital bridge: "atomic" from Greek *atomos* ("uncuttable, indivisible")
→ the CS sense "indivisible / all-or-nothing". Published CS usage attests the
bridge (above). **But the dictionary carries no entry with the physical
"indivisible / uncuttable" sense** (indivisible=0, uncuttable=0, irreducible=0;
the lone "inseparable" entry is geological and does not ground "atomic"), so there
is no existing entry to extend digitally. The metaphor route would require a NEW
sense/entry, not a reuse.

## Candidate compounds

None. No new compound is proposed:

- Rule 4 (human-mandated): never invent Pyac spellings or compounds — that is a
  human decision. A proposal names the CONCEPT and the EVIDENCE; the human chooses
  the word.
- I have no verified Pyac roots for the all-or-nothing concept, so the
  full-verification path ("every component verified individually, citations for the
  new sense") cannot be executed honestly. Proposing a compound without verified
  components would violate the task file's "Do NOT".

## Rejected alternatives

- **The 3 "atomic" entries** (`kram hbis` nuclear, `hdun kram` strange-particle,
  `tlut gjat` atomic-degree): plain lexical forms, physical senses, do not ground
  the token, do not carry all-or-nothing.
- **`sra7n` (inseparable)**: general geological sense ("inseparable pieces of
  rock"), not CS all-or-nothing, does not ground "atomic".
- **transaction / all-or-nothing / uncuttable / irreducible / atomicity**: no
  dictionary entries.
- **Grounding bare "atomic" alone**: would not clear `atomic_write`/`write_atomic`
  anyway — the gate also flags the ungrounded token `write` (measured). A
  vocabulary-only "atomic" addition leaves the identifiers blocked.

## Verdict

**GAP.**

1. **Not ALREADY-EXISTS.** No dictionary entry carries the all-or-nothing /
   indivisible sense. Measured across 8 search surfaces (`atomic`, `indivisible`,
   `transaction`, `all-or-nothing`, `uncuttable`, `irreducible`, `atomicity`,
   `inseparable`); the only hits are the 3 physical "atomic" senses and one
   geological "inseparable", none of which fits or grounds the token.
2. **Not PROPOSABLE.** I cannot name a Pyac word (rule 4 — human decision) and I
   have no verified Pyac roots, so the full-verification path for a new compound
   cannot be executed honestly.
3. **It is a GAP.** The concept is confirmed missing. The grounding command shows
   `atomic` (and every atomic-token variant) un-grounded today. Published CS
   grounding exists (Wikipedia, above) if a human chooses to create a new
   sense/entry — but that is a human vocabulary decision outside this research's
   remit.
4. **Even filling the gap would not clear the identifiers on its own.** The gate
   flags both `atomic` and `write` as ungrounded (measured). A vocabulary-only
   addition of "atomic" would leave `atomic_write`/`write_atomic` still blocked;
   the `write` token (and possibly an identifier rename) must also be addressed.
   That is an identifier-side / human decision, recorded here, not chased.
5. **Do not re-chase.** The concept is confirmed missing; no existing entry fits;
   the metaphor route has no anchor; and the identifiers carry a second ungrounded
   token regardless.
