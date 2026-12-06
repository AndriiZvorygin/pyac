# Fix Plan: by-index in English Rendering (1:1 Fidelity)

## Problem
The `by-index` marker (`do zron pwoh`, `do hyik pwoh`, etc.) exists in glyph source but:
1. Not preserved in SourceGloss structure (no index field)
2. Render-english hardcodes "zero" for all definitions (BUG!)
3. This breaks 1:1 fidelity between formats

## Root Cause
- Glyph source has: `ka do zron pwoh pcat nyif li` or `ka do hyik pwoh pcat nyif li`
- SourceGloss struct only has: language, text, dataset, release, identifier
- No index field to store which number (zron=0, hyik=1, etc.)
- Render-english can't read actual indices because they're not stored

## Solution Options

### Option A: Add Index Field to SourceGloss (Recommended)
Add an `index: u32` field to SourceGloss structure:
```rust
pub struct SourceGloss {
    pub language: String,
    pub text: String,
    pub dataset: String,
    pub release: String,
    pub identifier: String,
    pub index: u32,  // NEW: definition index (0=zron, 1=hyik, etc.)
}
```

Then update:
1. Glyph source parser to extract and store the index
2. Volume encoder/decoder to preserve it
3. Render-english to read actual index instead of hardcoding

**Pros**: Proper 1:1 fidelity, clean data model
**Cons**: Requires changes to multiple files, may need volume format update

### Option B: Parse Index from Codelets in Render-English
Instead of using source_glosses, render-english could read from entry.definition codelets and parse out the index.

**Pros**: No structure changes needed
**Cons**: More complex parsing logic, duplicates effort

### Option C: Remove by-index Entirely (NOT ACCEPTABLE)
Remove from all formats consistently. But this violates 1:1 principle since it exists in glyph source.

**Rejected by user**: "if you want to remove it from the english rendering, we have to remove it from the .pyac source"

## Recommended Approach: Option A

### Steps:
1. Add `index: u32` field to SourceGloss in model.rs
2. Update glyph source parser (source/glyph.rs) to extract index from `do <number> pwoh`
3. Update volume encoding/decoder to serialize/deserialize the index
4. Update render-english to use `gloss.index` instead of hardcoded `zron`
5. Update any other tools that create SourceGloss instances
6. Run gates to verify 1:1 round-trip still works
7. Test with entries that have mixed indices (like `wa`)

### Files to Modify:
- `crates/pyac/src/dictionary/model.rs` - Add index field
- `crates/pyac/src/dictionary/source/glyph.rs` - Parse index from source
- `crates/pyac/src/dictionary/volume_records.rs` or similar - Encode/decode index
- `crates/pyac/src/bin/pyac_dictionary/render_english.rs` - Use actual index
- Any other files that construct SourceGloss

### Testing:
1. Verify decode still preserves indices (already does in glyph format)
2. Verify render-english shows correct indices for entries with mixed values
3. Run all dictionary gates
4. Test specific cases like `wa` entry which has both zron and hyik indices

## Why This Matters
1:1 means EVERY piece of information must be faithfully represented in EVERY output format. Since by-index exists in glyph source, it must appear correctly in English rendering too. Hardcoding "zero" is a bug that breaks this principle.