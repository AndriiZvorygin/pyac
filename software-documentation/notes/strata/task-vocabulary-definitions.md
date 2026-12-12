# Task: define the blocked and dead-literal words

*Cross-session repertoire duty file (human decision 2026-12-12). The teacher
refreshes this file before every dispatch; its git history is the record of which
version each run used.*

You are the student. Repo: `/home/htaf/pyac/pyac`. This is a **documentation-only**
workstream: you do not rename code, do not touch the dictionary, the glyph source
(`kwon/*.pya`), or the volume. Vocabulary invention remains a human decision.

## Why this workstream exists

The rename loop declares words **BLOCKED** (the dictionary carries no sense that
matches the code) or **dead literal** (the dictionary carries no entry for the
surface at all): `pack`, `compare`, `rowwise`, `programlet`, `locale`,
`scheduled`, `buffered`, … Human feedback (2026-12-12): *"it's not clear at all
what they mean."* So this workstream writes, for each such word, a definition of
what the **code** actually means by it — grounded in evidence from the codebase —
so that:

1. future runs stop re-deriving the same dead ends, and
2. human vocabulary decisions (new entries / compounds) have a clear target sense.

## What you do

1. Take the word batch assigned by the teacher (initial list below).
2. For each word:
   - `grep -rn` the token across `crates/pyac/src` (identifiers carrying it);
   - read those function bodies, doc comments, and call sites;
   - pin down the sense the code embodies (1–3 sentences, plain English).
3. Write one entry per word into
   `software-documentation/notes/strata/records/word-definitions.md`
   (create if absent; keep the file under 16 KB — split by letter if it grows):
   - **word** — the token as it appears in code;
   - **code sense** — what the code means by it, with evidence (`file.rs:fn_name`
     citations, at least two per word where they exist);
   - **verdict history** — which run declared it BLOCKED / dead literal, with the
     cited near-miss candidates from `records/auto-rename.tsv` or run reports;
   - **open question** — what a human vocabulary decision would need to settle
     (e.g. "does the dictionary need a compound for X?").
4. Update the blocked-terms section of `skills/pyac-vocabulary/gate-safe-names.md`
   so each word there points at its entry in the definitions record.

## Hard constraints

- No edits to dictionary, `kwon/*.pya`, volume, or code identifiers.
- Commit trailers: `Co-authored-by: qwen4-35b-a3b-ud-iq4-xs` + `harness: deepseek`.
  Do NOT write `Signed-off-by` or `teacher-tokens` (teacher's).
- Stage only your record files — never `git add -A`.
- Do not run `cargo fmt --all`; this workstream touches no code.

## Initial word batch (teacher may re-batch per dispatch)

- `pack` — C71 BLOCKED (codelets grouped into a storage group?)
- `compare` — C86 BLOCKED (std::cmp::Ordering-adjacent?)
- `rowwise` — dead literal (row-orientation probes?)
- `programlet` — dead literal (the VLIW program unit?)
- `locale` — dead literal
- `scheduled`, `buffered` — dead literals
- `pyac` — project name; human insight 2026-12-12: *"pyac means language
  technically."* Document the code's usage of the `pyac` token; whether to exempt
  or ground it stays a human decision.

Report to the lead: CHOICE (batch), DOES (entries written + evidence quality),
FIT/GATE (n/a — no gate run; confirm no code/dictionary edits).