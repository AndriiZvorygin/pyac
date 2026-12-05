# English Decoder: 1:1 Round-Trip Encoding/Decoding

## Purpose

The English decoder (`render-english`) converts the binary Pyac dictionary volume into English text that can be read and authored by agents who don't know Pyac syntax. This is a **1:1 round-trip encoding/decoding** system.

## Requirements

1. **1:1 Round-Trip**: The decoder output must be reversible - each rendered entry can be encoded back to the binary volume without loss.

2. **Complete Structure**: The decoder must show the full structure of each entry, including:
   - The entry key (Pyac spelling)
   - All lexical forms (translations)
   - Unique forms (disambiguated translations)
   - Grammar case markers (prepositions)
   - Source links (citations)
   - Source glosses (definitions)

3. **No Oversimplification**: The decoder should not reduce entries to just "key translation". This loses critical information and breaks the round-trip property.

4. **Grammar Particles**: Case markers must be rendered with their English preposition equivalents:
   - `ti` → "of"
   - `ma` → "to"
   - `so` → "from"
   - `ga` → "at"
   - `psuh` → "on"
   - `sweh` → "onto"
   - `bveh` → "under"
   - `mwah` → "with"
   - `yi` → "for"
   - etc.

## Format

The decoder output follows the glyph source structure, showing each relationship as a line:

```
<key> <relationship> <value>
```

Where relationship can be:
- `ryan` - lexical form (translation)
- `nwuk ryan` - unique form (disambiguated translation)
- `rwoc hl6n` - source link (citation)
- `do zron pwoh pcat nyif` - source gloss (definition)

## Example

For the entry `myim`:

```
myim ryan immune
myim nwuk ryan immune person
myim rwoc hl6n wordnet Open English WordNet 2025 n:10219402-n exact-sense
myim do zron pwoh pcat nyif en wordnet Open English WordNet 2025 n:10219402-n a person who is immune to a particular infection
```

This shows:
- The key (`myim`)
- Its translation (`immune`)
- Its unique translation (`immune person`)
- Its source citation (WordNet)
- Its definition (the gloss text)

## Round-Trip Property

The decoder must be reversible. Given the rendered English output, an encoder can reconstruct the binary volume by:
1. Parsing each line to identify the relationship type
2. Extracting the key and value
3. Encoding the value back into the binary format
4. Reconstructing the entry structure

## Grammar Case Markers

Grammar case markers are a special case. They have:
- A lexical form (the grammatical term, e.g., "genitive_case_")
- A unique form (the English preposition, e.g., "of")

The decoder should show both, so the round-trip preserves all information.

## Implementation

The decoder is implemented in `crates/pyac/src/bin/pyac_dictionary/render_english.rs`.

It reads the binary volume and outputs the rendered English to `dictionary/reference.en.rendered`.

## Testing

The round-trip property is tested by:
1. Rendering the volume to English
2. Encoding the English back to binary
3. Comparing the result to the original volume

Any mismatch indicates a loss of information in the rendering.