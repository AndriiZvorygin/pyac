# Rename decision tally

Established word replacements from rename commits. Use this to avoid re-inventing
and to see what patterns are already working.

## Established replacements

| ungrounded word | grounded replacement | example commit | definition |
|----------------|---------------------|----------------|------------|
| `spell` | `spelling` | `ce07904`, `1488078`, `5d66cf0`, `cc88f10`, `ac2a0e8` | "forming words with letters according to the principles underlying accepted usage" (key 26741) |
| `entry` | `dictionaryEntry` | `30482f2`, `7087507`, `9fa64cd`, `920372d`, `371f3a9`, `5f7fa06`, `70ce05a` | "the entry in a dictionary of information about a word" (compound gloss `dictionary-entry`) |
| `char` | `letter` | `9d1867d` | "a symbol in an alphabet" (key `prih`) |
| `choose` | `opt` | `2dff40c` | "select as an alternative over another" |
| `append` | `addenda` | `22831ea` | (plural of `addendum`; the dictionary uses this for the append operation) |
| `link` | `reference` | `6d84d7e` | (WordNet link becomes WordNet reference) |
| `gloss` (paired) | `translation` | `5f56a41` | (paired gloss → paired translation) |
| `categorize` | `group` | `5f7fa06` | (categorize_entry → group_dictionaryEntry) |
| `summary` | `tell` | `371f3a9` | (entry_summary → tell_dictionaryEntry) |
| `canonicalize` | `form` | `70ce05a` | (canonicalize_entry → form_dictionaryEntry) |
| `write` | `place` | `6ef1367` | (write_entry → place_dictionaryEntry) |
| `scan` | `read` | `7d03088` | (scan_unindexed_entry_starts → read_dictionaryEntry_without_index) |
| `parse` (entry) | `read` | `f00ba8c` | (parse_entry → read_dictionaryEntry) |
| `render` | `read` | `f0b0ed6` | (render_entry → read_dictionaryEntry) |
| `validate` | `order` | `ff2c928` | (validate_entry → order_dictionaryEntry) |
| `identity` (error) | `name` | `1c62306` | (error_identity_name → error_name) |
| `source` (entry) | `base` | `1aaf7d1` | (entry_source → dictionaryEntry_base) |
| `marker` (key) | `identifier` | `f11f8cb` | (entry_marker_key → read_dictionaryEntry_identifier) |
| `codelets` | `word` (contextual) | `11b40cc` | (entry_codelets_at → read_dictionaryEntry_word_at) |

## Patterns observed

1. **`spell` family is saturated.** Multiple commits used `spelling` for functions
   that produce text from codes. The convention is `X_spelling` where X is what's
   being spelled: `key_spelling`, `sentence_spelling`, `lookup_spelling`,
   `word_spelling`. Use this pattern for remaining `spell_*` functions.

2. **`entry` family is done.** All 28+ renames used `dictionaryEntry` (the compound
   gloss) for the word `entry` alone. The gate skips `dictionaryEntry` because it's
   a valid compound. No more `entry` violations should remain in the family.

3. **`read` is the universal verb** for anything that extracts or decodes:
   `parse_entry` → `read_dictionaryEntry`, `render_entry` → `read_dictionaryEntry`,
   `scan_*` → `read_*`. Use `read` when the function returns data from a source.

4. **`write` → `place`** when putting data into a structure, not when creating
   output text.

5. **Compound glosses are camelCase:** `dictionary-entry` → `dictionaryEntry`,
   `code-compiler` → `codeCompiler`, `english-language` → `englishLanguage`.
   Split on `_` first, then check each part.

## Words that are NOT grounded (do not use)

These words failed `grounding` checks in multiple runs and have no dictionary
concept:

- `parse`, `codelet`, `numeric`, `pack`, `execute`, `source`, `storage`, `text`,
  `canonical`, `wide`, `typed`, `probe`, `signature` (bare forms)
- `char`, `character`, `symbol`, `mark`, `sign`, `token` (bare forms)
- `float`, `value`, `number`, `vector` (in some contexts)
- `follow`, `tour` (grounded but wrong concept for iteration)
- `benchmark` (grounded but wrong sense)
- `glyph` (grounded but means "glyptic art", not a character)

## When no grounded word exists

If after 5 candidates no grounded word matches the function's purpose, the task
instruction is to **report FAILED and move on**. Do not use a grounded-but-wrong
word (the "render trap": legal but semantically wrong). The vocabulary gap is a
real finding; report it, don't paper over it.
