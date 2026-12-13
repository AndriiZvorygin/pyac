# Vocabulary proposal — `pack` (data-pack sense: a bundle of encoded data)

*Student research: vocab-pack-c129, 2026-12-12. Two-tier evidence rule in
`task-file-vocab.md`. Templates: C127 `layout.md` (measure grounding first;
compound-surface search; stale-survey correction), C128 `failure.md` (compound-
only grounding; compound searches can be empty — run both), C123 `wave.md`, and
the C124/C125 GAP precedents (GAP is a success; record do-not-re-chase evidence
+ published grounding as data).*

## English surface

**pack** — the data-pack sense: **a bundle of encoded data** (the VLIW pack
format: a sequence of codelets encoded into a byte-level executable projection).
It is the last un-researched blocked token in `return_layout_failure_pack_hex`
(C127 measured layout, C128 measured failure; `return` is grounded; `hex` is
grounded via `hse2m`/"hexadecimal", bare "hex" does not), and a standing-blocked
word with 7 sole carriers — concept #7 in the duty-file queue.

## Goal definition (from real code sites)

- `return_layout_failure_pack_hex`
  (`.../probes/codelets/scheduler.rs:332`): builds the scheduler probe's codelet
  sequence, duplicates/removes the terminal return sentence, then
  `encode_pack(&codelets)` → `pack_bytes`, `decode_pack(&pack_bytes)` → `pack`,
  runs `implement_scheduled_probe`, returns the pack bytes as hex. **The `pack`
  here is the encoded byte projection of the codelet sequence — the VLIW
  instruction pack format.**
- `PyacPack` (`lib.rs:66`): `{ version, word_bits, words_per_codelet,
  codelet_bytes, codelets: Vec<[u16; 16]>, bytes: Vec<u8> }` — a bundle of
  codelets. `encode_pack` (`lib.rs:292`) writes a 32-byte header + fixed-width
  codelet rows; `decode_pack` (`lib.rs:314`) reads bytes back.
