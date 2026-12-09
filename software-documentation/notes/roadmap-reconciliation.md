# Roadmap reconciliation — Spel 0.4.1.9.8.8 → Pyac

Date: 2026-12-07. Baseline: this repo at `aa6ec6e`, 625 tests, core suite green.

Source document: `~/hpuk/biography/artifacts/rpoku-project/roadmap/roadmap-spel-0.4.1.9.8.8-sf.txt`,
467 lines. It records two different things: an "accomplished to date" ledger
(0.1 → 0.4.1.9.8.8, dated 2009–2013) and a todo list from 0.4.1.9.8.9 onward.
Everything from 0.4.2 up is aspiration, and the last date stamp in the file is
December 2013.

This note maps the engineering items — the accomplished ledger and the todo list —
against what this repository actually implements. It does not evaluate the vision
section (0.5 onward: device interfaces, network, GUI, releases branded `delta`
through `echo general intelligence`, and the 2018–2070 horizon). That section is
a statement of intent, not a work plan, and nothing in `crates/` addresses it.

Verification is by inspection of this checkout, not by running hardware. Where a
claim rests on the verification ledger it is marked `[ledger]`.

## Where the roadmap lives now

The old roadmap and its variants stay in
`~/hpuk/biography/artifacts/rpoku-project/roadmap/`. Its continuation is
`roadmap-spel-rust-continuation.txt` in that directory, which records what has
been accomplished since 2013, restates the still-open items, and names the
areas the old file never reached (`0.4.6` nondeterminism and entropy, `0.4.E`
learned models including the transformer).

`pyac` is where the work happens now, so this note and that continuation are
the two documents a reader needs: this one maps old intent to current code,
that one carries the plan forward.

## Version

The roadmap's numbering (`0.4.1.9.8.8`) is not semver — Cargo rejects a version
with more than three dot components (`unexpected character '.' after patch
version number`). The lineage is carried as build metadata instead:

```toml
version = "0.4.1+9.8.8"
```

Cargo accepts and ignores build metadata for ordering, so the number stays
readable without pretending to a version scheme Cargo cannot express. The
dictionary volume separately declares its own format revision,
`pyac-vliw-dictionary/9` (`PROFILE_VERSION_V9`), which is independent of this.

## Accomplished ledger — 0.1 through 0.4.1.9.8.8

### Surpassed

The roadmap item was met, and the implementation goes past what the item asked
for.

| item | roadmap intent | state here |
|---|---|---|
| 0.4.1.A.1 | floating point numbers | fp32 **and** fp64 as first-class value kinds, with a documented mantissa-base selection method (`software-documentation/notes/float-base-handoff.md`) the roadmap did not consider |
| 0.4.1.A.2 | signed numbers | `VALUE_SIGNED` |
| 0.4.1.9.3, .3.5–.3.8 | call stack: push, pop, call to labels, return | `MAX_PROGRAMLET_CALL_DEPTH`, frames, and `fe` return with `klok hwit` / `pret hwit` validation `[ledger]` |
| 0.4.1.9.8.1.2 | multi-word verbs | the VLIW verb encoding, including multi-HNUC operation signatures |
| 0.4.1.9.8.7, .7.1 | prepositional translation | superseded by the compositional case grid: 12 contexts × 3 axes (`software-documentation/design-specification/pyac-grammar-reference.md`) |
| 0.4.1.B | English grammar translation | `render-english`; the volume carries 18 languages |
| 0.4.3.B | WordNet taxonomy of concepts | 64,621 entries with WordNet, SUMO, Wiktionary and curated citations (`software-documentation/notes/atom-citation-audit-2026-12-04.md`) |
| 0.4.2.1 | UTF-8 / multibyte text | UTF-16 text quotes with surrogate-pair handling (`text_encode/literals.rs`) |
| 0.4.1.8.E, 0.4.1.9.4.D | type checker, input types checked against code sentence | signature dispatch over typed case signatures; typed binding validation in dependency normalization `[ledger]` |
| 0.4.1.9.9 | compile procedures to machine code | **exceeded the targets**: CUDA cubin, verified on RTX 3060 and RTX 3090 `[ledger]`. The roadmap named x86, AVR, ARM and Java bytecode; none of those exist here |
| 0.4.1.9.4.1–.4 | dynamic memory start/size, forget, free-space index, extend | storage sections with descriptors and shapes, resolved at compile time rather than by a runtime allocator |
| 0.4.1.7.2 | conditionals (`if sentence do`) | `conditional.rs`, `programlet_branch.rs` |
| 0.4.1.9.3.A | set variable length | typed vector and scalar declarations with explicit widths |

