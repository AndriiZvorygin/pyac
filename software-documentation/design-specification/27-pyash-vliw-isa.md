# Pyash VLIW ISA and lowering contract

Status: normative encoding and semantic contract for the supported Pyash VLIW
subset. Implemented behavior and remaining gaps are tracked in
`documentation/reference/pyac-vliw-semantic-slices.md`. This specification
does not change the Pyash parser or sentence ABI.

## 1. Scope and authority

Pyash sentences and paragraphs are the canonical semantic IR. Source front
ends MUST lower to that IR; mood, verb, cases, values, and effects remain
authoritative after encoding. WordNet and SUMO links are catalog metadata, not
executable identity or semantics. The shared Rust runtime defines supported
VLIW behavior.

Encoding follows the legacy `lwonprom` repository at
`b6ef5eefcea4d10b5a0f09680976377ccfb28a35` (`documentation/encoding.tex`,
`documentation/vmOnOpenCL.tex`, `program/encoding.c`,
`program/translation.c`). No word allocation, extension bit, or executable
sidecar is added; unproven compatibility MUST be rejected. This contract
covers lowering, encoding, and execution. The searchable catalog and `.pyac`
container are specified in
[`pyac-vliw-database.md`](pyac-vliw-database.md); compiler
optimization, GPU runtime, host memory, and new Pyash commands are out of scope.

## 2. Terms

- **Sentence / paragraph:** the existing typed flat Pyash object / an ordered
  list of sentences.
- **Independent section:** a named top-level pure programlet delimited by
  `myocpfun`; sections share no writable state or implicit dependencies.
- **Semantic instruction:** a sentence with normalized read, write, control,
  and effect information.
- **Codelet / phrase:** a legacy 16-bit sequence for a clause (possibly
  multi-clause) / a case-value region marked by index bits.
- **HNUC:** current Pyash word/case identity validated by the compositional
  case inventory; it is not an older `lwonprom` phonological word number.
- **Canonical bytes:** exact little-endian encoded words in codelet order,
  without timestamps, addresses, paths, or runtime pointers.

## 3. Lowering pipeline

The required pipeline is:

```text
source language
  -> Pyash sentence/paragraph
  -> canonical sentence normalization
  -> legacy 16-bit word encoding
  -> 256-bit VLIW codelet(s)
  -> dependency-aware execution
```

The source front end MUST preserve semantic distinctions. A gloss, translation
pair, or pretty-printed sentence is not execution authority. Existing
translation pairs may provide a presentation or fallback surface, but a backend
MUST reject cases, types, mood, or values that the canonical sentence and legacy
word tables cannot represent. It MUST NOT drop fields, encode the whole sentence
as an opaque quote, or attach an executable sidecar.

Before encoding, normalization MUST:

1. validate the sentence shape and canonical case order;
2. resolve aliases to the current canonical Pyash case/HNUC identity;
3. preserve mood, verb, every case, value type, and paragraph order;
4. derive stable referential identities and read/write effects; and
5. reject an unknown, unassigned, conflicting, or unrepresentable identity.

The lowering result MUST be reproducible: equal canonical sentences and equal
compiler options produce equal words and equal bytes. Timestamps, hash-map
iteration order, memory addresses, worker IDs, and source-language spelling
MUST NOT affect the result.

## 4. Legacy word and codelet encoding

### 4.1 Word classes

Each legacy word is one unsigned 16-bit value. The old encoding packs
phonotactic word classes into the value: `CVT`, `CCVT`, `CVTC`, and `CCVTC`
(with the corresponding grammar/root denotations). The old table reserves
trigger values for short/long grammar and root denotations and for the quote
denote. The word table, including reserved and unused values, is normative;
an implementation MUST import or reproduce that table from the referenced
legacy source rather than assign values from the current Pyash vocabulary.

Quotes use a five-bit quote-denote and eleven-bit sort payload for region,
sequence, and scalar or vector width. Zero length denotes raw bytes; otherwise
length counts following 16-bit fields. The decoder MUST enforce type
compatibility; quotes cannot hide unrepresentable sentences.

