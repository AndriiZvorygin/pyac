# Pyac VLIW Multilingual Dictionary

Status: Rust writes dictionary profile v5. The `.pyac` volume holds the profile
and entries; its digest-bound `.idx.pyac` companion holds all lookup indexes.
V4 remains readable with its in-band indexes, and v2/v3 remain readable through
their seek-and-scan compatibility path.

The accepted-vocabulary source is published in
`dictionary/reference.en.pya`; its source marker remains profile v3 for the
established entry-record grammar. Rust compiles it into
`dictionary/reference.pyac` and writes the derived index to
`dictionary/reference.idx.pyac`. The volume contains 64,599 entries. This
snapshot includes 7,084 promoted SUMO source links (5,658 `superclass-of` and
1,426 `equivalent-to`). The previously documented 3,363-key regeneration gate
described an older snapshot; the accepted source has since been regenerated.
The separate six-entry `english-core` volume remains a small example fixture.

The Rust library writer accepts optional already-lowered native definition
codelets and exact source glosses. The profile organizes a searchable,
multilingual dictionary as ordinary Pyash sentences encoded in the existing
`.pyac` VLIW format.

## 1. Design boundary

The outer container remains the `.pyac` v1 format: one 32-byte header sentence
followed by a flat, ordered stream of sixteen-word codelets. The v5 volume holds
the profile sentences and entries. It has no table of contents or lookup
indexes. The companion holds only derived indexes and names its exact volume by
SHA-256 digest; it does not contain dictionary truth. There is no binary
directory or opaque JSON record payload.

The first profile sentence identifies the dictionary with the Pyac key
`lyin kwon` (`n:06639023` in WordNet 3.0, crosswalked to `n:06651548-n` in Open
English WordNet 2025): a machine-readable version of a standard dictionary. Its
`ob` text labels the concrete volume kind, such as `English Pyash dictionary`
or `Chinese Pyash dictionary`:

```text
su name lyin kwon ob text "English Pyash dictionary" be text ya
```

The volume is read as dictionary data; lookup does not execute its declarative
definition sentences. An optional program link is a separate record and is
never followed by a dictionary lookup as an invocation.

The profile uses existing sentence, typed-value, quote, and codelet rules from
the [VLIW ISA](27-pyash-vliw-isa.md). Its records are declarative VLIW
sentences.

## 2. Volume layout

After the pack header, codelets appear in this order:

1. profile marker;
2. profile metadata, including title, revision, supported language tags, and
   entry count;
3. dictionary entries, ordered by their canonical Pyac key.

Each entry begins with a key-bearing `entry` sentence, then its lexical forms,
source links, glosses, component references, operation signatures, and optional
native definition sentences. The start sentence states which key follows and
lets a reader scan entry boundaries without an index. V5 has no TOC: the entries
section begins after profile metadata and ends at the pack's actual file length.

Entries are sorted by the unsigned numeric HNUC sequence of the exact canonical
Pyac key in the `su` case, lexicographically, with a shorter prefix first. The
sequence itself is the identity; no separate entry ID participates in sorting
or lookup.

V4 volumes retain their fixed-ordinal TOC and in-band indexes. V5 derives the
entries range from the profile metadata boundary and actual file length. V2/v3
compatibility uses the legacy sixteen-word raw text payload and query-time
seek-and-scan.

## 3. Entry identity and terminology

The canonical Pyac key is the identity of one meaning. It is the exact
canonical atom or compound sequence in the entry's `su` case, represented by
its HNUC sequence. Each key occurs once in the dictionary and denotes exactly
one Pyash meaning. When linked to WordNet, it identifies one synset sense;
versioned crosswalk identifiers may coexist only when they refer to that same
sense. A genuinely different sense must have a different Pyac key; do not put
multiple senses under one key or introduce a second concept ID as the primary
identity.

| Term | Meaning |
| --- | --- |
| Pyac key | The canonical atom or compound in `su`; the unique identity of one meaning. |
| Dictionary entry | The paragraph or map keyed by that Pyac key. It contains lexical forms, exact source links and glosses, optional native Pyash definition sentences, component references, and optional program links. |
| Lexical form | A language-tagged written or spoken form, including its exact surface, normalized lookup form, variants, and morphology. It is lookup data inside an entry, not the entry's identity. |
| Source link | A versioned external identifier and explicit mapping relation, such as a WordNet synset, COW record, or SUMO concept. Links document correspondence; they do not add another meaning to the key. |
| Interim definition | The exact gloss from the linked WordNet sense. It is displayed as a source-derived definition until a native Pyash definition is available. |
| Native definition | The canonical Pyash sentence paragraph in the entry. It is the compositional Pyash definition when present; its absence does not make the entry unavailable. |

