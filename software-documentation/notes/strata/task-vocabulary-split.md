# Task: split multi-synset dictionary entries

*Canonical duty file for vocabulary data-quality students. The teacher refreshes this file
with lessons before every dispatch; its git history is the record of which version
each run used.*

You are the student. The teacher verifies and signs off; you do the work.
Repo: `/home/htaf/pyac/pyac` (Rust normative; `pyac` crate).

## The defect class

Some dictionary entries carry **two or more unrelated synsets** under one key — 
a data error where two concepts were merged during curation. The `citations` gate 
catches "two entries citing the same WordNet sense" but is structurally blind to 
"one entry citing two unrelated senses."

**Known defect-shape cases** (confirmed by audit):
- `hlen dlip` — bequest vs footloose (WordNet n:13284678-n vs s:01066975-s)
- `gyic` — guitar vs etc. (n:03472449-n vs r:00104351-r)
- `kxan` — bloodsucker vs cardboard/unlifelike (n:01940550-n vs s:01576718-s)
- `kxap` — quarto vs evoke/raise (n:05104082-n vs v:01633150-v + a:01210507-a)
- `jlaut` — gelatin vs celluloid/synthetic (n:14754732-n vs s:01576851-s)
- `krun hton` — ample/satiety vs quite/rather (partial; a:00106545-a + n:14475617-n vs r:00019243-r)

## Your task

Split the entry by moving the intruder sense to an EXISTING entry or coining a new one.

### Step 1: Investigate which sense stays

Check code/docs references to decide which sense should stay under the existing key:
```bash
grep -rn "<key>" crates/ software-documentation/ skills/
```
If no code references exist, use the unique translation as the anchor (the entry's 
identity is its unique translation).

### Step 2: Find the target for the intruder sense

**CRITICAL**: There is NO constraint that keeps the intruder material in the same 
file/shard as the original entry. Entries can move between ANY shards.

Search for existing entries that semantically match the intruder sense:
```bash
# Search by gloss/definition
cargo run --release -q --bin pyac-dictionary -- search-dictionaryEntry kwon/reference.pyac en "<gloss-words>"

# Search glyph source directly
grep -r "<gloss-word>" kwon/*.pya | grep "ryan li\|nwuk ryan"
```

**Prioritize existing compounds/entries over coining new atoms.** Only coin a new 
atom if NO existing entry semantically fits after thorough investigation.

### Step 3: Move the material

Once you've identified the target entry:
1. Move lexical forms (ryan rows) from the original entry to the target
2. Move source links (SUMO, WordNet exact-sense)
3. Move definitions (with correct atindex renumbering if needed)
4. Update unique translation if necessary

**Atindex trap**: Definition records use `ka do <digit-word> pwoh` where the digit 
word points into the entry's source-link list (zron=0, hyik=1, tyut=2, tyin=3, 
ksas=4, hfak=5). After moving rows, renumber indices to match the new positions.

### Step 4: Verify and commit

```bash
# Regenerate volume
cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon kwon/reference.pyac

# Run gates
PYAC_REFERENCE_VOLUME=kwon/reference.pyac cargo test --release -q --test dictionary_gates

# Commit with correct trailers
git add kwon/<shard>.pya kwon/reference.pyac kwon/reference.idx.pyac
git commit -m "Split <key>: move <sense> to <target>" \
  -m "Co-authored-by: qwen4-35b-a3b-ud-iq4-xs" \
  -m "harness: deepseek"
```

Do NOT write `Signed-off-by:` or `teacher-tokens:` (those are the teacher's).

## Key learnings from prior runs

### hlen dlip split (C-vocab-hlen-dlip)

**First attempt**: Coined new atom `hl1m` for footloose. This was WRONG because:
- No investigation of existing compounds first
- Imposed artificial constraint that material must stay in hl family

**Correct approach**: Found `hsap ryun` ("unrestrained-state", "not subject to 
restraint") which is semantically very close to footloose ("free to go or do as 
one pleases"). Should have merged into existing entry instead of coining new atom.

**Lesson**: ALWAYS search for existing entries first. Only coin if none fit after 
thorough investigation.

### Shard structure is NOT a constraint

The shard files (hl.pya, hs.pya, pc.pya, etc.) are just file organization by 
first two characters of the key. When splitting an entry:
- The intruder sense can move to ANY shard
- Edit multiple shard files if needed
- No requirement to keep related material in the same file

### Compound-first policy

When looking for a target for the intruder sense:
1. Search for existing compounds/entries with matching glosses
2. Check if any existing entry's definition matches the intruder sense
3. Only coin a new atom if steps 1-2 fail after thorough investigation

Example: For footloose ("free to go or do as one pleases"), searched and found:
- `pcuc hwuk` = "free" (loose, unstuck) — semantically close but in wrong shard
- `hsap ryun` = "unrestrained-state" ("not subject to restraint") — BEST MATCH

## Report format

Send your report to the lead agent with:
1. **Which sense stayed** under the original key and why (code references? unique translation anchor?)
2. **Target entry** for the intruder sense (existing key or newly coined?)
3. **What moved where** (line numbers, atindex renumbering if applicable)
4. **Gate results** (byte-identity gates must pass)
5. **Any issues or surprises**

## Constraints

- Repo: `/home/htaf/pyac/pyac`
- Edit ONLY glyph source files (`kwon/*.pya`) and regenerate volume
- Never edit Rust code (`.rs` files) — that's the rename loop's job
- Commit with trailers: `Co-authored-by: qwen4-35b-a3b-ud-iq4-xs` + `harness: deepseek`
- Stage only edited glyph files + regenerated volume files