Legacy quote sort 6 with four-byte scalar width encodes one IEEE-754 binary32
value. Its scalar quote header is `0xd01d`; the payload is two 16-bit words in
little-endian order (low word first). The current scalar-float implementation
accepts finite values only and rejects NaN and infinities. Arithmetic promotes
both scalar operands to binary32 when either operand requires the float sort;
`plus`, `subtract`, `multiply`, and `divide` execute with binary32 results.
Unsigned-16-only arithmetic keeps its existing integer behavior. Typed vector
quotes and their distinction from variable-length arrays are specified in
`28-pyash-vliw-targets.md`.

#### 4.1.2 Grammar versus root by glyph shape

Whether a spelling is a grammar word or a root word is decided algorithmically
by its glyph shape, not by an enumeration of words. The rule is the legacy C
`code_ACC_type` in `lwonprom/program/encoding.c`, reproduced in Rust as
`pyac_vliw_core::word_code::classify`:

| Glyph count | Shape | Class |
|---|---|---|
| 2-3 | any | short grammar |
| 4 | ends in `h` | long grammar |
| 4 | starts with `h` | short root |
| 4 | other | long root |
| 5 | starts with `h` | short root |
| 5 | ends in `h` | long grammar |
| 5 | other | long root |

The Rust `pyac::word_category` module delegates to this rule, so
`is_grammar_word` and `is_root_word` follow the structure of the Pyac spelling
rather than a hand-maintained list. A hand-picked list drifted from reality and
missed words such as `ca` (greeting particle) and `ci` (adjective former); the
shape rule classifies them correctly because they are two-glyph words.

This is distinct from the trailing-underscore convention in the dictionary,
where an English translation ending in `_` marks a grammatical lexeme for
linking purposes (see `software-documentation/design-specification/pyac-vliw-dictionary.md`). The underscore marks the
*English gloss* as grammatical; the glyph-shape rule classifies the *Pyac
spelling* at the codec level. Both are used, for different questions.

### 4.1.1 Numeric literal glyphs

Numbers are **not** carried in a `zi` frame; `zi` is for strings and binary. A
numeric literal is written with decimal digit words and a width word:

```text
do hyik tyut          uint16(12)     digit words in decimal reading order
do hyik fyih tyut     float16(1.2)   `fyih` separates the fractional part
tc6h do hyik tyut     int16(12)      `tc6h` marks the literal signed
```

The width word types the literal: `po` is 8-bit, `do` is 16-bit, `pu` is 32-bit,
and `tl6h` is 64-bit. A digit run reads in written order at the radix of the
active profile; the default is decimal, so `hyik tyut` is twelve, not base-six
eight. The digit vocabulary is `zron`, `hyik`, `tyut`, `tyin`, `ksas`, `hfak`,
`hlis`, `hsip`, `hwap`, `twun` for 0–9, with `htip` through `hpet` for 10–15 in a
hexadecimal or base-sixteen profile.

A vector literal is introduced by `ve` and emits a vector quote header, the count
when the header form needs it, and the lanes (a wide lane is little-endian, low
word first):

```text
ve 2 27403 27682        uint16 vector, 16-bit lanes
pu ve 2 27403 27682     uint32 vector
tc6h pu ve ...          int32 vector     `tc6h` marks it signed
fyih pu ve ...          float32 vector   `fyih` marks it float
```

The sort is 4 for unsigned, 5 for signed and 6 for float; the scalar width comes
from the same `po`/`do`/`pu`/`tl6h` words as scalars, defaulting to `do` (16-bit).
A vector of two, three, four, eight or sixteen lanes uses a fixed-thickness header
with no count; any other length uses the explicit-count header. This is the same
layout the dictionary writer's `vector_quote_word` produces.

The source form `quoted.<kind> ... .<kind>.quoted` delimits a payload and
annotates its kind. Preserve that kind as metadata outside the payload. A
non-default kind uses this paired `zi` frame:

