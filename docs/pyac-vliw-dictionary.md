# Pyac VLIW Multilingual Dictionary

Status: Rust writes dictionary profile v9. The `.pyac` volume holds the profile
and entries; its digest-bound `.idx.pyac` companion holds lookup indexes.
Readers accept v8 and v9; earlier profile versions are rejected.

**Index**, Pyac key `lwat txik` (Open English WordNet 2025 `n:06503777-n`),
names the alphabetical listing concept. Here the companion index is the derived
lookup structure for the dictionary's canonical keys, surfaces, source links,
definitions, and operation signatures.

A **concept-sense**, Pyac key `kfen pcat` (Open English WordNet 2025
`n:06614825-n`), is the meaning of a word or expression. A **definition**, Pyac
key `pcat nyif` (`n:06757091-n`), is its concise explanation. A **link**, Pyac
key `rwoc hl6n` (`n:13814904-n`), records a connection to cited evidence.
Definition retrieval is a lexical **search**, Pyac key `tsoc fret`
(`v:01318273-v`).

The **address**, Pyac key `hdiis` (Open English WordNet 2025 `n:08508037-n`),
is the place where a person or organization can be found or contacted. The
**computer address**, Pyac key `kyut hdiis` (`n:06367922-n`), is the code used
to locate stored information and names the derived index's address concept. A
canonical Pyac entry's spelling identifies its concept-sense; the corresponding
**identifier**, Pyac key `hdif tyec` (`n:07285306-n`), is the symbol that
establishes identity.

The accepted-vocabulary source is the glyph file tree under `dictionary/`, with
v9 profile metadata and semantically typed entry rows. Rust compiles it into
`dictionary/reference.pyac` and writes the derived index to
`dictionary/reference.idx.pyac`. The volume contains 64,616 entries. This
snapshot includes 7,084 promoted SUMO source links (5,658 `superclass-of` and
1,426 `equivalent-to`). The previously documented 3,363-key regeneration gate
described an older snapshot; the accepted source has since been regenerated.
The Rust library writer accepts optional already-lowered native definition
codelets and source glosses linked to source rows by `atindex`. The profile organizes a searchable,
multilingual dictionary as glyph Pyac sentences encoded in the existing
`.pyac` VLIW format.

## 1. Design boundary

The outer container remains the `.pyac` v1 format: one 32-byte header sentence
followed by a flat, ordered stream of sixteen-word codelets. The v8 and v9 volumes hold
the profile sentences and entries. It has no table of contents or lookup
indexes. The companion holds only derived indexes and names its exact volume by
SHA-256 digest; it does not contain dictionary truth. There is no binary
directory or opaque JSON record payload.

The first profile sentence identifies the dictionary with the Pyac key
`lyin kwon`, a machine-readable dictionary profile. Its text value labels the
concrete volume kind. The profile and metadata are glyph Pyac sentences:

