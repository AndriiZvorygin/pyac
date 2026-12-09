# Run 003 — the `entry` family

Date: 2026-12-09. Student: `strata/qwen4-35b-a3b-ud-iq4-xs`. Teacher: this session.
Result: **59 commits by the student**, gate 662 → 628 violations.

This is the first run where the student did the work rather than confirming the
teacher's.

## What moved

| | before | after |
|---|---|---|
| naming-gate violations | 662 | 628 |
| naming-gate names checked | 855 | 855 |
| files touched | — | 37 |
| sites renamed | — | 137 |
| rustc `non_snake_case` warnings | 30 | 0 |
| student commits | 0 | 59 |
| teacher:student ratio | 35:65 | 48:52 |

## What made it work

Four changes, each fixing a specific failure from the earlier runs:

1. **A concrete starting point.** Every previous run opened with a survey and never
   edited. Telling the student "rename read_entry, then build, then commit" ended
   a 49-call survey at call 49.
2. **The rule stated as a worked example, not a description.** `_` separates
   words; a hyphenated gloss inside one word is written camelCase; so
   `read_dictionaryEntry` grounds and `read_dictionary_entry` does not. Earlier
   prose produced underscores where camelCase was required.
3. **Grounding agreed with the gate.** The command and the gate disagreed about
   camelCase compounds, so the student was told names were illegal that the gate
   accepted. They now share one library function.
4. **The student commits.** Each of its 59 commits carries its own
   `Co-authored-by: qwen4-...` and `harness:` trailers, so attribution is per
   commit. Until this change the teacher committed everything, which is what held
   the ratio at 35:65.

## What is still wrong

**The ratio is 48:52, not 80:20.** The student overtook the teacher, which is
the mechanism working, but the target is not met. The teacher's 140M is
cumulative across twelve dispatches, six of which failed on teacher-caused
defects: a sed recipe that renamed `Vec::append`, contradictory briefs, an
unloaded model, and a 22.6M-token loop in a research task.

**Per-commit cost trailers are cumulative, not per-commit.** `token-usage.sh`
scopes from HEAD's timestamp, but HEAD is the commit being written, so each
trailer reports everything since the previous commit — near the whole session for
a long run. The figures climb monotonically (63.6M → 68.4M → 72.4M → 74.5M →
81.7M) because they are session totals, not commit costs. The ratio script sums
whole sessions, so it is unaffected; the per-commit files are wrong and that is
not yet fixed.

**Quality of the judgements varies.** `spell_entry_key` → `signifyMeaning_dictionaryEntry`
is correct. `entry_marker_key` → `read_dictionaryEntry_identifier` adds a verb to
a function that already takes a sentence and returns a key. The mechanical work —
both sites, one file, committed separately — is consistently right; the semantic
choices need a reader.

## Verification

Suite with the real volume: clean. Both byte-identity gates: pass. Working tree
clean. Every claim above came from a command in this session.