A language-plus-surface lookup may return multiple Pyac keys. This represents
homographs or polysemy as separate sense-specific entries; the reader MUST
return all matching keys rather than silently selecting one. One key may have
lexical forms in many languages, all resolving to that entry's exact linked
sense and its interim or native definition.

For example, the English surface `mapping` can index both `pwak hnuc`, linked
to the mathematical function/map sense, and `tcas hjom`, linked to the
chromosome-mapping sense. These are different Pyac keys because they identify
different meanings; a surface lookup returns both, while a WordNet lookup by
exact version and synset selects the corresponding one.

For programming-oriented English display, the bare term `map` denotes the
mathematical function sense (`pwak hnuc`, `n:13806028-n`). Other meanings use
an explicit English compound when needed to disambiguate. For example,
`chromosome mapping` (`tcas hjom`, `n:01026585-n`). This display convention
does not collapse senses: if a lexical surface is shared, exact surface lookup
still returns every linked Pyac key.

Each volume declares its language identifiers and normalization policy in
ordinary VLIW sentences. The source surface is retained exactly. A normalized
surface is an explicit lookup value; case folding, transliteration, or other
aliases are represented as additional indexed forms rather than guessed by
the reader. The initial lookup contract is exact language-plus-normalized-form
matching, with no fuzzy or model-selected fallback.

The Pyac key itself identifies the entry; a second arbitrary concept or entry
ID is unnecessary. External database identifiers remain quoted data inside
VLIW source-link sentences. Version-specific identifiers, such as WordNet
3.0 and 3.1 crosswalk targets, may both be recorded when they refer to the
same keyed meaning. SUMO and other ontology links may have distinct explicit
mapping relations. Conflicting WordNet senses under one key are a curation
error, not a reason to give that key multiple meanings.

### Derived dictionary views

The multilingual reference volume is the canonical source. A language- or
task-specific dictionary is a deterministic projection of that volume, not a
separately authored truth. A projection retains canonical Pyac keys,
definitions, source links, and provenance for selected entries; it includes
the transitive closure of definition references, then rebuilds its companion
lookup index. A translated definition is included only when separately
authored and linked as a language-specific definition record.

## 4. Lookup indexes

Profile v5 stores indexes in a companion whose path replaces the volume
extension with `.idx.pyac` (for example, `reference.pyac` pairs with
`reference.idx.pyac`). It is an ordinary `.pyac` pack. Its first sentence stores
the SHA-256 digest of the complete volume; canonical, surface, source, and
operation-signature rows follow.

Canonical rows map each Pyac key to its entry start. Surface, source, and
operation rows map their complete search key to a posting list of canonical
Pyac keys. Each key in a posting list has a length prefix, so a list can contain
multiple keys and multiword keys without ambiguity. Long rows continue across
codelets. The companion is rebuilt from the volume whenever it is missing or
its digest does not match.

`DictionaryFileReader::open(source)` stays generic and does not access a
companion. It can read entries by key by scanning the volume; form, source, and
operation lookups return `MissingIndex`. Path-based consumers use
`DictionaryFileReader::open_with_index(path)`, which validates the digest and
rebuilds a missing or stale companion beside the volume. V4 keeps its existing
in-band lookup path.

The source surface is retained exactly. The companion derives its lookup key
from the current surface normalized to NFC, so directly editing that text does
not depend on a cached normalized field remaining synchronized. Case folding,
transliteration, or other aliases are represented as additional lexical forms;
the reader does not guess them.

## 5. Definition paragraphs and program links

An interim definition is the exact gloss attached to one of the entry's linked
WordNet synsets, stored as quoted source data together with its language,
dataset, release, and identifier. The source link and gloss must agree exactly.
This gives every linked sense a readable definition while the vocabulary is
still being built. A native Pyash definition is semantic Pyash sentences, not
an English gloss blob, JSON description, or executable code hidden in a
quote. It is lowered through the ordinary sentence-to-VLIW path and remains
printable as Pyash. A native definition may express its meaning through other
defined meanings; references use their canonical Pyac keys and must resolve
within the volume or an explicitly declared linked dictionary volume.