```text
lyin kwon na zi.kyit.reference.kyit.zi ka hwus li
lyin kwon na zi.kyit.reference.kyit.zi ka ve 2 1 0 swih zi.kyit.fr,pyac.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li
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
   profile version;
3. dictionary entries, ordered by their canonical Pyac key.

Each entry begins with `<key> na tlat kwon ksuh`. That declaration owns the
following rows through the next declaration. Data rows omit the owner key and
end in a semantic predicate such as `ryan` (translation), `tlat hfam` (alternate
Pyac word form, with its target in the accusative), `hgaf hfam` (grammatical
form), or `rwoc hl6n` (link). The v8/v9 entries section begins after
profile metadata and ends at the pack's actual file length.
There is no per-entry `prah`: the next `ksuh` starts the next entry, and the
volume boundary ends the last one.

Source-link rows carry external citation data once. A source gloss row has the
shape `<language> swih <gloss> ka do <decimal-digit-words> pwoh pcat nyif li`;
`pwoh` is the Sequence way case (`atindex`): it places the gloss at the
zero-based position of a preceding source-link row in the same entry. This
preserves the gloss-to-citation link without repeating dataset, release, or
identifier text. The volume writer serializes source-link rows in canonical
`(dataset, release, identifier, relation)` order.

The compositional Sequence context uses its source (`jlah`), way (`pwoh`), and
destination (`fwuh`) cases. Programlet loop bounds reuse the Sequence source
and destination identities for `fromindex` and `toindex`. The Quantity source
uses multiplicative `tloh`. The Time destination uses `srah` for temporal
endpoints such as “until”; `tweh` names the terminative case. Both grammar-word
entries link to the `twik` concept root.

Word and grammatical forms use mirrored links. The grammar-word entry `do`
points to the lexical concept `hnuc` with an accusative `tlat hfam` vector; the
`hnuc` entry points back with `wo do ka hgaf hfam li`. Both targets use `ka`.
The index follows each form link in lookup, so searching either spelling can
show the other entry and its citations. At the beginning of a row, `ka` also
distinguishes a typed `wo <root>` value from `wo <key> na`, which opens an entry.
The dictionary mirrors every runtime sentence case, mood, and clause marker,
plus the runtime number, type, coordination, quantifier, quote, demonstrative,
paragraph, and return markers that have lexical roots. The coverage gate
enumerates the 70 runtime pairs and checks both directions. More broadly,
grammar atoms are marked by an English translation ending in `_`; all 502 such
entries now have reciprocal lexical-root links, checked by the same gate. Each
context and case term in the compositional grid has a dictionary entry and a
reciprocal lexical-root link.

To extend the links after adding grammar atoms, run
`cargo run --release -p pyac --example link_grammar_roots -- audit dictionary`.
The tool matches the unmarked English form to dictionary roots, uses the
shortest exact Pyac key for unique matches, and keeps gloss-based overrides for
homonyms. Apply into a separate source directory, inspect it, compile it, then
apportion the compiled volume and compare the resulting glyph files before
replacing the authored shards.

The authored source does not emit `hxik pfun` component-vector rows. Entry layer is
computed from the entry key alone.

### Operation signatures and Rust implementations

Each operation file is named for the signature verb. A signature row contains
the actual Pyash sentence as a dependent clause: arguments appear as typed values
with their case suffixes, followed by the verb and mood. The `ko` closes that
sentence; the surrounding `so nyak srim` identifies the dispatch row. For
example, `tyac.pya` contains numeric and filename types:

```text
la do gi ma ve gi ka do te tyac tu ko so nyak srim li
la fweh ka tyac tu ko so nyak srim li
```

The `so` field is an optional Rust source path for a built-in primitive. It is
stored on that signature row, so the source location is visible in the glyph
file and the volume. It is not a numeric handler id or a function pointer read
by the interpreter; runtime dispatch remains in Rust. A path is attached only
where a current Rust handler covers that row's declared type and case shape.
The marked rows cover scalar arithmetic, supported numeric programlet writes,
numeric and boolean comparisons, clause negation, indexed text reads, and text
length. Each marked row carries its exact Rust source path. In the example,
`do gi`
is the first type, `ma` its case suffix; `ve gi` is the next type, followed
by `ka`; `do` is the third type, followed by `te`. `ve` is the grammatical
vector type word; `dlek` is its lexical root. Signature positions carry
their type words directly, so no quote word is added during rendering or needed
when reading the signature. The `do gi` order matches the runtime's typed-name
prefix (`do gi <name>`); the dictionary reader and writer preserve that word
order exactly.
`fweh` is the filename type and links to lexical root `vlam`; the signature
uses the grammar type word. Type words precede their case suffix, and the verb
and mood close the clause. A root-based type can use fixed state fields such as
`txih pyash kxeh pyac` (`fromstate pyash tostate pyac`). In this signature
position, the state markers make the root values clear, so they do not need
`wo`. `wo` remains available for quoting grammar words in ordinary sentence
syntax; the `fweh` type needs no quote marker.
The signature sentence supplies the dispatch types and cases. Human-readable
signature documentation should also say what each operand means for that
operation; a note such as “value supplied in the source case” only repeats the
case. For example, the implemented indexed-text-read signature is:

```text
la do gi ma tyeh so do pwoh tyac tu ko so zi.kyit.crates/pyac-vliw-core/src/semantics_runtime/programlet_actions.rs::text_action_value.kyit.zi yu nyak srim li
```

| Signature part | Meaning in `tyac` |
|---|---|
| `tyeh so` | text (`tyeh`) to read, supplied as the discourse source (`so`, `fromtext`) |
| `do pwoh` | zero-based scalar position in that text (`pwoh`, `atindex`) |
| `do gi ma` | destination slot (`ma`) for the returned Unicode scalar |

The case meanings are grounded in the compositional case grid below. Parameter
descriptions explain each operand’s role in the named operation and do not
change dispatch identity. Where an operation takes a language value, `byah`
names the language concept; `swih` marks its essive role when that is sufficient
for the signature.

If a result is declared, its output noun class is followed by `swih tlic ksik`
inside the same signature clause, before the operation verb and mood.

The dedicated signature encoder remains necessary for the `do` type word. In a
signature type position `do` is data; the ordinary sentence encoder reads it as
the opener for a number literal and emits different codelets. Tests pin the
ordinary encoder's codelet parity for signatures whose type words have no such
collision.

Authored operation signatures do not use packed numeric vectors. The compiler
encodes the sentence's Pyac words as numeric codelets in the binary volume, as
it does for every other Pyash sentence. The optional `.idx.pyac` companion
derives its lookup keys from those same signature records.

### Compositional case grid

The source parser recognizes the assigned terms of the twelve-context,
three-axis case grid. Cells that share a grammatical case reuse that case
identity. All 36 canonical cells have assigned words, and the core treats each
listed case HNUC as a field boundary.

| Context | Context word | Source axis | Way axis | Destination axis |
|---|---|---|---|---|
| Space | `space_context_` — `to` | `from` — `so` / source `313e` | `at` — `ga` / way `265e` | `to` — `ma` / destination `243e` |
| Interior | `interior_context_` — `nu` | `outof` — `twah` / elative `4957` | `in` — `lwah` / perlative `495f` | `into` — `twih` / illative `4157` |
| Surface | `surface_context_` — `pi` | `offof` — `lwih` / delative `415f` | `on` — `lwah` / perlative `495f` | `onto` — `sweh` / sublative `594f` |
| Under | `under_context_` — `ce` | `fromunder` — `pwih` / ablative `4127` | `under` — `lwah` / perlative `495f` | `beneath` — `bveh` / subessive `5c8f` |
| Time | `time_context_` — `se` | `since` — `tsiih` / antessive `8257` | `during` — `myah` / temporal `480f` | `until` — `srah` / temporal destination (`4e4f`); terminative case — `tweh` (`5957`) |
| State | `state_context_` — `ro` | `fromstate` — `txih` / exessive `4757` | `as` — `swih` / essive `414f` | `become` — `kxeh` / to-case `5f17` |
| Person | `person_context_` — `pa` | `fromperson` — `so` / source `313e` | `with` — `mwah` / comitative `490f` | `for` — `yi` / dative `207e` |
| Social | `social_context_` — `co` | `fromgroup` — `so` / source `313e` | `among` — `sai` / associative `453e` | `intogroup` — `pwah` / benefactive `4927` |
| Discourse | `discourse_context_` — `xa` | `fromtext` — `so` / source `313e` | `accordingto` — `nwah` / evidential `4937` | `totext` — `twoh` / quotative `6157` |
| Quantity | `quantity_context_` — `pweh` (`5927`) | `times` — `tloh` / multiplicative (`6357`) | `by` — `quantity_way_case_` — `dwoh` (`619f`) | `per` — `quantity_destination_case_` — `bweh` (`598f`) |
| Limit | `limit_context_` — `dzeh` (`5a9f`) | `atleast` — `limit_source_case_` — `kwuh` (`5117`) | `exactly` — `limit_way_case_` — `pwuh` (`5127`) | `atmost` — `limit_destination_case_` — `fyuh` (`5067`) |
| Sequence | `sequence_context_` — `kfuh` (`5417`) | `fromindex` — `sequence_source_case_` — `jlah` (`4baf`) | `atindex` — `sequence_way_case_` — `pwoh` (`6127`) | `toindex` — `sequence_destination_case_` — `fwuh` (`5167`) |

`inside` aliases to `in`, and `along` aliases to `on`. Repeated case identities
are intentional: interior `in`, surface `on`, and under `under` all use the
perlative case `lwah`. The Quantity row uses the existing multiplicative case
`tloh` as its source, with dedicated quantity-way `dwoh` and
quantity-destination `bweh` cases. Programlet `fromindex` and `toindex` bounds
reuse the Sequence source and destination cases. A single-element selection
uses the locative case `lwoh`; a source gloss's citation position uses
Sequence-way case `pwoh`. These identities are encoded directly and are not
inferred or translated during encoding or decoding.

Entries are sorted by the unsigned numeric HNUC sequence of the exact canonical
Pyac key, lexicographically, with a shorter prefix first. The
sequence itself is the identity; no separate entry ID participates in sorting
or lookup.

v8 and v9 derive the entries range from the profile metadata boundary and actual file
length. Its companion index can be rebuilt from declarations and typed rows.

## 3. Entry identity and terminology

The canonical Pyac key is the identity of one meaning. It is the exact
canonical atom or compound sequence in the entry declaration, represented by
its HNUC sequence. Each key occurs once in the dictionary and denotes exactly
one Pyash meaning. When linked to WordNet, it identifies one synset sense;
versioned crosswalk identifiers may coexist only when they refer to that same
sense. A genuinely different sense must have a different Pyac key; do not put
multiple senses under one key or introduce a second concept ID as the primary
identity.

| Term | Meaning |
| --- | --- |
| Concept-sense | `kfen pcat`, Open English WordNet 2025 `n:06614825-n`: the meaning of a word or expression. The Pyac key is the identity of this meaning. |
| Address | `hdiis`, Open English WordNet 2025 `n:08508037-n`: the place where a person or organization can be found or contacted. |
| Computer address | `kyut hdiis`, Open English WordNet 2025 `n:06367922-n`: the code used to locate stored information; used by the derived index. |
| Email address | `hmet hdiis`, SUMO `EmailAddress` (`equivalent-to`) and Wiktionary `e-mail_address`; a unique identifier for receiving e-mail. |
| Pyac key | The canonical atom or compound in the declaration; the unique identity of one meaning, corresponding to the **identifier** concept `hdif tyec` (`n:07285306-n`). |
| Dictionary entry | The paragraph or map keyed by that Pyac key. It contains translations, alternate Pyac word forms, exact source links and glosses, and optional program links. |
| Translation | A text surface marked with accusative `ka`, tagged with its language and the `ryan` predicate. Every language other than Pyac uses this row. |
| Pyac word form | An alternate Pyac key vector tagged with `tlat hfam`; it records another Pyac form for the same meaning. |
| Grammar word | `hgaf tlat`, cited in Zim Wiktionary `en_all_nopic_2026-08` `grammatical_word` as a synonym of function word. This names the concept; it is not the form-link predicate. |
| Grammatical form | `hgaf hfam`, cited in Zim Wiktionary `en_all_nopic_2026-08` `grammatical_form`. It links a lexical entry back to a grammar token, mirroring the token entry's `tlat hfam` link. |
| Source link | A versioned external identifier and explicit mapping relation, such as a WordNet synset, COW record, or SUMO concept. Links document correspondence; they do not add another meaning to the key. |
| Interim definition | An exact definition or gloss from a linked source. It is displayed as source-derived text until a native Pyash definition is available. |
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
ordinary VLIW sentences. Translation text is retained exactly, and its derived
surface lookup follows the normalization rules in Section 4. A canonical
entry's Pyac spelling remains its word vector; a `pyac` surface query is parsed
by the Rust word codec and looked up against that vector. Glyph spellings and
their supported IPA forms use that same conversion.

The canonical Pyac spelling itself identifies the entry; a second arbitrary
concept or entry ID is unnecessary. External database identifiers remain quoted data inside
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

Profile v8 stores indexes in a companion whose path replaces the volume
extension with `.idx.pyac` (for example, `reference.pyac` pairs with
`reference.idx.pyac`). It is an ordinary `.pyac` pack. Its first sentence stores
the SHA-256 digest of the complete volume, followed by an index-schema marker;
canonical, surface, source, relationship, definition-term, and
operation-signature rows follow. A schema mismatch rebuilds the companion.

Canonical rows map each Pyac spelling to its entry start. Surface, source, and
operation rows map their complete computer address to a posting list of
canonical Pyac spellings. Relationship rows match the complete `(dataset, release, identifier,
relation)` tuple. They do not infer transitive or broader relationships.

Definition-term rows are derived from linked source glosses. Query text is
Unicode-lowercased, normalized to NFC, and split at non-alphanumeric characters.
The requested language must match exactly, and every distinct query token must
occur in the union of that entry's source glosses for the language. This gives
deterministic lexical retrieval; it does not rank by semantic similarity or
expand through an ontology graph. A source gloss is a **definition**, Pyac key
`pcat nyif` (Open English WordNet 2025 `n:06757091-n`); each external concept is
identified by its Pyac key and may carry a versioned **link**, Pyac key
`rwoc hl6n` (Open English WordNet 2025 `n:13814904-n`).

Each key in a posting list has a length prefix, so a list can contain multiple
keys and multiword keys without ambiguity. Long rows continue across codelets.
The companion is rebuilt from the volume whenever it is missing, its digest
does not match, or its schema is outdated.

The CLI exposes the same exact operations:

```sh
cargo run --release --bin pyac-dictionary -- \
  definition-search dictionary/reference.pyac en "meaning of a word"