- Design spec `pyac-vliw-database.md:29-30`: *"the `.pyac` pack carries exact
  legacy VLIW words … **the pack is the executable byte projection**."* The ISA
  `27-pyash-vliw-isa.md` uses `pack` authoritatively ("pack load" :305, "the
  canonical `.pyac` pack" :636, "A pack's payload length" :581).

**Goal definition:** *a bundle of encoded data — a sequence of codelets (VLIW
instructions) encoded into a byte-level executable format (header + fixed-width
codelet rows), the executable byte projection of a codelet corpus.* The
data-bundle/encoded-collection sense — **not** a physical container/bundle/group,
**not** the act of packing, **not** a general "grouping of similar things".

## Code sites (measured)

Gate re-run 2026-12-12 (`cargo test --release -q --test naming_gate --
--ignored`): checked 856 function names, 315 violations, 632 ungrounded word
tokens — matches the task file's counts. **9 gate-checked identifiers carry the
`pack` token; 7 are sole carriers** (pack is the only ungrounded token), matching
the survey's "7 sole carriers". These are the "9 byte/value/hex packers" B8
skipped (`word-definitions.md`):

| # | Site | Identifier | Ungrounded tokens (gate) |
|---|---|---|---|
| 1 | `pyac_projection_bench/authentication.rs:24` | `authenticate_pack` | pack (sole) |
| 2 | `dictionary/data_arrangement_format.rs:264` | `pack_words` | pack (sole) |
| 3 | `dictionary/data_arrangement_format.rs:341` | `pack_sentence_words` | pack (sole) |
| 4 | `dictionary/lookup_index/understandable_hearing_sub.rs:20` | `decode_index_pack` | pack (sole) |
| 5 | `dictionary/lookup_index/convert_to_new_faith.rs:16` | `encode_index_pack` | pack (sole) |
| 6 | `lib.rs:292` | `encode_pack` | pack (sole) |
| 7 | `lib.rs:314` | `decode_pack` | pack (sole) |
| 8 | `probes/codelets/scheduler.rs:332` | `return_layout_failure_pack_hex` | layout, failure, pack, hex |
| 9 | `visual_aspect.rs:68` | `decode_pack_view` | pack, view |

**Companion-token grounding (measured — C124/C125 multi-token lesson):**
`return` is the **only** grounded token in `return_layout_failure_pack_hex` (via
`fi`, unique "return"). `layout`, `failure`, `pack`, `hex` are all un-grounded;
so are `packs`, the identifier forms, `layout-failure`/`layoutFailure`, and every
pack-family compound (below). A vocabulary-only fix for `pack` alone would **not**
clear `return_layout_failure_pack_hex` (it fails on four tokens). But the 7 sole
carriers carry `pack` as their only dead token, so `pack` is high-leverage **if**
it could be grounded — it cannot, because the concept is missing (Verdict). Hence
C71 stands BLOCKED.

## Dictionary search

Commands run (release binary; volume `kwon/reference.pyac`, 75,731,104 bytes;
concept-word set: 64,515 unique translations). Search `text` renders keys with a
leading `su` (C123); the authored glyph spellings below are authoritative.

1. **Measure grounding FIRST:** `grounding kwon pack packs layout failure return
   hex return-layout-failure-pack-hex returnLayoutFailurePackHex layout-failure
   layoutFailure` → only `return` grounded (1/10). `grounding kwon data-pack
   dataPack code-pack codePack instruction-pack instructionPack vliw-pack
   vliwPack byte-pack bytePack pack-format packFormat pack-data packData cluster
   clusters hex-pack hexPack word-pack wordPack` → **all un-grounded except
   `cluster`** (via `ksus`); `clusters` un-grounded.

2. `search-dictionaryEntry kwon/reference.pyac en "pack"` → **17 matches**;
   `lookup-entry` run on each key. **All 17 are physical/container/animal/group/
   verb senses; none carries a data-bundle/encoded-collection sense, and none has
   "pack" as a bare unique translation** (each carries "pack" only as a plain
   form, with a compound unique):

   | Key | Unique | Definition (abridged) | Glyph |
   |---|---|---|---|
   | `krim hpek` | face-pack | "a cream that cleanses and tones the skin" | `kr.pya:5525` |
   | `clik hpek` | hunting-pack | "a group of hunting animals" | `cl.pya:5534` |
   | `hpek` | cigarette-pack | "a convenient package or parcel (as of cigarettes or film)" | `hp.pya:8873` |
   | `hpek kwan` | packable-property | "have the property of being packable or compacting easily" | `hp.pya:8921` |
   | `hxap` | backpack | "a bag carried by a strap on your back or shoulder" | `hx.pya:1125` |
   | `ksi7p hpek` | therapeutic-wrap-sheet | "a sheet or blanket to wrap around the body" | (decl. not matched) |
   | `hdin hpek` | gerrymandered-committee | "set up a committee to influence the outcome" | `hd.pya:5756` |
   | `hton hpek` | fill-to-capacity | "fill to capacity" | `ht.pya:11631` |
   | `hdis hlut` | criminal-gang | "an association of criminals" | `hd.pya:6035` |
   | `cyas tlak` | possession-with-oneself | "have with oneself" | `cy.pya:2047` |
   | `cyas hpek` | back-bundle | "a bundle (especially one carried on the back)" | `cy.pya:1869` |
   | `nyet hpek` | compressed-wad | "compress into a wad" | `ny.pya:3822` |
   | `hret hpek` | tamp-down | "press down tightly" | `hr.pya:5618` |
   | `cri7t` | (clique) | "an exclusive circle of people with a common purpose" | (decl. not matched) |
   | `hgic` | (crowd/battalion) | "overfilled or compacted; a crowded theater; a large number" | `hg.pya:4605` |
   | `blac hcic` | load-down | "load with a pack" | `bl.pya:120` |
   | `hnuc hpek` | complete-collection | "a complete collection of similar things" | `hn.pya:6898` |

   This confirms C127's record ("17 entries, all physical senses") against the
   current dictionary. The nearest noun senses — `cyas hpek` (back-bundle, SUMO
   Container) and `hnuc hpek` (complete-collection, SUMO Collection) — are
   physical-bundle / general-collection, **not** encoded data, and ground only
   their own compounds.

3. **Compound-surface searches (C127/C128 lesson — run both; these can be
   empty):** all **0 matches** — data-pack, code-pack, instruction-pack,
   vliw-pack, byte-pack, pack-format, hex-pack, word-pack, codelet-pack,
   sentence-pack, program-pack, instruction-bundle, code-bundle. No
   data/instruction/byte "pack" compound exists in the volume.

4. **Semantic-field breadth searches (C126 lesson):** bundle (5), collection (2),
   package (3), cluster (1), grouping (2), batch (3), wad (5), packet (3),
   payload (2), assortment (1), array (6), set (26), compaction (1), encode (1),
   encoding (1), archive (1), container (1), image (10), block (19), dump (7),
   byte (2), code (3), instruction (2), frame (10), executable (1), projection
   (7), serialise (1), codelet (0), encoded (0), serialization (0). **No entry
   carries a data-bundle/encoded-collection sense.** Nearest CS-adjacent senses,
   each a different concept (none grounds "pack"):
   - `pxak myoc` (computer-message-packet, grounded): "(computer science) a
     message or message fragment" — a **transmission unit**, not a bundle.
   - `kfon` (encode, grounded): "the activity of converting data or information
     into code" — the **act** of encoding, not the bundle.
   - `hkup mwak` (computer-storage-dump, grounded): "a copy of the contents of a
     computer storage device" — a **dump/copy**, not a bundle.
   - `ksus` (cluster, grounded): "a grouping of a number of similar things" — a
     **general grouping** (B8's codelet-group path); not "encoded data".
   - `bret` (byte): "a sequence of 8 bits … a single unit of information" — a
     unit, not a bundle. `hven` (container), `gva2t` (archive): physical/
     depository senses.

**Old-survey note (`needed-vocabulary.md` A7):** the survey said pack was
"standing-blocked, would-clear=0; 7 sole carriers". Verified: the **7 sole
carriers are confirmed**. The concept is genuinely missing, so `pack` cannot be
grounded and no violation clears today — C71-BLOCKED ("a real vocabulary gap
finding, not a miss", `teacher-handoff.md`) stands.

## Prior pack decisions (handoff records)

- **B8 (2026-12-09, `6c51ba5`):** renamed pack→cluster in 14 funcs/19 files,
  grounding the **codelet-group** sense as `cluster` (`ksus`); "9 byte/value/hex
  packers skipped" — the 9 carriers measured above. (`word-definitions.md`.)
- **C7 / C35 / C38 / C57 / C63:** re-rejected pack after family sweeps (only
  face/hunting/cigarette/back-pack, therapeutic-wrap-sheet — a subset of the 17
  here); "the only computing-adjacent sense is *format* (`hfam hsuf`), a different
  word".
- **C71 BLOCKED:** "7 sole carriers, ~25 family sweeps confirmed all candidates
  physical/specific; logged as a legitimate finding (task-file update `c81093f`)".
- **Open question (`word-definitions.md`):** does the dictionary need a compound
  for "a bundle of codelets packaged for execution" (`PyacPack`)? B8's `cluster`
  covers the codelet-group sense; the residual gap is the byte/value packer sense
  — a human decision. **This research confirms the residual gap.**

## Gate question: does anything ground the bare token `pack`?

**No — measured.** The gate builds its concept-word set from unique translations
only and matches each `_`-split token against a complete unique translation (or
its hyphen-removed CamelCase gloss). `pack` and `packs` are un-grounded; every
pack-family compound (data-pack, code-pack, instruction-pack, vliw-pack,
byte-pack, pack-format, hex-pack, word-pack, …) is un-grounded. None of the 17
pack-surface entries has "pack" as a unique translation. The only grounded
grouping word is `cluster` (`ksus`), which grounds "cluster", not "pack". So the
data-pack concept has **no** grounded form, bare or compound — a genuine gap, not
a compound-only-grounded case like C123/C126/C127/C128.

## External grounding (recorded as DATA, not a proposal)

Not required for a GAP verdict (only for a NEW compound/sense). Recorded for a
future human decision, per the C124/C125 "published grounding as data" precedent:
the CS concept the repo's pack format implements is attested in Wikipedia's *Very
long instruction word* article — *"the compiler **bundles** operations intended to
execute simultaneously **into a single, wide instruction word** dispatched to
execution units as one unit"*; and (on Xtensa FLIX) *"by **packing** multiple
operations into a wide 32- or 64-bit instruction word"*
(en.wikipedia.org/wiki/Very_long_instruction_word). **No Pyac spelling is
proposed** (rule 4); the repo's ISA + `pyac-vliw-database.md` are the
authoritative in-repo grounding that the concept is real and load-bearing.

## Metaphor analysis

The 17 pack senses are physical (container/bundle/animal/group) or verbal
(fill/press/load/tamp). A physical-to-digital metaphor would require an entry
whose unique translation is "pack" AND whose sense maps to encoded data. Neither
holds, so the physical senses are not a usable metaphor route, and the CS sense
is absent from the volume (attested externally, above).

## Candidate compounds

**None — the new-compound path was considered and rejected.**

- Rule 4: never invent Pyac spellings or compounds — a human decision. No
  verified Pyac roots exist for a *noun* "data-pack"/"instruction-pack" compound,
  so the full-verification path could not be executed honestly. Do not propose new
  compounds lightly; the honest verdict is GAP with recorded evidence.
- Even a hypothetical new compound (unique "data-pack") would ground
  `data-pack`/`dataPack`, **not** the bare token `pack` — so it would not clear
  `return_layout_failure_pack_hex` nor the 7 sole carriers that need bare `pack`.
- B8's grounded `cluster` (`ksus`) already gives the rename loop a path for the
  codelet-group sense; the residual byte/value-packers are the human decision
  recorded in `word-definitions.md`.

## Rejected alternatives

- **All 17 pack-surface entries** (table): physical container/animal/group/verb
  senses; none is encoded data; none grounds bare "pack". Nearest noun senses
  `cyas hpek` (back-bundle) and `hnuc hpek` (complete-collection) do not fit.
- **CS-adjacent senses** (Dictionary search §4): `pxak myoc` (computer-message-
  packet), `kfon` (encode), `hkup mwak` (computer-storage-dump), `ksus` (cluster,
  B8's path), `bret` (byte), `hven` (container), `gva2t` (archive) — each a
  different concept, none grounds "pack".
- **Grounding bare "pack" alone**: not possible (no entry carries it), and would
  not clear `return_layout_failure_pack_hex` anyway (also fails on layout,
  failure, hex — measured).

## Verdict

**GAP.**

1. **The concept is genuinely missing.** No entry carries the data-pack sense (a
   bundle of encoded data / the VLIW pack format). All 17 pack-surface entries are
   physical/container/animal/group/verb senses; 13 compound-surface and ~30
   breadth searches found no data-bundle/encoded-collection sense; the nearest
   CS-adjacent senses are each a different concept. Confirms C127's record and
   C71-BLOCKED against the current dictionary.
2. **Gate question answered (measured).** `pack`/`packs` and every pack-family
   compound are un-grounded; no entry has "pack" as a unique translation. Unlike
   C123/C126/C127/C128 (concept existed under a compound form), here the concept
   has **no** grounded form at all — a true vocabulary gap.
3. **Do not re-chase.** No new "pack" entry, bare-pack sense, or metaphor search
   is needed. The 7 sole carriers (`authenticate_pack`, `pack_words`,
   `pack_sentence_words`, `decode_index_pack`, `encode_index_pack`, `encode_pack`,
   `decode_pack`) + 2 co-carriers (`return_layout_failure_pack_hex`,
   `decode_pack_view`) are the standing-blocked set. Only a future human decision
   (new entry/compound, or route through `cluster`/packer-family words) clears
   them; recorded here, not chased.
4. **Not PROPOSABLE / ALREADY-EXISTS / UNRESOLVED.** No compound proposed (rule 4;
   no verified roots; a compound would not clear the bare token anyway). Concept
   confirmed missing (GAP, not ALREADY-EXISTS); research resolved to a definite
   missing-concept finding (GAP, not UNRESOLVED). Published CS grounding
   (Wikipedia VLIW) recorded as data.
5. **Companion tokens (rename loop).** `return_layout_failure_pack_hex` fails on
   layout+failure+pack+hex (`return` the only grounded token, via `fi`). layout
   C127 ALREADY-EXISTS (`dataArrangementFormat`), failure C128 ALREADY-EXISTS
   (`failedEvent`), hex grounded via `hse2m`, pack is this GAP — a vocabulary-only
   fix for any single token clears nothing; the rename is a human decision.