An entry may separately link to a pure VLIW programlet that demonstrates or
computes an operational interpretation. This link does not replace the
definition, change the Pyac key, or make lookup execute code. The programlet
follows the independent-section and execution contract in the VLIW ISA and is
invoked only through an explicit program-execution request.

## 6. Vocabulary evidence and curation status

These local Kwon results establish the Pyac concepts used by the profile and
record signatures. In the vocabulary workflow, `accepted-llm` means the
compound passed the LLM-review acceptance step; it is distinct from
`accepted-curated`, and is not merely an unreviewed suggestion. The status
preserves provenance: model acceptance is not the same provenance as curated
acceptance.

| Dictionary role | WordNet / crosswalk sense | Current Pyash candidate/status |
| --- | --- | --- |
| Book/compilation | `n:06649049-n`, compilation of known facts | `lwat hpuk`, accepted-LLM. |
| Contents / table of contents | `n:06501650-n`, list of divisions and their locations | `dvis hnok`, accepted-LLM. |
| Alphabetical index | `n:06503777-n`, alphabetical listing of names and topics | `lwat txik`, accepted-LLM. |
| Dictionary entry | WordNet 3.0 `n:06300823` -> Open English WordNet 2025 `n:06311813-n`; the entry in a dictionary of information about a word. | `tlat kwon`, accepted-LLM. |
| General written-record entry | `n:06515715-n`, an item inserted in a written record | `nyit lwat`, accepted-LLM. |
| Word definition | `n:06757091-n`, concise explanation of a word's meaning | `pcat nyif`, accepted-LLM. |
| Mathematical map / function | WordNet 3.0 `n:13783816` -> Open English WordNet 2025 `n:13806028-n`; a single-valued mathematical relation from domain elements to range elements. | `pwak hnuc`, linked compound, accepted-LLM. |
| Chromosome mapping | WordNet 3.0 `n:01024643` -> Open English WordNet 2025 `n:01026585-n`; the process of locating genes on a chromosome. | `tcas hjom`, linked compound, accepted-LLM. |
| General dictionary | Open English WordNet 2025 `n:06430544-n`, a reference book containing an alphabetical list of words and information about them. | `kwon`, existing lexical atom. |
| Machine-readable dictionary profile | WordNet 3.0 `n:06639023` -> Open English WordNet 2025 `n:06651548-n`, a machine-readable version of a standard dictionary. | `lyin kwon`, the profile marker subject. Its `ob` text gives the concrete kind, such as `English Pyash dictionary`. |
| Normalization policy | Open English WordNet 2025 `n:05910115-n`; a plan of action adopted by an individual or group. | `trec kfan`, accepted-LLM. The selected normalization algorithm is stored as exact quoted policy data; it is not inferred from this concept. |
| Data | WordNet 3.0 `n:08462320` -> Open English WordNet 2025 `n:08479331-n`; a collection of facts from which conclusions may be drawn. | `drut hnuc`, accepted-LLM. Dataset names and release labels remain exact quoted source data; no dataset compound is required. |
| Identifier | WordNet 3.0 `n:07270601` -> Open English WordNet 2025 `n:07285306-n`; a symbol that establishes the identity of what bears it. | `hdiftyec`, confirmed for this schema by the user; external identifier values remain exact quoted source data. |
| Mathematical interval | WordNet 3.0 `n:06016276` -> Open English WordNet 2025 `n:06025625-n`; the set of points between two endpoints. | `hkic tri2k`, accepted-LLM. V4 TOC ranges are encoded as start ordinal plus count. |

Existing catalog compounds and links are recorded as supplied by the
vocabulary catalog. The `hdiftyec` identifier mapping is the user-confirmed
schema choice being linked by vocabulary work. The dictionary preserves exact
sense links and provenance; it does not re-rank or reinterpret vocabulary
decisions. The writer allocates no Pyash words; new entries must use keys from
the canonical atom and compound catalogs.

## 7. Conformance and validation

A conforming volume and reader MUST:

- retain the v1 `.pyac` header and encode all profile content as normal VLIW
  codelets;
- give each Pyac key exactly one entry and one meaning; conflicting senses
  require distinct keys;
- derive the v5 entries range from the actual pack length, validate v4 TOC ranges,
  require section boundaries to fall between complete sentences, and reject
  missing references;
- resolve every index posting to an existing Pyac key and entry range;
- preserve each external sense identifier and its linked Pyac key exactly;
  equal English surfaces do not merge distinct senses or compounds;
