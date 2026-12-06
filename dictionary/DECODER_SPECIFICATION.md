# English Decoder: render-english

## Purpose

The English decoder (`render-english`) converts the binary Pyac dictionary volume
into English text that can be read and authored by agents who don't know Pyac
syntax. It is a word-level view of the volume, not an authored source form.

The lossless round trip is the glyph path: `decode` renders the volume back to
glyph `.pya` source, which `compile` reproduces byte for byte (gated by
`dictionary_gates`). The historical English-form source writer (`.en.pya`) was
retired because it dropped records on a round trip; do not reintroduce it.

## Requirements

1. **Complete structure**: the decoder shows every relationship in an entry:
   - the entry key (Pyac spelling)
   - all lexical forms (translations)
   - unique forms (disambiguated translations)
   - source links (citations)
   - source glosses (definitions)

2. **No oversimplification**: entries are not reduced to a single "key
   translation". The full record is rendered.

3. **Grammar particles as prepositions**: case markers render with their English
   preposition equivalents, looked up from the dictionary itself:
   - `ti` → of, `ma` → to, `so` → from, `ga` → at, `psuh` → on,
   - `sweh` → onto, `bveh` → under, `gvah` → beneath, `myah` → during,
   - `tweh` → until, `mwah` → with, `yi` → for

4. **Speakable language**: structure uses explicit markers (`swih`, `ka`, `so`,
   `ma`, `yu`, `li`), never indentation or formatting. No punctuation except
   quotation marks around text values.

## Format

Each entry is a header line followed by relationship lines:

```
su <key> be word dictionary def
as text "<language>" ob text "<surface>" be translation ya
as text "<language>" ob text "<surface>" be translation unique ya
as text "<dataset>" so text "<release>" ma text "<identifier>" ... yu rwoc hl6n ya
as text "<language>" ob text "<text>" do zron pwoh be pcat nyif ya
```

- `su <key> be word dictionary def` — entry header. The key is the Pyac
  spelling; `tlat kwon ksuh` render as their dictionary lookups ("word
  dictionary def").
- `<language> swih "<surface>" ka ryan li` — lexical form.
- Unique forms add the `unique` modifier: `... be translation unique ya`.
- Source links cite dataset, release, identifier, and relation (`rwoc hl6n`).
- Source glosses carry definitions; `do <digit> pwoh` marks the index digit.

Grammar words translate to grammar words, not nouns: `ka` → ob (object marker),
`ksuh` → def (declarative marker). Root words keep their full meanings:
`nwuk` → unique, `ryan` → translation, `kwon` → dictionary.

## Sharding

Output is sharded by alphabet layer into `en_NN.pya` portion files, mirroring the
glyph `tlut_tyas_NN` portions. The layer ordinal matches `portion_file_name`, so
the two shard schemes line up one-to-one. A reader opens just the slice it needs:

```sh
pyac-dictionary render-english dictionary/reference.pyac /tmp/en_shards
# writes en_01.pya … en_05.pya (one per alphabet layer)
```

## Example

For the entry `myim`:

```
su myim be word dictionary def
as text "en" ob text "immune" be translation ya
as text "en" ob text "immune person" be translation unique ya
as text "wordnet" from text "Open English WordNet 2025" to text "n:10219402-n" by text "exact-sense" be series-link ya
as text "en" ob text "a person who is immune to a particular infection" number zero at index be definition ya
```

## Testing

`crates/pyac/tests/render_english_format.rs` checks the per-entry format: entry
headers, lexical-form lines, and unique-form lines against the published volume.

A byte-identity round-trip gate for `render-english` does not exist yet; the
glyph path is the gated lossless route. If a render-english round trip is added,
it must compare rendered output re-encoded against the original volume bytes.

## Implementation

`crates/pyac/src/bin/pyac_dictionary/render_english.rs`. It reads the binary
volume, builds a Pyac-key → English lookup (preferring unique forms), renders
each entry, and writes one portion file per alphabet layer into the output
directory.