cargo run --release --bin pyac-dictionary -- \
  relation dictionary/reference.pyac wordnet "Open English WordNet 2025" n:06757091-n exact-sense
```

For a globally linked lookup command, build and symlink the Rust `pyac`
executable from the workspace root:

```sh
cargo build --release --bin pyac
mkdir -p "$HOME/.local/bin"
ln -sfn "$PWD/target/release/pyac" "$HOME/.local/bin/pyac"
```

The lookup uses case-marked requests. The `from` case may specify a language;
when omitted, the system locale selects the language:

```sh
pyac dict from pyac hdiis
pyac dict from pyac kyut hdiis
pyac dict from en computer-address
pyac dict from computer-address
pyac --help
```

The linked executable locates `dictionary/reference.pyac` relative to its
repository, so it works from any current directory without copying the volume.
Each match prints its language forms and linked English source glosses.

Before adding a compound, search both existing forms and definitions. The
search lists exact phrase matches and candidate entries for each query term; it
is lexical matching and does not infer ontology relations:

```sh
pyac dict search for en "computer address"
pyac dict search for en "email address"
```

Add a compound through the same case-based CLI. The key is a quoted sequence of
existing Pyac atoms. Repeat `form`, `link`, and `gloss` cases as needed; every
entry needs at least one versioned source link and one gloss linked to that
source:

```sh
pyac dict add compound from pyac "atom atom" as en "surface" \
  link wordnet "release" "n:12345678-n" exact-sense \
  gloss en wordnet "release" "n:12345678-n" "exact source gloss"