```text
zi 0 tag [length-quote] [hash-quote] 0 payload 0 tag 0 zi
```

`zi` is the existing `quoted_` HNUC (`0x229E`). The complete typed tag is
framing metadata (not a quote sort) and is repeated unchanged at close. Optional
fields are typed quotes: none, payload length, or length then hash. Length is
an unsigned 16-bit number quote (`0x881D` plus word count); hash requires length.
Each quote header defines its extent.

Within the frame, zero words delimit the prefix, payload, and close; outside it,
zero retains its padding meaning. After `zi`, zero means padding and a nonzero
tag begins the frame. The payload uses its ordinary typed quote encoding; the
decoder follows declared extents, never scans payload for a tag, and validates
the optional length. A versioned profile MUST define the hash algorithm and
canonical bytes before producers emit hashes; until then, sentence decoding
rejects hash-bearing frames. Decoding restores the tag in `quoteKinds`. This
adds no quote sort or HNUC; flat v1 `.pyac` stores the frame in codelet words.

### 4.2 VLIW shape

The codelet is sixteen 16-bit words (256 bits / 32 bytes). It is an encoding
unit, not a bundle of parallel operations: the payload words carry one
sentence's quote data, cases, verb, and mood, and a codelet is fetched and
dispatched as a unit.

Its first word is the head/index. Bit 0 marks whether this codelet completes
the sentence. Bits 1..15 mark phrase-closing slots, where a phrase closes on a
case word or on the sentence's mood word. A slot is a boundary exactly when its
bit equals bit 0.

The head is the canonical field map. A decoder SHOULD derive phrase spans by
enumerating the boundary bits and reading each span at its offsets rather than
by walking the payload token by token. Both forms MUST produce the same fields,
verb span, mood, and error. Writers MUST set the boundary bits consistently
with the case and mood words they emit. Remaining words encode quote data,
cases, verb, mood, and zero tail padding.

Long paragraph quotes use the original Lwonprom blockquote framing: the
paragraph-letter quote has the legacy `L` flag and a 16-bit payload-word count.
Above 28 bytes, the indexed stream ends after its header/count and payload
occupies `ceil(payload_words / 16)` raw vectors (all 16 words are data). Final
padding is zero; the next vector resumes indexed encoding. The count defines
the raw extent. A decoder MUST skip exactly that many vectors and reject a
missing block or nonzero final padding. Short quotes stay inline.