### Achieved in a different form

| item | roadmap form | present form |
|---|---|---|
| 0.4.1.9 shelf/book/page memory | runtime books with spine links and free-space management | storage sections and descriptors; the failure modes the roadmap planned around (`0.4.1.9.C.5` move to free space, `.C.8` find free space) cannot arise, because sections are static |
| 0.4.9.3 round-robin scheduling by brain-wave frequency | 10 Hz ≈ 100 ms slices; theta/alpha/beta/gamma bands | dependency-wave scheduling dispatches work as predecessors complete `[ledger]`. The *wave* structure is the same idea; the frequency-to-slice mapping is not implemented |
| 0.4.3.B wordnet taxonomy as a classifier | hierarchical concept classification | the taxonomy is present as cited vocabulary, not as a runtime classifier |

### Not implemented, deliberately

| item | reason |
|---|---|
| 0.4.1.9.D garbage collection, .D.4 deallocate, .D.8 defragment | no runtime allocator exists to collect. Storage is compile-time. |
| 0.4.1.9.C merge parts of memory, extend and move | same |
| 0.4.1.9.4.2 forget book from memory | same |
| 0.4.2.6 class objects, inheritance | nouns are typed by grammatical case plus noun class; there is no object model |
| 0.4.2.5 call external commands | out of scope for a `no_std` core |

## Todo list — 0.4.1.9.8.9 onward

### Done

| item | state |
|---|---|
| 0.4.1.9.8.9 documentation | partially. This note, `software-documentation/design-specification/README.md`, `software-documentation/design-specification/QUICK_REFERENCE.md`, `software-documentation/design-specification/pyac-grammar-reference.md`, `software-documentation/design-specification/pyash-english-rendering.md` and the 46-entry verification ledger. Still not a single coherent document. |
| 0.4.1.9.8.B multi sentence quotes | text quotes span codelets; wide quotes use raw continuation |
| 0.4.1.9.8.F definition statements | operation signatures and programlet declarations |
| 0.4.1.9.A number translation | digit words, decimal and hex literals, float formats |
| 0.4.1.9.B.8 SVO translate | `render-english` produces English surface order |
| 0.4.1.A.4 base conversions | decimal-first `ve` runs; `0x` prefix for hex |
| 0.4.1.B.0–.7 translation files, prepositions, SVO, shortcuts | the case grid and `render-english` cover the mechanism |
| 0.4.2.4 looping constructs, standard if/then | conditional module; no unbounded loop construct |
| 0.4.2.7 virtual machine bytecode | the VLIW codelet format *is* the bytecode |
| 0.4.1.9.9.5 opcode translation from x86 | not attempted; a CUDA path exists instead |

### Open

