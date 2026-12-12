# Dictionary sources

Every entry in `reference.pyac` carries `source-link` records naming where its
evidence came from, and `source-gloss` records carrying the definition text. This
file explains what those identifiers mean.

**No datasets are vendored here.** An entry holds a citation — a dataset name, a
release, and an identifier — not a copy of the corpus it came from. The corpus is
regenerable from the upstream release, or readable from a local mount.

## The identity rule, first

A word's identity is its **Pyac spelling**, not any of the references attached to
it. A single entry may carry several at once:

```
srim  (signature)
  wordnet       Open English WordNet 2025     n:06646237-n
  wiktionary    en_all_nopic_2026-08          signature
  sumo          WordNet 3.0 mapping snapshot  Signature
```

WordNet sense ids **renumber between releases.** They are citations, never keys.
Two entries may cite `n:…` identifiers from different WordNet generations — the
volume already does — and nothing breaks, because the spelling is what identifies
the word.

## Datasets

| dataset string | what it is | licence | how it resolves |
|---|---|---|---|
| `wordnet` | Open English WordNet 2025 | Princeton WordNet licence (BSD-style) | sense id `n:06321935-n` |
| `sumo` | SUMO concept links over the WordNet 3.0 mapping snapshot `f0c126842d098a312e390479b38ecfbac018f8ed` | IEEE (SUMO) | concept name, e.g. `ContentBearingObject` |
| `wiktionary` | Wiktionary English, snapshot `en_all_nopic_2026-08` | CC BY-SA 4.0 | article name; the URL is derived (below) |
| `cow` | Chinese Open Wordnet 1.1, joined to OEWN 2025 by ILI | CC BY-SA 4.0 | sense id `n:02154277-n` |
| `doi` | a research paper, cited by its Digital Object Identifier | per paper (the cited OR Spectrum survey is CC-BY) | the DOI resolves at `https://doi.org/<identifier>`, e.g. `10.1007/s00291-020-00607-8` |
| `pyash-curated` | definitions authored in this project | same as this repository | the Pyac spelling itself |

### Wiktionary citations resolve to a URL

The snapshot is not stored here. A wiktionary link resolves as:

```
https://zim.zvorygin.ca/content/wiktionary_en_all_nopic_2026-08/<identifier>
```

so the volume needs only the article name and the release. Anything else would
mean shipping a 9 GB corpus to store one-line definitions.

The Rust curation CLI can resolve those links against the mirror and add the first
English definition from each part of speech as matching source glosses:

```sh
pyac dict link from wiktionary
pyac dict link from wiktionary apply
```

The first command previews additions; `apply` writes them to the glyph source and
rebuilds the volume. It adds new article links only to entries without a paired source
gloss, and fills missing definitions for existing Wiktionary citations. It never
removes an existing link.

For terms absent from the OEWN lemma index, `pyac dict link` also accepts a caller-
provided SUMO crosswalk file. It uses only rows marked as a unique mapping to exactly
one OEWN 2025 synset, then stores the WordNet citation and its own definition:

```sh
pyac dict link from wordnet "$PYAC_WORDNET_JSON" \
  with sumo /path/to/pyash_wordnet_mappings.pya
```

### `pyash-curated` is not a source of truth to cite

It marks a definition this project wrote, because no dictionary had one. It is
honest about being authored, not presented as external evidence. It covers the
grammar vocabulary — the noun classes and the typological terms that neither
WordNet nor Wiktionary defines.

### Research papers are cited by DOI

A research paper is citable for a compound when it carries a DOI: the DOI is its
own kind of reference, resolved at `https://doi.org/<identifier>`. The paper's
content is never vendored — the entry carries the citation and a definition gloss
authored from the paper's account, not a copy of the text. The human's stated
criterion is that the full text be readily obtainable (sci-hub.tw is the stated
reference point). The first such citation is `hzat hfat` (tide-sent), citing
Boysen, Fedtke & Schwerdfeger, "Last-mile delivery concepts: a survey from an
operational research perspective", OR Spectrum 43 (2021), DOI
`10.1007/s00291-020-00607-8`, relation `described-in`.

## Why no GOLD

GOLD (General Ontology for Linguistic Description) was evaluated and rejected as
a source. It has good coverage of grammatical case and mood, but its term IRIs
**do not resolve** — `purl.org/linguistics/gold/AccusativeCase` returns 404, as
does the ontology site and the `.owl` purl. The only working URL is the raw
370 KB file, which is not a per-term citation.

A citation that cannot be followed is not a citation. Wiktionary covers 117 of
the 162 grammar atoms and is already mounted, so it wins on the same criteria
that made GOLD attractive.

## Regenerating the volume from source

```sh
cargo run --release --bin pyac-dictionary -- \
  compile dictionary dictionary/reference.pyac
```

The command writes `reference.pyac` and its digest-bound derived companion,
`reference.idx.pyac`. The volume is byte-identical to the published artifact;
`cargo test --test dictionary_gates source::compiling_the_parts` is the gate on
that claim.
