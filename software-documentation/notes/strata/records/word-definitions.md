# Word definitions: blocked and dead-literal vocabulary

Documentation-only record for the definitions workstream (duty file:
`software-documentation/notes/strata/task-vocabulary-definitions.md`, human
decision 2026-12-12). For each word the rename loop declares BLOCKED or dead
literal, this file pins down what the **code** means by it, with evidence
citations (`file.rs:fn_name` under `crates/pyac/src`), the verdict history from
`records/auto-rename.tsv` and `teacher-handoff.md`, and the open question a
human vocabulary decision must settle. No code, dictionary, glyph, or volume
edits are made here; vocabulary invention remains a human decision.

Grounding data below was checked 2026-12-12 with
`pyac-dictionary grounding kwon …`: all eight words in this batch are
**un-grounded** except `language` (grounded via `byah`).

## pack

**Code sense.** Two senses share the token. (1) *Execution unit*: a bundle of
codelets (VLIW instructions) executed as one unit — `PyacPack`
(`lib.rs:PyacPack`, lib.rs:66) holds a format version plus the codelet list;
`encode_pack`/`decode_pack` (lib.rs:286/308) serialize the bundle to and from a
byte stream with a 32-byte front-matter header; `implement_cluster`
(`execution/pack.rs:14`; module doc: "Pack execution: a codelet stream in, a
list of values out") runs it, flat or split into programlet sections
(execution/pack.rs:3). (2) *Word-level packer*: `pack_words`/
`pack_sentence_words` (`data_arrangement_format.rs:264/341`) lay u16 words,
case boundaries, and raw-text quotes into codelet rows while encoding dictionary
sentences. The bench also writes pack files (`pyac-projection-bench.rs:182
authenticate_pack`, `:1083 rowwise_matrix_product_cluster`).

**Verdict history.** B8 (2026-12-09, `6c51ba5`) renamed pack→cluster in 14
funcs/19 files, grounding the codelet-group sense as `cluster` (`ksus`); 9
byte/value/hex packers skipped. C7: no path-1 candidate — every entry is a
physical container/animal/group/verb sense; the only computing-adjacent sense
is *format* (`hfam hsuf`), a different word. C35/C38/C57/C63 re-rejected pack
after family sweeps (only face-pack, hunting-pack, cigarette-pack, back-pack,
therapeutic-wrap-sheet). **C71 BLOCKED**: 7 sole carriers, ~25 family sweeps
confirmed all candidates physical/specific; logged as a legitimate finding
(task-file update `c81093f`). C72/C73/C78/C91/C93 carry "pack C71 BLOCKED
stands". Grounding CLI 2026-12-12: un-grounded.

**Open question.** Does the dictionary need a compound for "a bundle of codelets
packaged for execution" (the `PyacPack` sense)? B8's `cluster` (`ksus`) already
covers the codelet-group sense; the residual gap is the byte/value packer sense
(`pack_words`). Human decision: new entry/compound, or keep `pack` blocked and
route new names through `cluster` and packer-family words.

## compare

**Code sense.** A total-order comparison returning `std::cmp::Ordering`, used
for sorting and binary search over index keys and operation signatures —
relative **ORDER**, not likeness. Evidence: `compare_lookup`
(`index_adjustment/fourth_musical_interval.rs:262`) orders a `DirectIndexKey`
against a lookup needle (canonical/surface/source/operation variants) to drive
the index binary search; `compare_signatureMark` and
`compare_signatureMark_to_key` (`operation_signature.rs:206/216`) order an
`OperationSignature` by verb, then mood, then arguments; `compare_arguments`
(`operation_signature.rs:233`) is the argument-list comparator.

**Verdict history.** C68 rejected compare/liken (resemblance vs ordering).
C74/C77/C78/C79/C80/C84/C85 each rejected the compare family (liken, likening,
comparable-state, comparable-qualities, similarity-based-comparison, similarity
— all likeness senses against an Ordering need; "six runs standing" per C85).
**C86 BLOCKED** (`auto-rename.tsv`, handoff): all three sole carriers return
`std::cmp::Ordering`; every dictionary comparison sense is likeness/similarity;
gloss sweeps of order/arrange/rank/precede returned no ordering-compare verb;
renaming would be a render trap. Second BLOCKED after C71's `pack` — the
high-leverage board saturated. C91/C93 carry "pack/compare BLOCKED standing".
Grounding CLI 2026-12-12: un-grounded.

**Open question.** Does the dictionary need a verb/compound for "establish the
relative order of two keys for sorting or search" (the Ordering sense)? Until
then `compare` stays blocked; new code should avoid the token or route through
grounded words.

## rowwise

**Code sense.** Row-at-a-time iteration over a matrix in the projection bench:
`rowwise_matrix_product_cluster`/`_for_row`/`_batch_cluster`
(`pyac-projection-bench.rs:1083/1087/1115`) build a pack whose program takes a
selected row index and computes that row's product against the transposed
weight matrix (one output vector per row); `preparation_rowwise` (`:559`) and
the `prepare-rowwise`/`verify-rowwise` CLI arms (`:85/:135`) prepare and verify
it; `preparation_sweep` (`:629`) iterates rows. The token names the orientation
of the computation (per-row dot product), not a data structure.

**Verdict history.** C78 kept `preparation_rowwise`'s one violation (rowwise
ungrounded) while renaming `prepare` for token consistency. C79 recorded rowwise
as a dead literal. C87 rejected rowwise (dead literal; only quarrel/rowing/
horizontal-strip senses). C92 rejected rowwise on sense fit. C94 listed rowwise
among dead literals. C99 ruled out rowwise again. Grounding CLI 2026-12-12:
un-grounded.