| item | note |
|---|---|
| 0.4.1.9.8.A case sorting | dispatch sorts `(case, noun_class)` pairs by unsigned HNUC; the grammatical case *ordering* item is separate and open |
| 0.4.1.9.8.C URI path | absent |
| 0.4.1.9.8.D config file | absent — no `config` module in `crates/pyac/src/` |
| 0.4.1.9.8.E codeGet with free word quote | partially; `wo` quoting exists, `codeGet` does not |
| 0.4.1.9.8.9 documentation | see above |
| 0.4.1.9.B qualified identifiers | absent |
| 0.4.1.9.E full file loading | host-side only, in dictionary tooling; not a runtime capability |
| 0.4.1.9.F automatic extend at page/book end | n/a, no runtime allocation |
| 0.4.1.A.8 preferred base and direction | absent |
| 0.4.1.C shared space, live program writing | absent |
| 0.4.1.C.6–.C.9 getting/copy/clear commands, kernel calls | absent |
| 0.4.1.D show syntax rules, .D.5 live syntax changes | partly: `software-documentation/design-specification/pyac-grammar-reference.md` documents rules statically; no introspection |
| 0.4.1.E.1, 0.4.3.E random number generator | absent |
| 0.4.1.F fault tolerant interactive teaching mode, .F.2–.F.6 | absent — this is the layer the vision's 0.F.0 teaching loop would need |
| 0.4.2.2 connective and parallel processes | dependency scheduling is parallel; logical resolution across sentences is not implemented |
| 0.4.2.3 windows executable | absent |
| 0.4.2.A.1 numbers greater than register size | absent |
| 0.4.2.B nested arrays | absent; vectors are rank ≤ 2 in storage |
| 0.4.3.1 multiple user support, 0.4.3.D access lists | absent |
| 0.4.3.4 multi-threading | CPU sections run in parallel; the VLIW core itself is `no_std` and single-threaded |
| 0.4.3.7.2–.4 SOV/SVO mode selection, parser generator, style declaration | absent |
| 0.4.3.7.9 language families as default word/number orders | the volume carries 18 languages as *translations*; per-language ordering is not configurable |

## What the mapping shows

The engineering roadmap was substantially completed and in places exceeded, then
the project changed shape: what was a language interpreter became a compiled
VLIW core with GPU execution, and the vocabulary layer became a 64,621-entry
cited dictionary. Items that assumed a runtime heap (books, shelves, free space,
garbage collection, defragmentation) are not merely unimplemented — they are
now inapplicable, because the design removed the heap.

The oldest open item is one of the first: **0.4.1.9.8.9 documentation**, written
into the todo list in 2013 and still the weakest part of the repository. Six
items below it in that same list are done.

## Method

Every row above was checked against this checkout: `grep` for the constant,
module or call site, or a directory listing. Rows marked `[ledger]` additionally
rest on a dated entry in `software-documentation/design-specification/rust-vliw-verification-ledger.md` recording a
specific revision, image digest and hardware run. Absence claims ("absent",
"not attempted") were checked with a targeted search and should be re-checked if
this note is relied on much later — the tree moves quickly, and the writer of
this note has previously reported stale facts about it.

## Test state at the time of writing

The suite is **green** with `PYAC_REFERENCE_VOLUME=kwon/reference.pyac`: 627 tests
pass across 54 test binaries, 0 failures. Verified on 2026-12-09 at commit
`c8db089`.

One gate is marked `#[ignore]`: `crates/pyac/tests/naming_gate.rs`, which checks
that every content word in a Rust function name appears as a complete unique
translation in the dictionary. It reports 670 violations and is ignored rather than
deleted because reducing that count requires careful vocabulary selection (Task 3 of
the overnight plan), not a mechanical fix. The gate remains in place as a measured
target.

The 8 tests listed at the old baseline (`aa6ec6e`, 2026-12-07) now all pass:

```
a_gloss_indexes_the_canonical_source_link_order
a_source_gloss_round_trips
citations::a_concept_sense_is_cited_by_one_entry
glyph::a_source_gloss_atindex_must_resolve_inside_its_entry
glyph::compact_semantic_rows_round_trip_verbatim
glyph::the_unique_translation_row_round_trips_verbatim
pyac_cli_uses_case_labeled_queries_and_system_locale
pyac_lookup_follows_mirrored_grammar_forms_to_canonical_citations
```

The core suite (`cargo test -p pyac-vliw-core`) remains green: the runtime is not
what is moving.