Text source literals accept the readable `tyeh "..."` form with JSON escapes
(`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, and `\uXXXX`, including
valid surrogate pairs). The legacy `zi.kyit.<payload>.kyit.zi` form remains valid
with its existing escaping rules. Both source forms encode the same `0x0E1D`
text quote, UTF-16 unit count, and payload; `tyeh` is not an additional wire
word. The shorter spelling changes source size, not `.pyac` bytes.

The bounded VLIW runtime reads a text quote with `tyac` at Sequence-way
`atindex` (`pwoh`) and reports its code point as uint32. The `dvis lyan`
operation reports the number of Unicode code points as uint32. Combining marks
count separately. Wide text quotes use their declared UTF-16 extent to traverse
raw continuation codelets; invalid surrogate pairs and out-of-range indexes
return a malformed-value error.

Vector quote layout and continuation rules are defined in
`28-pyash-vliw-targets.md`.

The index has two required properties from the legacy VM:

- a completion bit indicates whether the current 16-word vector is the final
  part of a codelet; and
- phrase/mood marker bits identify phrase or mood words relative to that
  completion state.

For multi-vector values or clauses, the decoder collects vectors in order to
the final index and validates the flattened words. It MUST reject a missing
continuation, impossible boundary, nonzero unassigned tail, or invalid quote
length; it MUST NOT infer words from source text. Semantic adapters require a
sentence-specific golden fixture before execution.

A transport MAY batch codelets but MUST preserve their bytes and order.

### 4.2.1 Sentence field cases

The Rust sentence encoder and decoder accept the assigned case identities in
the twelve-context by three-axis compositional grid documented in
`pyac-vliw-dictionary.md`, along with established sentence and programlet-range
cases. Grid cells with the same grammatical case reuse one identity; all 36
canonical grid cells have assigned HNUCs. Each accepted case is a field boundary:
its preceding value words form one field, and the case word closes it. The
encoder and decoder share one case-role table, so every accepted identity has a
stable role bit and survives encode/decode unchanged. Programlet `fromindex`
and `toindex` bounds use the Sequence source (`jlah`) and destination (`fwuh`)
case identities. The Quantity, Limit, and Sequence contexts use their assigned
grammar words; source-gloss citations use Sequence-way case `pwoh` with a
zero-based row number.

The sentence representation still holds at most ten fields. A sentence with
more fields, an unrecognized case, an empty field, or a repeated case role is
rejected. Clause markers `la` and `ko` are parsed separately from field
boundaries; they do not increase the field count. This is case-word support in
the sentence codec, not a claim that every source-language construction has a
front end or semantic-role mapping.

When a dictionary key begins with a spelling that is also a case word, the
authored glyph declaration MUST use the `wo` word quote so the key remains data.
The quote is framing; it does not become part of the canonical key. The `jlah`,
`fwuh`, `srah`, and `tloh` entries exercise this rule because they are Sequence
source, Sequence destination, Time destination, and Quantity multiplicative
cases. The published volume is rebuilt from the quoted source and remains
byte-identical to the compiler output.

### 4.3 Compatibility table

An implementation MUST carry an auditable compatibility table with, at
minimum:

| semantic item | required mapping |
| --- | --- |
| current Pyash canonical HNUC/case | exact legacy word identity and word class |
| mood and verb | exact legacy grammar/command identity |
| typed literal | quote sort, length, and field sequence |
| unsupported/unassigned item | explicit rejection reason |

The table is a compatibility artifact, not a place to allocate new IDs. Until
the mapping is proven for an item, that item is unsupported by the VLIW
backend even if it can be printed as readable Pyash.

## 5.1 Runtime signature dispatch

Dispatch has two levels. The sentence mood selects a class table; within the
class, the key is the ordered be-verb HNUCs plus grammatical-case/noun-class
pairs sorted by unsigned HNUC. At the runtime layer each noun class is encoded
as a value-type descriptor that also carries quote sort, scalar width, and
scalar/vector form.

Level one is the six moods:

| mood | class | phase |
| --- | --- | --- |
| `def` | definition | pack load |
| `prah` | definition close, invocation close | load and frame exit |
| `ya` | static declaration | load and frame setup |
| `do` | execution | run loop |
| `then` | conditional control | within one sentence |
| `ret` | return control | run loop |

`def` never executes; a run loop that reaches it rejects the sentence. `prah`
closes a definition at load and an invoked frame at run time. It is a bare
sentence with no attached subject or verb. `ya` initializes declarations and
frame slots. Only the `do` class is consulted for execution. The separate
independent-section format uses a named `myoc pfun prah` boundary; that is not a
ceremony close.

Level two is keyed by verb. The execution (`do`) key is ordered be-verb HNUCs
plus `(case, noun-class)` pairs sorted by unsigned HNUC, so case source order
does not affect lookup. Mood is not part of that key because the class is
already selected; literals and payload values are excluded. The reference
dictionary's mood-qualified operation key is the flattened global view across
all classes, of which the `do` table is a projection.

Dispatch MUST use numeric data, select at most one handler, and reject
unsupported signatures without fallback. A handler MAY be a routine body
defined earlier in the same programlet, so the execution model is threaded code
plus signature matching rather than a fixed set of opcodes. Structural values
MUST validate framing first. See
[implementation details](pyac-vliw-semantic-slices.md#runtime-signature-dispatch).

### 5.1.1 Revision

Within one programlet, a later definition with an equal signature key
supersedes an earlier one. Decoders MUST resolve the collision by definition
order and MUST NOT reject it. The directory may stay sorted for comparison, but
the winner is the latest definition, not an error.

Status: implemented. The Rust routine directory compacts equal signature keys to
the latest definition, so a later definition replaces an earlier one. The
historical JavaScript interpreter also applies latest-wins, with a warning
(`02-core-execution.md`); that agreement is incidental, not the authority.

## 5.2 General execution contract

Status: partially implemented. The Rust core still uses a program counter and
bounded call stack for general programlet execution. Its V1 dependency worker
executes the recognized flat local-action subset through a ready-work queue;
the unrestricted model described below remains a target and must not be
conflated with that bounded implementation.

Instructions carry numbered input/output references, fulfillment state, and
working-memory locations, and identify reads and writes. Each dependency region
MUST have at most one writer per reference; decoders MUST reject conflicts
unless the sentence defines an ordered effect.

Inputs and control conditions MUST be fulfilled before execution. Executors
MAY reorder independent work but MUST preserve dependencies, single-writer
rules, observable side-effect order, and paragraph/codelet boundaries. Workers
synchronize at evaluation boundaries before exposing values to dependent
codelets.

The execution model has:

- immutable codelet storage;
- working/output storage addressed by stable references;
- a ready-work queue rather than a mandatory program counter;
- worker-local call-frame stacks; and
- completion history sufficient to diagnose or replay codelets.

Branches write conditions/references that dependent clauses await; rejoins MUST
use explicit dependencies or call boundaries. Static loops repeat codelets;
dynamic loops require an explicit continuation/jump reference and bounded
termination. Calls enqueue a local frame and rejoin after declared outputs are
fulfilled; parallel execution requires proven independence.

### 5.2.1 Bounded parallel paragraph form

The V1 parallel path accepts a flat action list followed by one terminal
`fe` sentence with one nominative result and the paragraph close. This keeps
the routine boundary and return value decidable before actions start. A
Perlative (`lwah`) field on an action names a shared logical route, **channel**
Pyac `dwac hl6n` (OEWN `n:06271913-n`, “a means of communication or access”).
Actions that resolve to the same binding are ordered by codelet position;
actions on different bindings remain eligible for the same wave. The CPU and
CUDA dependency-wave paths implement this form. A Perlative route reference is
tracked as a channel identity only; it is not also a data read. Other cases
retain their operation-specific read/write meanings.

For Sequence-way `atindex` (`pwoh`), a literal index contributes sentence
context without a binding dependency. If the field names a binding, it is a
read and participates in dependency ordering. An unrecognized value form makes
the action ineligible for this bounded scheduler.

The Rust V1 dependency-scheduled executor validates the complete return layout
before it executes any action. Multiple `fe` sentences return `klok hwit`
(`ERROR_EXCESS_RETURN`); a missing, malformed, or nonterminal return returns
`pret hwit` (`ERROR_INADEQUATE_RETURN`). Each code is two packed 16-bit Pyac
words in the existing 32-bit result error field, with the first word in the
high half. It does not silently fall back to sequential execution for an
invalid V1 return layout. The source-order reference API remains available for
CPU equivalence checks.

The recognized action subset includes local scalar actions and inline float32
or float64 vector actions of up to 16 lanes. Vector operands use their normal
Pyash cases: `source` plus `comitative` for binary operations, `source` plus
`comitative` for vector-by-scalar operations, and `source` for exponential;
each writes its typed `destination`. It schedules `plus`, elementwise maximum
(`gjat bwit`), elementwise minimum (`psec bwit`), scalar `multiply`,
`subtract`, `divide`, and `exponential`. The executor captures operands from
the resolved frame before dispatch and commits the result to the declared
destination slot. This path uses the dependency worker; the separate lane
worker remains the path for standalone vector actions and wider existing vector
operations. Storage-backed, oversized, aliased, or otherwise unrecognized
forms stay on their existing interpreter path. Dynamic producers, arbitrary
control flow, and a general ready-work queue for every programlet are not
implemented.

The graph's version edges also order vector writes that target the same local
slot: a successor is dispatched after its predecessor's result has been
committed. A region may contain one eligible vector action alongside scalar
actions; a lone action still uses the existing single-action path.

The same representation applies to every runtime cause in the result field.
These are complete labels, not bit flags: when a reduction propagates a cause,
it preserves the first nonzero label instead of combining labels with a bitwise
operation.

| Runtime cause | Pyac label |
| --- | --- |
| Unsupported runtime form | `hput kruk` |
| Division by zero | `dvis zron` |
| Malformed value or programlet | `hwot hfam` |
| Incompatible vector lane extents | `dlek gjat` |
| Unsupported conditional branch | `gyot crac` |
| Frame capacity exceeded | `tram hkot` |
| Write to a constant | `htem hnuc` |
| Execution step budget exhausted | `tyis bjet` |
| Routine or section capacity exceeded | `hrom hkot` |
| Call depth exceeded | `hrom kcin` |
| Non-finite floating-point value | `hlin bwit` |
| Fixed-point result outside its domain | `hgot hnuc` |
| Duplicate operation signature | `nyis hkup` |
| Excess return | `klok hwit` |
| Inadequate return | `pret hwit` |

### IWSP float-vector compositions

These are ordinary typed sentences, with no transformer-specific opcodes. See
[the target contract](28-pyash-vliw-targets.md) for `kl6m psas` and `gjat
bwit`. Dot product preserves precision and accepts equal, non-empty, finite
float32 or float64 inputs. Maximum with a comitative vector is elementwise,
requires matching width and precision, and retains the source lane on ties. The
compound `psec bwit` means minimum. With a second vector in the comitative
case (`mwah`), it applies elementwise minimum with the same width, precision,
and left-lane tie rules. Without a comitative vector, maximum and minimum
reduce the source vector to one scalar; argmax and argmin return the first
matching index.

`dwic kwap` returns `sqrt(variance + epsilon)` at the input float width;
epsilon defaults to zero. Both inputs MUST be finite, non-negative, and the
same width. Negative values return the shared float-domain error. LayerNorm is
composable from these primitives and ordinary vector operations; it adds no
fused opcode.

### Indexed counted-array read

The `tyac` read sentence retrieves the element at the requested index from a
counted uint16 quote or a type-6 float32 quote; float64 is available when the
build enables `shader-f64`. The collection uses the perlative case `lwah`
(`0x495f`); the zero-based element index uses the locative case `lwoh`
(`0x615f`). It returns the indexed scalar without copying a wide quote into a
programlet-local vector. The count may be 1 through 65,535. Ordinary float
vector locals and elementwise arithmetic remain limited to 16 lanes. The
`kl6m psas` dot-product reduction can read a counted float quote up to 65,535
lanes directly, without copying it into a local vector. Programlet u16 vectors
can hold up to 32 values, matching the fixed `CoreResult` word capacity; this
does not provide arbitrary-length sequence results.

`tyac` reads an item at a specified index. `kcut` means choosing among
alternatives.

### Programlet working output arrays

A single programlet may declare a mutable float32 vector using the existing
variable-declaration sentence. The Nominative field is the typed name
`fyih pu ve gi <name>`; the Instrumental field is a `number` quote giving the
lane count (1 through 65,535). The declaration uses the native type words and
does not wrap them in a text quote or a `zi` frame. Declarations up to 16 lanes
use the ordinary local vector slots; wider declarations bind a zero-initialized,
invocation-owned working-storage region. This widens the backing array, not the
local-vector or elementwise operation limits.

`kl6m psas` may write its scalar result into one destination lane with the
existing `to` destination and `at` Locative field. In a bounded programlet
loop, the current index is `this` in Genitive followed by Sequence-source
`fromindex` in Genitive and the numeric type. For example, the projection body
uses the named input as its left operand, the selected row of a named rank-two
weight section as its right operand, and writes to the output at the current
loop index. The matrix concept is `zric hwet` (mathematical matrix; Open English
WordNet 2025 `n:08284561-n`); its row selection and output lane use the same
loop index.

The same dot-product sentence also supports row-wise matrix products. For
`C = A·B`, store `Bᵀ` as a row-major section of shape `n×k`. Each programlet
call selects one row of rank-two `A` with the Sequence-way `atindex` case
(`pwoh`, HNUC `0x6127`), then the counted loop selects rows of `Bᵀ` with its
Locative index and writes the `n` output lanes. Both selected rows must have
the same inner width. The matrix concept is `zric hwet` (mathematical matrix;
Open English WordNet 2025 `n:08284561-n`). This row-wise form uses float32
operands and returns a float32 vector in working storage, up to 65,535 lanes; a
768-lane projection fits. The caller may invoke the programlet once for each
row of `A`.

Returning the declared wide vector yields a storage reference: the binding
index and declared length identify the completed output in caller-owned working
storage. The CPU API and CUDA worker resolve that reference to a float32 vector
for the caller. The GPU kernel receives separate immutable storage descriptors
and mutable working-storage descriptors/payload; it does not write into the
pack's immutable sections.

The host CPU and CUDA worker have a narrow parallel fast path for this counted
loop. Before dispatch, the shared Rust core analyzer derives reference reads
and writes from the parsed case roles and operation signature. Sequence-source `fromindex` and
Sequence-destination `toindex` are loop-register reads; `DESTINATION` is the
output, and the current loop index in `LOCATIVE` qualifies its lane. The path
is admitted only when the body is a single dot-product store to that distinct
lane, reads do not alias the output, and the declared loop bounds fit the
output. Each host worker or CUDA thread runs the same Rust interpreter for a
selected iteration; the host gives each worker private working storage and
collects its disjoint output lanes. All other forms continue through the
sequential programlet interpreter. This does not yet implement the general
ready-work queue in §5.2. CPU equivalence tests and GPU parity measurements are
in the [verification ledger](rust-vliw-verification-ledger.md).

### Independent named sections

A packet MAY contain as many independent sections as its section metadata and
available memory can represent. The scanner receives caller-sized output and
duplicate-name workspaces; section ordinals use `u32` at the device boundary.
Each section is
delimited by matching `myocpfun def` and `myocpfun prah` sentences with the
same `su name`. Names MUST be unique, HNUC-encodable, and at most eight HNUC
words. Each body MUST
be a valid pure programlet and MUST neither access another section's local
state nor depend on another section. Boundaries use ordinary codelets in the
flat v1 stream and add no container table or codelet limit; packet and step
budgets still apply. CUDA launches one grid for the complete packet. Up to 256
blocks each own a reusable interpreter frame and stride across later section
ordinals, so the packet limit is independent of the device frame pool size.
Executors MAY complete sections in any order and
return results in completion order; callers identify them by source ordinal and
name.
The JavaScript interpreter completes in source order; Rust may differ.

### Inline immutable storage sections

A v1 pack MAY end with immutable storage sections declared by the existing
`pfun myoc` verb:

```text
exists su name weights from filename "weights.bin"
  by ve num <length-low-u16> <length-high-u16>
  as fyih pu with ve num <rows> <columns> be pfun myoc ya
```

`from filename` is a compile-time locator and is omitted from the descriptor.
The two `by` words encode the exact uint32 byte length, low word first.
`with ve num` has one to eight positive uint16 dimensions whose product times
the element width MUST equal that length. Numeric-family storage widths are
`paucal_number_` 8, `number_` 16, `plural_number_` 32, and `multal_number_`
64 bits; floating-point storage uses `fyih` plus its width word (`pu` for
float32, `tl6h` for float64).

Executable sentences MUST precede storage sections. Each descriptor is
encoded as ordinary sentence codelets, followed by `ceil(byteLength / 32)`
payload codelets containing the exact little-endian bytes. Only final-codelet
padding is permitted, and it MUST be zero. The 32-byte v1 header is one codelet
encoding `pyac na do hyik mwah hyif hwus li`; the codelet count is derived from
the file length and includes descriptors and payload. A pack's payload length
MUST be an exact multiple of the 32-byte codelet size. Readers
MUST recognize the complete section signature and declared extent, validate
unique names, dimensions, widths, byte lengths, and padding, and skip payload
without treating it as instructions. GPU consumers bind validated payloads
read-only; rank-two float storage is row-major, with dimensions matching the
stored element count. Allocation failures are errors, never a backend fallback.
These named sections are directly addressable by executable sentences: a
rank-one section can be named as a vector operand, and `kl6m psas` accepts a
rank-two section with a Locative row index. No explicit copy/load instruction
is required. This is named-vector and row access, not general tensor indexing.

### Payload-backed embedding-row view

A `tsoc hsat` sentence may bind one row of an immutable file-backed rank-two
float32/float64 section as a named vector:

```pya
from name pset gjat at num 1 to name lyac dlek be tsoc hsat do
ob name hwas by name lyac dlek be kl6m psas do
```

Its signature is `SOURCE name`, `DESTINATION name`, `LOCATIVE uint16|name`,
and `do`. A literal uint16 selects a zero-based row; a named selector reads
one uint16 from immutable rank-one `number_` storage. Add Sequence-source
`fromindex uint16` to select a zero-based position in that named sequence:

```pya
from name pset gjat at name lwat txik fromindex num 0 to name lyac dlek be tsoc hsat do
```

It is zero-copy. Invalid selectors or storage fail. Resolution scans prior
groups without an index or copy. IDs are supplied; text tokenization and
word-sense disambiguation remain separate.

### Pyash VLIW authentication sentence

Binary Housekeeper upload concatenates two legacy Housekeeper transport frames:
an authentication sentence followed by a frame carrying the exact canonical job
pack. The sentence is:

```text
su name identity ob text "<username>"
  from text "<host-id>" to text "<handle-id>"
  at ve num <8 uint16 nonce words>
  with ve num <16 uint16 SHA-256 words>
  by ve num <16 uint16 HMAC-SHA-256 words> be handshake do
```

Words encode little-endian values. HMAC-SHA-256 covers the UTF-8 bytes of
`pyac-vliw-upload-v1\0<username>\0<host-id>\0<nonce-hex>\0<handle-id>\0<job-sha256-hex>`
using the key in machine-local `configure/secret.pya`; the job digest covers
the complete following transport frame. The key is declared by `exists su name gpu
authentication key ob text "<secret>" be text ya`. Receivers validate both
frame boundaries, the identity sentence, digest, and HMAC before queue
admission. The second frame's payload is the canonical `.pyac` pack, including
its sentence header. The Rust worker removes the legacy outer transport frame
and validates that inner pack; the transport magic is not part of `.pyac` and
never reaches execution. The client posts raw concatenated bytes to `/submit-pyac` as
`application/vnd.pyac-vliw-upload`, without JSON or Base64. Housekeeper stores
the verified pack by content hash and forwards raw bytes to the resident Rust
runtime; peers verify the shared-secret signature independently. Queue status
uses the existing JSON control API.

### Hosted PyashForth memory profile

Hosted JavaScript programlet v1 admits invocation-local unsigned 16-bit numeric
slots declared before actions:

```text
exists su name count ob num 0 as name variable be number ya
exists su name limit ob num 5 as name permanently number be number ya
```

`variable` slots accept typed `to name num` writes; `permanently number`
slots are read-only. Each invocation gets a fresh frame, discarded on return;
initializers are the declaration's `ob num` values. Unsupported declarations,
slot types, and allocation forms fail explicitly. This slice adds no `.pyac`
section or program-wide state. Logical pages and quoted-payload initialization
remain future work.

The executor MUST report malformed codelets, unfulfilled dependencies,
duplicate writers, invalid types, and unsupported effects as failures, never
as a different successful sentence.

## Target companion

Target capability selection, dot product (`kl6m psas`), exact-match count
(`pluk tlas`), backend lowering, and compatibility examples are normative in
[Pyash VLIW targets and compatibility](28-pyash-vliw-targets.md).
