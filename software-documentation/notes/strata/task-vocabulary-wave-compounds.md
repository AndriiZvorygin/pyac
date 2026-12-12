# Task — vocabulary compound creation: `hzat hzak` (tide-shake) and `hzat hfat` (tide-sent)

You are a **vocabulary student**. Your job is dictionary work: create two
logical compounds in the Pyac vocabulary per a direct human instruction, with
evidence, and prove the dictionary still round-trips byte-for-byte. You do NOT
touch Rust identifiers, the naming gate, or the rename loop. This is glyph-source
+ volume work only.

## The human instruction (verbatim, 2026-12-12)

> "for the waves I think we need a vocab student to make a logical compound for:
> `byah text "en" ob text "shaken into waves or undulations as by wind" index
> num 2 be definition ya` — which is currently part of `hzat hqan`. Maybe we can
> set that definition to `hzat hzak` (tide shake).
>
> And dispatch is a type of send, so wave dispatch could be `hzat hfat` (tide
> sent). but yeah we would need to find a definition in the wiktionary for it"

## Verified starting data (teacher, 2026-12-12 — re-verify before editing)

- `hzat` — tide/wave-family atom, declared `hz.pya:2313`
  (`hzat na tlat kwon ksuh`). It heads a compound family: `hzat clen`,
  `hzat fran`, `hzat hcic`, `hzat hnos`, `hzat hqan`, `hzat hrun`, …
- `hzat hqan` — declared `hz.pya:2348`. Unique translation **aegir**
  (`hz.pya:2383`). Carries three definitions:
  - `hz.pya:2390` "a high wave (often dangerous) caused by tidal flow …" (`ka do tyin`)
  - `hz.pya:2391` **"shaken into waves or undulations as by wind."** (`ka do ksas`) ← the definition the human wants on `hzat hzak`
  - `hz.pya:2392` "set waves in." (`ka do hfak`)
  - WordNet senses n:07418520-n, s:00088842-s, v:00039201-v; SUMO Motion /
    ShapeChange / TidalBore.
- `hzak` and `hfat` are **existing vocabulary words** used as compound
  components (e.g. `blut hzak`, `briit hzak`, `clot hfat`, `croc hfat`,
  `cyak hfat`). They are not standalone atom declarations you need to create —
  confirm their existing senses with the dictionary tooling before use.
- Human glosses: `hzak` ≈ **shake**, `hfat` ≈ **send** (so `hzat hzak` =
  tide-shake = waves; `hzat hfat` = tide-sent = wave dispatch).

## What to do

1. **Re-verify** the starting data with the dictionary tooling (do not trust
   this file blindly):
   - `cargo run --release --bin pyac-dictionary -- lookup-entry kwon/reference.pyac "hzat"`
   - `… lookup-entry kwon/reference.pyac "hzat hqan"`
   - `… search-dictionaryEntry kwon/reference.pyac en "shake"` and `"send"` to
     confirm what `hzak`/`hfat` carry.
   - Read `kwon/hz.pya` around lines 2313–2400 for the `hzat` family.
2. **Create `hzat hzak`** (tide-shake) as a new compound entry carrying the
   definition *"shaken into waves or undulations as by wind."* Give it the
   appropriate Wiktionary/WordNet citation(s) for that sense. Follow the
   glyph-record conventions of the existing `hzat` family compounds exactly
   (declaration `hzat hzak na tlat kwon ksuh`, then `byah … ka ryan / ka nwuk
   ryan / … pwoh pcat nyif` records). Decide the unique translation carefully —
   atoms carry the general sense, compounds carry the specific one (AGENTS.md:
   "Do not give an atom a compound-specific unique translation"; the `citations`
   gate enforces this). The unique translation should be the specific wave sense,
   NOT "wave" if that collides with an existing entry.
3. **Create `hzat hfat`** (tide-sent) for the wave-dispatch concept. The human
   said: "we would need to find a definition in the wiktionary for it." Search
   Wiktionary/WordNet for a definition that grounds "wave dispatch" / "tide sent"
   (candidates: a sense of *dispatch*, *tide*, or a tidal-dispatch compound).
   Cite it with the proper `series-link` + `be definition ya` records. If you
   cannot find a defensible citation, **report BLOCKED for this half** rather
   than inventing a definition — never invent vocabulary or citations.
4. **Additive by default.** Do NOT remove the "shaken into waves" definition
   from `hzat hqan` unless the human explicitly confirms the move. The human's
   phrasing ("set that definition to hzat hzak") is ambiguous between *move* and
   *copy*; default to **copy** (hzat hzak gains the definition; hzat hqan keeps
   it) and flag the move-vs-copy question in your report. Removing a definition
   from an existing entry is a destructive edit that needs human sign-off.
5. **Compile + gate.** After editing the glyph source:
   - `cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon /tmp/v.pyac`
   - `cargo run --release --bin pyac-dictionary -- verify /tmp/v.pyac`
   - Run the byte-identity gates:
     `PYAC_REFERENCE_VOLUME=kwon/reference.pyac cargo test --release --test dictionary_gates`
     Both round trips (source→volume and volume→source→volume) must be
     byte-identical. **Never relax a byte-identity gate.** If either fails, your
     glyph edit is wrong — fix the source, not the gate.
   - Confirm the new entries resolve: `lookup-entry` on `hzat hzak` and
     `hzat hfat`; `search-dictionaryEntry en "wave"` should now surface them.
6. **Commit** on `dev-vocab` with the DeepSeek trailer
   (`Co-authored-by: qwen4-35b-a3b-ud-iq4-xs` + `harness: deepseek`; the
   `prepare-commit-msg` hook appends `tokens-used:`). Stage ONLY the glyph files
   you edited (`kwon/hz.pya` and any others you touched) — never `kwon/`
   wholesale, never the volume unless the gates require republishing it. Do not
   add `Signed-off-by` or `teacher-tokens` (the teacher adds those at sign-off).

## Hard rules

- **Never invent vocabulary, definitions, or citations.** Every definition and
  source link must trace to a real Wiktionary/WordNet/SUMO entry. If the evidence
  is not there, report BLOCKED.
- **Never relax a byte-identity gate** (AGENTS.md). A failing round trip is a
  defect in your edit, not the gate.
- **Atoms vs compounds**: `hzat` is the atom; `hzak`/`hfat` are existing words.
  Your compounds must not narrow an atom's general sense or collide with an
  existing unique translation. Check `search-dictionaryEntry` for collisions
  before choosing the unique translation.
- **Do not touch** `pyac`, `byah`, or the `language`/`lang` entries — a separate
  human decision is pending on those.
- **Do not touch** Rust identifiers, the naming gate, or rename-loop files.
- Keep `kwon/hz.pya` parseable; the glyph tree is grouped by identifier prefix
  (`hz*.pya`), so `hzat hzak`/`hzat hfat` belong in `kwon/hz.pya`.
- Run `scripts/agent-audit.sh` if you add or grow files (16 KB limit).

## Report format (final message)

- **CHOICE / DOES**: the two compounds created (or BLOCKED for one/both), the
  unique translations chosen, and the definitions + citations attached.
- **DEF**: the dictionary evidence relied on (lookup/search output, glyph lines).
- **MOVE-vs-COPY**: state whether you copied or moved the "shaken into waves"
  definition, and flag the human question if you defaulted to copy.
- **GATES**: compile/verify results, byte-identity gate results, lookup
  confirmation of the new entries.
- **Commit**: hash + trailers.
- **Open questions** for the human (e.g. the move-vs-copy decision, any
  citation you were unsure about).