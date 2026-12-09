# Dictionary atom citation audit — 2026-12-04, refreshed 2026-12-09

Scope: all entries in the current `kwon/` glyph source layout. The `reference.pyac` volume verifies at **64,621** entries.

## Rules used

- A citation is a `source-link` row ending in `rwoc hl6n`.
- A source gloss is a row ending in `pcat nyif`.
- An internal form relationship is a `tlat hfam` (word form) or `hgaf hfam` (grammatical form) row; these entries are treated as covered under the stated grammar-word rule.
- An uncovered entry has no source link, source gloss, word form, or grammatical form. SUMO and Wiktionary citations count as coverage even without a separate source-gloss row.
- "Current" here means the release recorded in the repository source policy. The audit does not fetch remote datasets or validate each identifier against its upstream endpoint.

## Coverage

| Measure | Entries |
|---|---:|
| Total entries | 64,621 |
| At least one source link | 64,256 |
| At least one source gloss | 64,186 |
| At least one word form (`tlat hfam`) | 502 |
| At least one grammatical form (`hgaf hfam`) | 499 |
| **Uncovered entries** (no source link, gloss, or internal form) | **232** |

Source counts below are non-exclusive: one entry can cite multiple datasets. The audit tool reports the aggregate counts above; per-dataset breakdowns require a separate query pass.

The 232 uncovered entries include chemical element atoms (e.g., `thorium_atom`, `ethium`, `rhodium_atom`) and some entries with no English surface. These are candidates for citation addition or internal form linking in a future pass.

## Command to reproduce

```sh
~/.cargo/bin/cargo run --release --bin pyac-dictionary -- \
  count-entries-lacking-source-link kwon/reference.pyac
```

This command was added in the commit that refreshed this note. It reads the volume, counts entries with each coverage mechanism, and reports the total lacking all four. The `uncoveredSample` field in the output lists the first 50 offending keys with their English surfaces for review.

## Historical context (2026-12-04)

The original audit on 2026-12-04 reported **420** uncovered entries against the old `dictionary/tlut_tyas_*.pya` layout. The current count of **232** reflects:

- The move from `dictionary/` to `kwon/` glyph source (commit `e8cc665`).
- Citation additions in subsequent passes (WordNet linking pass, refinery comparison).
- The volume now has 64,621 entries vs. 64,616 at the old baseline.

The original note's line references (`dictionary/tlut_tyas_01.pya:2576` etc.) are stale; the glyph source is now sharded by two-character prefix in `kwon/`. Use the command above to regenerate the list against the current layout.

## WordNet linking pass — 2026-12-04

The Rust linker selected and added 3,395 Open English WordNet 2025 source links and their glosses. It preserved existing citations. The remaining WordNet-link candidates include 200 blocked because their selected sense is already claimed by another entry, 76 grammar entries, 18 entries with no English surface, and 436 with no WordNet lemma. There were no unresolved candidates. Some of these entries are covered by existing SUMO/Wiktionary citations or internal form links.

A fresh preview now finds no additional linkable entries. The 200 claimed senses remain for separate review.

## Pyash atom collision-refinery comparison — 2026-12-04

The review committed in Pyash as `f73349c69` records source hash
`fdbd44b9334d54a795294ec77b3a04c9bb06918f392ab1e0cea7b12261778d14`. This hash matched the four glyph portions before the Pyac citation additions below. At that baseline, all 1,822 review spellings matching a one-word entry had WordNet citation lists identical to the source evidence recorded in the review; the other 764 spellings had no matching one-word declaration here.

Among the 575 matched entries with multiple WordNet citations, 574 selected a sense already cited. The exception was `pxut`: its selected Open English WordNet 2025 adjective `a:01001023-a` has gloss "having or covered with feathers," matching its existing English form `feathered`. That citation and gloss were added; existing citations and glosses were preserved.

The refinery's "active" choice controls Pyash's English WordNet bridge. The Pyac dictionary format has no active-bridge field, so no selection metadata was duplicated for the 574 senses already cited.