**Open question.** Does the dictionary need a compound for "row-by-row / one row
at a time" (the orientation sense)? The surface `rowwise` does not exist, and
the row family was rejected (C87/C96). Human decision: new entry/compound, or
ban the token and describe row orientation with grounded words.

## programlet

**Code sense.** The VLIW program unit: a named routine/section of a pack —
"one ceremony's body, run over its own frame" (`execution/formal_event.rs:1`).
A programlet has its own working-storage bindings, frame stack, routine
directory, step budget, call depth, and dependency actions, as opposed to a flat
codelet stream (`execution/pack.rs:3`: "A pack is either flat or split into
programlet sections"). Evidence: `implement_sharedPossession_programlet_with_parallelism`
(`formal_event.rs:26`) discovers working storage, builds the routine directory,
and executes the programlet; `SemanticError` carries the Programlet* variants
(`semantic/misapprehension.rs:55-78`: MalformedProgramlet, ProgramletMismatch,
ProgramletFrameCapacity, ProgramletStepBudget, ProgramletCallDepth, …); the
core API is programlet-shaped (`lib.rs:369-398`, `formal_event.rs:40-127`:
`discover_programlet_working_storage`,
`build_programlet_routine_directory_words`,
`execute_numeric_programlet_at_*`, `plan_parallel_programlet_loop`).

**Verdict history.** C88 rejected programlet as a dead literal (alongside
bytes/indexed). C98 rejected programlet again (alongside scheduled/buffered/
etc., "dead literals"). Grounding CLI 2026-12-12: un-grounded — no entry carries
the surface `programlet`.

**Open question.** Does the dictionary need an entry for the VLIW routine/program
unit? `formal_event.rs` is already named after `sric` ("formal event"); a human
decision could ground the concept under `sric` or a new compound. Until then the
token is dead.

## locale

**Code sense.** The operating-system locale setting used to choose the
dictionary's display language when the caller names none: `locale_language`
(`bin/pyac.rs:305`) reads LC_ALL, then LC_MESSAGES, then LANG; strips the
encoding/`@` modifier; maps C/POSIX to "en"; and matches the result against the
languages the volume carries. The lookup path uses it when no explicit language
is given (`bin/pyac.rs:204-224`); the tutorial documents the priority
(`bin/pyac.rs:59-61`).

**Verdict history.** C97 rejected locale/candidates/feasibility/regions as dead
literals. Grounding CLI 2026-12-12: un-grounded.

**Open question.** Does the dictionary need an entry for "the system-environment
locale/language setting"? The code sense is a standard OS concept; the human
decision is whether to exempt or leave blocked. If grounded, it would be a new
entry for the OS-locale sense.

## scheduled

**Code sense.** Executed by the dependency scheduler: the probe fns
`implement_vector_dependency_probe_scheduled`
(`bin/pyac_dictionary/probes/dispatch.rs:458`) and `implement_scheduled_probe`
(`probes/codelets.rs:1189`) run a programlet through the core's dependency
executor, which dispatches actions in waves (`DependencyActionExecutor::
execute_wave`, `dispatch.rs:467`) instead of sequentially. The error messages
confirm the sense: "scheduled CPU vector result … does not match source order"
(`dispatch.rs:563`) compares the wave-dispatched result against the sequential
reference order; "scheduled return-layout probe unexpectedly succeeded"
(`codelets.rs:1239`). The token means "wave-dispatched by the dependency
scheduler", not time-based scheduling.

**Verdict history.** C98 rejected scheduled (no fitting entry) among its
rejections. Grounding CLI 2026-12-12: un-grounded. **Discrepancy flagged:** the
hot list in `gate-safe-names.md` cites `implement_scheduled_probe` as a
gate-passing example for execute→implement, but that identifier carries the
ungrounded token `scheduled`; noted for the teacher, no edit made here.

**Open question.** Does the dictionary need a word for "dispatching work in waves
by a scheduler" (the dependency-scheduler sense)? Alternatively the code sense
could be renamed to a grounded scheduler/wave word if one exists. Human decision.

## buffered

**Code sense.** A private predicate on the streaming window: `Window::buffered`
(`dictionary/vehicle_window.rs:56`) returns whether the reader's current position
falls inside the byte range currently held in the window's bounded buffer.
`read` uses it to decide whether to serve bytes from the buffer or refill
(`vehicle_window.rs:106/113`). Sense: "the data is already in the read-ahead
buffer; no syscall needed."

**Verdict history.** C13 rejected buffered as a grounding candidate ("no entry").
C98 rejected buffered again. Grounding CLI 2026-12-12: un-grounded.

**Open question.** Does the dictionary need a word for "held in a read-ahead
buffer"? C90's window→vehicleWindow candidate (`tlon twac`, "vehicle window")
covers the container, not the buffered-state predicate. Human decision.

## pyac

**Code sense.** Three uses of the token: (1) *dictionary language tag* —
`lookup_surface("pyac", &query)` (`bin/pyac.rs:215`): entries carry pyac-language
surface forms, and lookup prefers a pyac match before falling back to the locale
language. (2) *project/crate/binary name* — `crates/pyac`, bin `pyac`, and type
names `PyacPack`/`PyacError`/`PyacValue`/`PyacSectionResult`
(`lib.rs:66/76/119/139`), `PyacPackView` (`visual_aspect.rs:7`). (3) *identifier
token* — `glyph_pyac_parser` (`inspirational_source/arbitrary_sign.rs:200`),
`pyac_key_parser` (`bin/pyac_dictionary/lookup_dictionaryEntry.rs:11`),
`pyac_surface_words`/`orthodoxConforming_pyac_spelling`/`pyac_word_form_surface`
(`lookup_index.rs:58/90/162`), `decode_pyac_informationSource`
(`interpret.rs:152`).

**Dictionary data (`scripts/dict-view.sh language`, 2026-12-12).** The
dictionary carries: atom `pyac` — unique translation **linguistic-communication-
process** ("the cognitive processes involved in producing and understanding
linguistic communication"); `byah` — unique translation **language** ("(countable)
A body of words, and set of methods of combining them (called a grammar),
understood by a community and used as a form of communication"); and compounds
`hrep pyac` = nomenclature ("a system of words used to name things in a
particular discipline"), `hwus pyac` = song-text, `hsac pyac` = oral-communication
("(language) communication by word of mouth"). Grounding CLI 2026-12-12:
`language` is **grounded** (byah's unique translation); `pyac` is **un-grounded**
(no entry carries the unique translation "pyac"). Human insight (2026-12-12):
*"pyac means language technically"* — the dictionary data supports this: `pyac`
is the atom of linguistic communication, and `byah` is the atom whose unique
translation is literally "language". This is DATA for the pending exempt-vs-ground
decision; the decision itself stays human. No gate change, no exemption made.

**Verdict history.** C39/C64 set aside pyac as a type/project token with no clean
path; C68/C69/C70 confirmed the prior rejections; C72 recorded "u16/pyac
returned no dictionary entry (technical gap)". Handoff 2026-12-12: "pyac itself
stays flagged (project name, separate pending decision)"; the Rust exemption
(`293f900`) explicitly excludes pyac. Seven violations carry the token (handoff,
2026-12-12 ~06:15).

**Open question.** Exempt `pyac` from the gate as a project name (as Rust
vocabulary is exempt), or ground it: the atom `pyac` exists with unique
translation linguistic-communication-process, but the gate matches complete
unique translations, so grounding the token would require a dictionary decision
(a human decision, not a student edit). Also pending: whether the language-tag
use (`lookup_surface("pyac", …)`) should be treated differently from the
project-name use.