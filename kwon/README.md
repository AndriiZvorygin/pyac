# The reference dictionary

The Pyac spelling is the identity of each entry. This directory carries the
authored glyph source and the compiled volume:

The glyphs use an ASCII spelling with a defined phonemic reading (`c` is /ʃ/,
for example). See [the pronunciation guide](../software-documentation/design-specification/pyac-pronunciation.md) for
the IPA correspondence and the distinction between pronunciation and the
dictionary key.

| file | role |
|---|---|
| `hze2t.pya` | the two profile sentences required by the volume |
| `tlut_tyas_01.pya` … `tlut_tyas_04.pya` | entries grouped by computed glyph layer |
| `<verb>.pya` | operation records for signatures with that verb |
| `reference.pyac` | compiled v9 volume, regular Git binary blob (~67 MiB; under GitHub's 100 MiB per-file limit) |
| `reference.idx.pyac` | derived lookup companion, git-ignored |

The source tree has 64,616 entries across four numbered portions, plus 96
operation files. Each portion is under 22 MB. There is no whole-source dump,
English-form dictionary source, layer list, or manifest.

## Layer assignment

A word's layer is the first cumulative alphabet that contains every character in
its spelling:

| layer | alphabet |
|---:|---|
| 16 | `acfhiklmnpstuwy` |
| 19 | `acefhiklmnoprstuwy` |
| 24 | `abcdefghijklmnoprstuwyz` |
| 28 | `6abcdefghijklmnopqrstuvwxyz` |
| 32 | `12678abcdefghijklmnopqrstuvwxyz` |

An entry is placed at the layer of its key. The ordinal in `tlut_tyas_NN.pya`
follows that table: `01` is layer 16 through `05` for layer 32. A key outside
those alphabets uses the fallback layer 33, ordinal `06`.

Entries are key-sorted within each portion. The profile comes first, followed by
numbered portions, then root-level operation files in filename order. The
assembler reads the operation rows and attaches them back to their owning entry.
It classifies each glyph line by encoding it and reading the sentence's cases. The
file stem is the signature verb and may differ from the owning entry key.

Operation signatures are authored as readable nested Pyash sentences in their
verb files. Each argument value is followed by its grammatical-case suffix, then
the verb and mood; the clause closes before the `nyak srim` signature predicate.
Argument labels and descriptions are quoted text rows. A signature may also cite
the Rust source path for a built-in primitive in its source case. These records
are not authored as length-prefixed numeric vectors; the compiler encodes their
Pyac words as ordinary codelets in the volume.

## Compile the source

```sh
cargo run --release --bin pyac-dictionary -- \
  compile dictionary dictionary/reference.pyac
```

`compile` reads the profile, numbered portions, and operation files. The output
volume is byte-identical to the published artifact, and the command writes the
derived `.idx.pyac` companion beside it. This source-to-volume identity is gated
by `cargo test --release --test dictionary_gates source::compiling_the_parts`.

## Apportion the volume

```sh
cargo run --release --bin pyac-dictionary -- \
  apportion dictionary/reference.pyac dictionary
```

`apportion` reads the volume, renders the glyph source, computes each entry's
portion, separates operation records by verb, and removes stale root-level `.pya`
files. The volume-to-source gate compares every generated file with the checked-in
file byte for byte:

```sh
cargo test --release --test dictionary_gates parts::apportioning_the_volume
```

The two directions are independent checks. `compile` proves the source builds the
published bytes. `apportion` proves the published volume recreates the source.

## Working without the volume

The volume is a build artifact. A clean clone includes the published volume and can
also compile the source independently:

```sh
cargo run --release --bin pyac-dictionary -- \
  compile dictionary /tmp/reference.pyac
```

Set `PYAC_REFERENCE_VOLUME=dictionary/reference.pyac` to run the full-strength
gates against the published bytes. If the volume is intentionally absent, only
those gates skip; the source still parses and compiles at full scale. The
`.idx.pyac` companion is derived and git-ignored, and path-based lookup rebuilds it
if it is absent or stale.

## Other source output

`decode` renders the volume back to its glyph source text, the inverse of
`compile`:

```sh
cargo run --release --bin pyac-dictionary -- \
  decode dictionary/reference.pyac /tmp/reference.pya
```

The historical English-form source writer (`.en.pya`) was retired: it could not
represent every codelet and dropped records on a round trip. The word-level
English rendering is `render-english`, which shards entries by alphabet layer
into `en_NN.pya` portion files, mirroring the glyph portions:

```sh
cargo run --release --bin pyac-dictionary -- \
  render-english dictionary/reference.pyac /tmp/en_shards
```

The glyph file tree is what `compile dictionary/` reads. There is no JSON form of
the dictionary.

## Evidence

Each entry carries `source-link` records citing its evidence and `source-gloss`
records carrying the definition. See [SOURCES.md](SOURCES.md) for the dataset
list, licences, and resolution rules. WordNet sense ids, Wiktionary terms, and
SUMO concepts are citations, never entry keys.

The **concept-sense**, Pyac key `kfen pcat` (Open English WordNet 2025
`n:06614825-n`), is identified by the Pyac key. Its **definition**, Pyac key
`pcat nyif` (`n:06757091-n`), is a concise explanation, and its source **link**,
Pyac key `rwoc hl6n` (`n:13814904-n`), connects it to cited evidence.

**Address**, Pyac key `hdiis` (Open English WordNet 2025 `n:08508037-n`),
means the place where a person or organization can be found or contacted.
**Computer address**, Pyac key `kyut hdiis` (`n:06367922-n`), means the code
used to locate stored information. The derived index uses this more specific
computer-address concept. A canonical Pyac entry's spelling is its identity,
corresponding to **identifier**, Pyac key `hdif tyec` (`n:07285306-n`).

The more specific **email address**, Pyac key `hmet hdiis`, is linked to SUMO
`EmailAddress` and has a Wiktionary definition at `e-mail_address`.

The derived companion indexes definition tokens from source glosses and exact
source-link relationships. It uses the same Pyac key identity as the volume;
WordNet identifiers remain citations. See the dictionary format's
[lookup-index rules](../software-documentation/design-specification/pyac-vliw-dictionary.md#4-lookup-indexes) for query
normalization and the exact-match boundary.