```

The command checks that each atom has a canonical entry, computes the required
glyph layer, inserts the entry in canonical order, and rebuilds the source,
volume, and companion index. Before writing, it verifies that the generated
glyph source recompiles byte-for-byte to the proposed volume and index.

`DictionaryFileReader::open(source)` stays generic and does not access a
companion. It can read entries by key by scanning the volume; form, source, and
operation lookups return `MissingIndex`. Path-based consumers use
`DictionaryFileReader::open_with_index(path)`, which validates the digest and
rebuilds a missing or stale companion beside the volume. The v8 reader derives entry boundaries from declarations.

The source surface is retained exactly. For non-Pyac languages, the companion
normalizes to NFC, maps hyphens and dash characters to spaces, and collapses
whitespace; matching remains case-sensitive. Thus `computer address` and
`computer-address` find the same surface rows. For `pyac`, the companion runs
each whitespace-separated word through the Rust word codec and indexes its
default glyph spelling. Historical tone digits `2`/`7`, default `u`/`i`, and
supported IPA spellings therefore resolve to the same Pyac word form. Each
canonical entry's own word vector is looked up directly through the canonical
index. Explicit alternate Pyac word forms are indexed from `tlat hfam` rows;
grammatical-form links from `hgaf hfam` add the mirrored Pyac spelling. Other
language aliases remain explicit translation rows.

## 5. Definition paragraphs and program links

An interim definition is the exact gloss attached to one of the entry's linked
source rows, stored as quoted source data with its language and an `atindex`
reference to the source-link row. The index must resolve within the same entry.
This gives a linked sense a readable definition while the vocabulary is still
being built. A native Pyash definition is semantic Pyash sentences, not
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
| Machine-readable dictionary profile | WordNet 3.0 `n:06639023` -> Open English WordNet 2025 `n:06651548-n`, a machine-readable version of a standard dictionary. | `lyin kwon`, the profile marker subject. Its text gives the concrete kind. |
| Normalization policy | Open English WordNet 2025 `n:05910115-n`; a plan of action adopted by an individual or group. | `trec kfan`, accepted-LLM. The selected normalization algorithm is stored as exact quoted policy data; it is not inferred from this concept. |
| Data | WordNet 3.0 `n:08462320` -> Open English WordNet 2025 `n:08479331-n`; a collection of facts from which conclusions may be drawn. | `drut hnuc`, accepted-LLM. Dataset names and release labels remain exact quoted source data; no dataset compound is required. |
| Identifier | WordNet 3.0 `n:07270601` -> Open English WordNet 2025 `n:07285306-n`; a symbol that establishes the identity of what bears it. | `hdiftyec`, confirmed for this schema by the user; external identifier values remain exact quoted source data. |
| Mathematical interval | WordNet 3.0 `n:06016276` -> Open English WordNet 2025 `n:06025625-n`; the set of points between two endpoints. | `hkic tri2k`, accepted-LLM. |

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
- derive the v8/v9 entries range from the actual pack length, require declarations
  to be strictly sorted, and reject missing references;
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

The Rust CLI compiles the glyph source files, builds the compiled volume and
companion, and handles inspection, lookup, definition reads, and verification.
After a volume edit, apportion it back into the source files:

```sh
cargo run --release --bin pyac-dictionary -- split-volume-into-glyph-source-files dictionary/reference.pyac dictionary
cargo run --release --bin pyac-dictionary -- build-volume-from-glyph-source dictionary dictionary/reference.pyac
cargo run --release --bin pyac-dictionary -- examine dictionary/reference.pyac
cargo run --release --bin pyac-dictionary -- surface dictionary/reference.pyac fr "…"
cargo run --release --bin pyac-dictionary -- source dictionary/reference.pyac wordnet "Open English WordNet 2025" n:07285306-n
cargo run --release --bin pyac-dictionary -- key dictionary/reference.pyac hdiftyec
cargo run --release --bin pyac-dictionary -- verify dictionary/reference.pyac
```

`compile` writes both the volume and its `.idx.pyac` companion. Path-based lookup
rebuilds the companion automatically after direct volume edits. Surface lookups
return every matching canonical key for homographs.

Authored `.pya` sources use a v9 profile pair followed by declaration-led
entry blocks. For example:

```text
lyin kwon na zi.kyit.reference.kyit.zi ka hwus li
lyin kwon na zi.kyit.reference.kyit.zi ka ve 2 1 0 swih zi.kyit.fr,pyac.kyit.zi so zi.kyit.NFC.kyit.zi ma zi.kyit.pyac-vliw-dictionary/9.kyit.zi mwah hwus li
ca na tlat kwon ksuh
zi.kyit.fr.kyit.zi swih zi.kyit.example.kyit.zi ka ryan li
prah
```

The declaration owns the following rows. A translation row uses the `ryan`
predicate, carries a language in the essive, and marks the translation surface
as its accusative value. This reflects the text being recorded, with no
direction implied. A word form uses a key
vector with `ka tlat hfam`; its grammatical counterpart uses a typed word with
`ka hgaf hfam`. Source links, `atindex`-linked glosses, tasks, references, and
operation signatures each use their own predicate. The parser rejects retired
component-vector rows and unsupported predicate and field combinations.

For standalone volumes, editing the `.pya` source and rebuilding the `.pyac`
volume is the supported add/update workflow. The compiler derives entry
boundaries and lookup indexes from the declarations and rows.

Each executable response reports executable bytes, volume bytes, and relevant
open/read/lookup/build durations. The `benchmark` command performs five warmup
lookups, then measures the requested iteration count and writes a Pyash `.pya`
measurement record to the specified destination. The record includes the
timestamp, host/platform/architecture, executable and volume sizes, codelet
count, warmup and measured iteration counts, index-open time, total and mean
lookup time, lookup rate, and result count. It is persistent comparison
evidence; printed JSON is only the immediate CLI response.

`crates/pyac/src/dictionary.rs` exposes the deterministic writer and seek-based
reader APIs. v8 uses its digest-matched companion; lookup requires the v8
profile and companion index. Entry records and optional native definitions are fetched on demand
using codelet offsets. Gloss-only entries remain searchable. The separate
in-memory `DictionaryIndex` retains its language/task projection API.
The synthetic scaling comparison remains available with
`cargo bench --manifest-path crates/pyac/Cargo.toml --bench dictionary_index`;
it is an algorithmic baseline, not a substitute for the file-backed CLI
measurement above.

## 8.1 Maintaining the accepted reference volume

The authored source remains the normal curation path. A direct edit to the v8
volume persists; the next path-based lookup rebuilds `reference.idx.pyac` from
that edited volume. Recompiling from the authored source replaces both artifacts:

| Command | Effect |
| --- | --- |
| `cargo run --release --bin pyac-dictionary -- build-volume-from-glyph-source dictionary dictionary/reference.pyac` | regenerate the volume and companion index |
| `cargo run --release --bin pyac-dictionary -- verify dictionary/reference.pyac` | read every canonical key back from the volume |

`verify` walks canonical keys and reads each entry by its own key, which is what
surfaced the `na` defect below. The reader can also find entries without the companion by scanning declarations.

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


## 9. Vocabulary-agent workflow

Use the catalogs and source notes checked into this repository. The Rust
implementation and glyph `.pya` files are normative; sibling checkouts are not
build inputs.

For each proposed entry:

1. Select an existing canonical Pyac atom or compound. Its spelling and HNUC
   sequence are the entry identity.
2. Resolve external concepts by exact versioned source identifier and record
   the mapping relation. Give each distinct meaning a distinct Pyac key.
3. Store non-Pyac forms as language-tagged translation rows. Mirror grammar
   forms: use a `tlat hfam` key vector on the grammar-token entry and a
   `hgaf hfam` typed-word row on the lexical concept entry.
4. Link source definitions to their exact source records. Use native definition
   rows for Pyac definitions and ensure referenced keys resolve.
5. Describe operation signatures as Pyash clauses: typed argument words followed
   by their case suffixes, then the verb and mood. The clause carries each
   argument's type and role directly, so there are no separate argument-label
   rows.
6. Compile the glyph source and verify the resulting v9 volume.