- match operation signatures by verb, mood, grammatical cases, and value
  types, while keeping human-readable parameter labels outside the dispatch
  key;
- preserve all distinct Pyac keys for a shared surface form and return them
  in deterministic order;
- generate language/task projections deterministically and include referenced
  definition entries transitively;
- round-trip the volume to printable Pyash without changing sentences, paragraph
  boundaries, or language forms; and
- keep lookup declarative, with programlet execution available only by
  explicit request.

## 8. Build, read, and measure

Build the Rust command once during setup. Normal dictionary commands use this
compiled executable and never invoke Cargo or compile source:

```sh
cargo build --release --manifest-path crates/pyac/Cargo.toml --bin pyac-dictionary
```

The Rust CLI imports authored Pyash source or the structural source shards,
builds the compiled volume and companion, and handles inspection, lookup,
definition reads, and verification. After a vocabulary update, regenerate the
authored source from its catalog and rebuild both runtime artifacts:

```sh
cargo run --release --bin pyac-dictionary -- compile dictionary/shard dictionary/reference.pyac
cargo run --release --bin pyac-dictionary -- examine dictionary/reference.pyac
cargo run --release --bin pyac-dictionary -- surface dictionary/reference.pyac en immune
cargo run --release --bin pyac-dictionary -- source dictionary/reference.pyac wordnet "Open English WordNet 2025" n:07285306-n
cargo run --release --bin pyac-dictionary -- key dictionary/reference.pyac hdiftyec
cargo run --release --bin pyac-dictionary -- verify dictionary/reference.pyac
```

`compile` writes both the volume and its `.idx.pyac` companion. Path-based lookup
rebuilds the companion automatically after direct volume edits. Surface lookups
return every matching canonical key for homographs.

Authored `.pya` sources use the established profile and metadata sentences:

```pyash
su name lyin kwon ob text "English Pyash dictionary" be text ya
su name lyin kwon ob text "English reference" as num 2 from text "en" to text "NFC" with text "pyac-vliw-dictionary/5" be text ya
```

Entries use the canonical Pyac key directly as their `su` name. Metadata
sentences are identified by their case/type signatures, not quoted labels;
native definition sentences follow the metadata for that key. Key words are
resolved through the active Pyash HNUC vocabulary. A source gloss must match
an exact source link and supplies the interim definition. Unknown key atoms
fail, and native definitions are lowered through the existing VLIW compiler.
The importer still accepts v3 authored source for the checked-in generated
snapshot; it serializes accepted entries with the v5 Rust writer. For
standalone volumes, editing the `.pya` source and rebuilding the `.pyac`
volume is the supported add/update workflow. For the accepted reference
volume, update canonical vocabulary catalogs, resolve the exact-sense curation
gate, regenerate the snapshot, then rebuild the volume. Neither workflow
recompiles the Rust executable.

For example, this adds an English form and an exact WordNet interim gloss to
the existing compound `rwoc hrom`:

```pyash
su name rwoc hrom as text "en" from text "procedure" to text "procedure" be text ya
su name rwoc hrom as text "wordnet" from text "Open English WordNet 2025" to text "n:01025762-n" by text "exact-sense" be text ya
su name rwoc hrom as text "en" from text "wordnet" to text "Open English WordNet 2025" by text "n:01025762-n" with text "course of action intended to achieve a result" be text ya
```

After adding the block and profile metadata to a standalone source, build the
volume, then retrieve the entry by `procedure`, `n:01025762-n`, or `rwoc hrom`.
For the full accepted reference, create or update the corresponding canonical
compound and sense-link catalog records instead; the snapshot generator
projects those records into the same entry shape.

Each executable response reports executable bytes, volume bytes, and relevant
open/read/lookup/build durations. The `benchmark` command performs five warmup
lookups, then measures the requested iteration count and writes a Pyash `.pya`
measurement record to the specified destination. The record includes the
timestamp, host/platform/architecture, executable and volume sizes, codelet
count, warmup and measured iteration counts, index-open time, total and mean
lookup time, lookup rate, and result count. It is persistent comparison
evidence; printed JSON is only the immediate CLI response.

