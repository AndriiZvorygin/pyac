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

The decoder output follows the glyph source structure, showing each relationship as a line.

**Critical rules:**
- **No punctuation** except quotation marks around text values
- **No whitespace reliance** - structure must be speakable using only the Pyac markers
- **Speakable language** - Pyac is meant to be spoken, so structure must use explicit markers (swih, ka, so, ma, yu, li), not indentation or formatting

Each relationship line uses these markers:
- `<language> swih "<value>" ka ryan li` - lexical form (translation)
- `<language> swih "<value>" ka nwuk ryan li` - unique form (disambiguated translation)
- `<dataset> swih "<release>" so "<identifier>" ma "<relation>" yu rwoc hl6n li` - source link (citation)
- `<language> swih "<text>" ka do zron pwoh pcat nyif li` - source gloss (definition)

**Word order:**
- Pyac uses postpositions (cases come AFTER the word)
- English uses prepositions (prepositions come BEFORE the word)
- The decoder must translate this difference, not just copy the Pyac structure

**Grammar words:**
- Grammar words translate to grammar words, NOT nouns
- `ka` becomes `ob` (object marker), not "accusative" (noun)
- `ksuh` becomes `def` (declarative marker), not "declarative" (noun)
- Case markers use the proper English words from the case table:
  - `so` → "from" (source case)
  - `ma` → "to" (destination case)
  - `ga` → "at" (location case)
  - `ti` → "of" (genitive case)
- Non-grammar words use their proper English meanings:
  - `nwuk` → "unique" (not a grammar word)
  - `ryan` → "translation" (not a grammar word)
  - `kwon` → "dictionary" (not a grammar word)
- This preserves the grammatical function in the translation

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