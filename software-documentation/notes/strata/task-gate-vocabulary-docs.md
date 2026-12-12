# Task: author the gate-safe vocabulary map

*Canonical duty file for the "gate-safe vocabulary" documentation student.*

You are the student. Repo: `/home/htaf/pyac/pyac`.

## The goal

Future coders — human and agent — will reflexively reach for the words their
pretraining taught them: `compile`, `decode`, `parse`, `render`, `validate`,
`build`, `write`, `find`, `execute`, `format`. Many of those words are NOT
grounded in this repo's dictionary, so using them in a function/variable name
raises the naming gate (`cargo test --release --test naming_gate -- --ignored`).

Your job is to write ONE reference document that maps reflex terms to the
grounded names this repo actually uses, so future code lands gate-clean the
first time.

## Where the document goes

`skills/pyac-vocabulary/gate-safe-names.md` (skills/ is plain Markdown, works
under any harness). Add a one-line pointer to it from
`skills/pyac-vocabulary/SKILL.md` so future agents find it. Keep every file
under 16 KB.

## Document structure

1. **How the gate judges a name** (short — 5-8 lines). Underscore separates
   words; a hyphenated unique translation becomes ONE camelCase part; every
   `_`-separated part must be a complete unique translation of a dictionary
   entry; compound components must be root words, never grammar words (grammar
   entries carry an explicit `(grammar)` prefix in their definition). Point at
   `crates/pyac/tests/naming_gate.rs` and the `grounding` CLI as the gate's own
   criterion.

2. **The hot list** — the core of the document. A table, one row per term:

   | Reflex term | Use instead (identifier form) | Pyac key | Unique translation | Example in repo |

   Source the rows from the run records — every completed rename run in
   `software-documentation/notes/strata/records/auto-rename.tsv` documents
   word → key → unique translation (C20-C76), and `software-documentation/notes/strata/rename-decisions.md`
   plus git log carry more. Also grep the tree's doc comments for existing Pyac
   citations (the `**word**, Pyac key ...` pattern) — those are mappings the
   code itself already endorses. Known examples to include (verify each against
   the dictionary before writing it, do not trust this list blindly):

   - plan → `planMaking` (`hrom syet`, plan-making)
   - root → `rootWord` (`hbis hrif`, root-word) / `etymon` (`tlat hbis`)
   - canonical → `orthodoxConforming` (`hrif hwaf`)
   - string → `linearSequence` (`hkom jrac`)
   - lemma → `subjectHeading` (`hti7c hnim`)
   - usage → `instructionalMessage` (`drut nyac`)
   - forms → `wordForm` (`tlat hfam`)
   - file → `computerFile` (`kyut hfas`) / `computerFileName` (`vlam`)
   - shard → `separatePart` (`drec pfun`)
   - profile → `metadata` (`hze2t`)
   - build → `abstractBuilder` (`tlip plit`)
   - write (record data) → `computerDataRecord` (`pwic dzan`)
   - offset → `computerAddress` (`kyut hdiis`)
   - frame → `framedEnclosure` (`blit tram`)
   - invert → `additiveInverse` (`qrat hcen`)
   - find → `locateAttempt` (`tsoc fret`)
   - compile (from existing material) → `existingMaterialCompilation` (`kcot hk6n`)
   - sequence → `linearSequence` precedent (`hkom jrac`)
   - volume → `dictionary` (`kwon` carries the unique translation; NOT `tcas pyap` — that is
     localisation, C44)
   - legacy/bequest → `bequest` (`hlen dlip`; NOT `hyif hwus` — that is front-matter, C41)

   One row may offer multiple senses (C38 lesson): one token can ground to
   different translations in different contexts — show both with their senses.

3. **Blocked terms** — words with NO grounding found after thorough sweeps.
   Future coders should not build function names on these; pick a different
   concept word instead. From the run records: `pack` (C71 BLOCKED — every
   candidate is a physical/container sense), `pyac` (proper name, no entry),
   `u16`/`u32`/`f32`/`f64`/`float64`/`uint32` (Rust type names), `mood` (only
   specific-mood entries), `cite` (multi-sense mess), plus any others the
   records document. For each, one line on WHY it is blocked.

4. **How to find the right name for a NEW concept** (the discovery workflow,
   ~10 lines): `scripts/dict-view.sh <word>` first; read DEFINITIONS not
   surfaces; when the literal view is dead, sweep glosses/families
   (`pyac-dictionary search-dictionaryEntry`); check whether the affected
   module's doc comments already cite a Pyac key (citation alignment); check
   whether the codebase already has a gate-passing identifier for the concept
   (completing an existing convention beats coining); verify with the `grounding`
   CLI (a gloss hit is NOT grounding); never re-point an entry or invent
   vocabulary — that is a human decision.

5. **Maintenance** — two lines: when a rename run grounds a new word, append a
   row to the hot list; the TSV in records/ is the source of truth.

## Rules

- Verify EVERY mapping against the dictionary (`lookup-entry` with the Pyac
  spelling, or grep the glyph source) before writing it into the document. A
  wrong row is worse than no row.
- Records can cite stale keys (e.g. `su djes`, `su kyoc rwun`, `su hwus tlat`
  were declared without the `su` prefix in the current glyph source) — always
  `lookup-entry` the key from the record, don't trust it.
- Blocked verdicts are point-in-time: C15's six blocked words are all grounded
  now. Only carry words with standing evidence into the blocked list.
- Markdown only. Do NOT touch any `.rs` file, `kwon/*.pya`, or the volume.
- Do NOT touch the four files with uncommitted work in the tree
  (`pyac_agent.rs`, `enforce_naming.rs`, `musical_inversion.rs`,
  `sentence_encode.rs`) — another student's commit is pending on them.
- Stage only your new/edited Markdown files. Never `git add -A`.
- Commit trailers: `Co-authored-by: qwen4-35b-a3b-ud-iq4-xs` +
  `harness: deepseek`. Do NOT write Signed-off-by or teacher-tokens.
- Leave `scripts/strata-rename-loop.sh` and `scripts/dict-view.sh` alone.

## Report

Send the lead agent: the document path, the number of hot-list rows (and how
many were verified vs carried from records), the blocked list, and anything
surprising.