`crates/pyac/src/dictionary.rs` exposes the deterministic writer and seek-based
reader APIs. V4 lookup searches raw index codelets directly. V5 uses its digest-matched
companion; v2/v3 lookup uses compatibility scans. Throughput benchmarks require
v4 or v5 so a high iteration count cannot scan a legacy volume for hours. Entry records and optional native definitions are fetched on demand
using codelet offsets. Gloss-only entries remain searchable. The separate
in-memory `DictionaryIndex` retains its language/task projection API.
The synthetic scaling comparison remains available with
`cargo bench --manifest-path crates/pyac/Cargo.toml --bench dictionary_index`;
it is an algorithmic baseline, not a substitute for the file-backed CLI
measurement above.

## 8.1 Maintaining the accepted reference volume

The authored source remains the normal curation path. A direct edit to the v5
volume persists; the next path-based lookup rebuilds `reference.idx.pyac` from
that edited volume. Recompiling from the authored source replaces both artifacts:

| Command | Effect |
| --- | --- |
| `cargo run --release --bin pyac-dictionary -- compile dictionary/shard dictionary/reference.pyac` | regenerate the volume and companion index |
| `cargo run --release --bin pyac-dictionary -- verify dictionary/reference.pyac` | read every canonical key back from the volume |

`verify` walks canonical keys and reads each entry by its own key, which is what
surfaced the `na` defect below. V5 `open` can also read a key without the
companion by scanning the entry-start sentences.

### The `na` subject-boundary defect

Four keys — `na`, `pa`, `sa`, and `wa` — could not be read back. The reader
decoded a name subject by scanning for the `SU` word value, but `na` **is**
`0x24DE`, so its own key word ended the subject and the entry decoded as empty;
its neighbours in the same codelet group failed with it.

The codelet header already carries a per-slot case-boundary bitmap, written by
`pack_words`. `read_sentence` now returns those flags alongside the words, and
`take_record_subject` ends the key at the first boundary instead of at the first
`SU` value. The writer marks boundaries positively in a sentence's final codelet
and negatively in earlier ones, so the flag polarity follows the completion bit.

The same trap applies to any key word equal to a structural marker — `OB`,
`AS`, `FROM`, `TO`, `BY`, `WITH`, `AT`, `TEXT`, or `TEXT_VERB`. Only `na`
collides today, but the decoder no longer depends on a value probe.

Known remaining limit: the JavaScript decoder in
`crates/pyac/src/sentence.mjs` still cannot spell a name that ends in an
underscore, so `pyac-dictionary read` cannot render `and_`. The Rust
reader handles it, and the volume itself is correct.

## 9. Vocabulary-agent workflow

Use the the dictionary vocabulary workbook in the `pyash` checkout
as a curation handoff. It records candidates and evidence; it is not the
canonical vocabulary catalog or a compiled dictionary volume.

For each proposed dictionary entry, agents should:

1. Select the exact active Pyac atom or compound and copy its HNUC sequence
   from the vocabulary catalog. Do not create a second key for an existing
   meaning.
2. Resolve the intended WordNet/SUMO/etc. concept by exact versioned source ID
   and gloss. Record the mapping relation; use a distinct Pyac key for a
   distinct sense. Keep the machine-readable profile key `lyin kwon` separate
   from the general dictionary atom `kwon` and from the entry-structure key
   `tlat kwon`.
3. Record each language form with its exact surface and NFC lookup form.
   Preserve case; add case or spelling variants as separate forms instead of
   silently folding them together.
4. Store the exact WordNet gloss as an interim definition linked to its source
   sense. Add a native Pyash definition when its compositional meaning is
   ready, using existing canonical keys. Record referenced keys and ensure
   each is present in the volume or an explicitly linked volume.
5. Describe operation signatures by verb, mood, grammatical case, and value
   type. Keep argument names and explanations as documentation, not dispatch
   constraints.
6. Update the workbook with evidence and review state. Only copy an
   `accepted-llm` or `accepted-curated` state when the vocabulary catalog
   itself records that state.

The source importer resolves entry names against this checkout's active Pyash
HNUC vocabulary and lowers definition sentences with the existing VLIW
compiler. It validates the documented record kinds and sends the resulting
structured build request to the Rust writer over stdin; that request is
transient and is not saved as a JSON state file. The workbook and vocabulary
catalog are curation inputs, not runtime dictionary data. Vocabulary agents
update the canonical atom/compound and source-link catalogs, then the
`build_reference_source.mjs` generator creates the accepted snapshot. A
maintainer rebuilds and validates the published `.pyac` volume. Runtime readers
consume the compiled volume directly.
