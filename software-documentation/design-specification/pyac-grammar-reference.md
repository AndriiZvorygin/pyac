# Pyac Grammar Reference: Cases and Type Markers

Quick-reference table for grammatical cases, type markers, and mood words used in Pyac operation signatures and JSON sentence representations.

## Compositional Case System

Cases are built from **context × axis**. The surface syntax is `<keyword> <context-word>` which lowers to a single lexicalized case word. Each cell has a unique keyword, Pyac spelling, and HNUC.

### Context Words

| Context | Pyac | HNUC |
|---------|------|------|
| space | `to` (hkan) | 0x315E |
| interior | `htan` | 0x6950 |
| surface | `hsan` | 0x6948 |
| under | `hcak` | 0x2968 |
| time | `hsak` | 0x2948 |
| state | `htus` | 0x8A50 |
| person | `hpan` | 0x6920 |
| social | `hsin` | 0x6848 |
| discourse | `hren` | 0x6B70 |
| quantity | `pweh` | 0x5927 |
| limit | `dzeh` | 0x5A9F |
| sequence | `kfuh` | 0x5417 |

### Axis × Context Grid (all 12 canonical + candidate contexts)

| Context | Source keyword → Case (Pyac, HNUC) | Way keyword → Case (Pyac, HNUC) | Dest keyword → Case (Pyac, HNUC) | Status |
|---------|-------------------------------------|----------------------------------|-----------------------------------|--------|
| space (`to`) | `from` → source_case_ (`so`, 0x313E) | `at` → way_case_ (`ga`, 0x265E) | `to` → destination_case_ (`ma`, 0x243E) | canonical |
| interior (`nu`) | `outof` → elative_case_ (`twah`, 0x4957) | `in` → inessive_case_ (`nweh`, 0x5937) | `into` → illative_case_ (`twih`, 0x4157) | canonical |
| surface (`pi`) | `offof` → delative_case_ (`lwih`, 0x415F) | `on` → superessive_case_ (`psuh`, 0x5227) | `onto` → sublative_case_ (`sweh`, 0x594F) | canonical |
| under (`ce`) | `fromunder` → ablative_case_ (`pwih`, 0x4127) | `under` → subessive_case_ (`bveh`, 0x5C8F) | `beneath` → lative_case_ (`gvah`, 0x4C97) | canonical |
| time (`se`) | `since` → antessive_case_ (`tsi7h`, 0x8257) | `during` → temporal_case_ (`myah`, 0x480F) | `until` → terminative_case_ (`tweh`, 0x5957) | canonical |
| state (`ro`) | `fromstate` → exessive_case_ (`txih`, 0x4757) | `as` → essive_case_ (`swih`, 0x414F) | `become` → to_case_ (`kxeh`, 0x5F17) | canonical |
| person (`pa`) | `fromperson` → person_source_case_ (`froh`, 0x6667) | `with` → comitative_case_ (`mwah`, 0x490F) | `for` → dative_case_ (`yi`, 0x207E) | canonical |
| social (`co`) | `fromgroup` → social_source_case_ (`floh`, 0x6367) | `among` → associative_case_ (`sa7`, 0x453E) | `intogroup` → benefactive_case_ (`pwah`, 0x4927) | canonical |
| discourse (`xa`) | `fromtext` → discourse_source_case_ (`fyeh`, 0x5867) | `accordingto` → evidential_case_ (`nwah`, 0x4937) | `totext` → quotative_case_ (`twoh`, 0x6157) | canonical |
| quantity (`pweh`) | `times` → multiplicative_case_ (`tloh`, 0x6357) | `howmuch` → quantity_way_case_ (`dwoh`, 0x619F) | `per` → quantity_destination_case_ (`bweh`, 0x598F) | canonical |
| limit (`dzeh`) | `atleast` → limit_source_case_ (`kwuh`, 0x5117) | `exactly` → limit_way_case_ (`pwuh`, 0x5127) | `atmost` → limit_destination_case_ (`fyuh`, 0x5067) | canonical |
| sequence (`kfuh`) | `fromindex` → sequence_source_case_ (`jlah`, 0x4BAF) | `atindex` → sequence_way_case_ (`pwoh`, 0x6127) | `toindex` → sequence_destination_case_ (`fwuh`, 0x5167) | canonical |
| instrument | — | `yu` (instrumental_case_) | — | candidate |
| cause | `ksih` (causal_case_) | — | — | candidate |
| manner | — | `dxoh` (modal_case_), `vyah` (adverbial_case_) | — | candidate |
| possession | `ti` (genitive_case_) | — | `dzih` (possessed_case_) | candidate |
| absence/avoidance | — | `bvah` (abessive_case_), `vwih` (evitative_case_) | — | candidate |

**Note:** Quantity source uses `tloh` (mult), NOT `fromindex`. The keyword `fromindex` belongs exclusively to sequence.source. See `crates/pyac/src/dictionary/source/keys.rs` for the structural key mapping. Candidate contexts are not yet part of the canonical compositional grid but have assigned case lexemes.

### Clause Roles and Alignment Cases

Non-compositional cases for grammatical roles:

| Pyac | English | Role |
|------|---------|------|
| `na` | su | nominative_case_ — subject/topic |
| `ka` | ob | accusative_case_ — direct object |
| `xwih` | patient | patient_case_ — undergoer of action |
| `rweh` | oblique | oblique_case_ — indirect/comitative |
| `je` | agentive | agentive_case_ — doer of action |
| `gveh` | ergative | ergative_case_ — transitive subject |
| `bu` | absolutive | absolutive_case_ — intransitive subject / transitive object |

### Construction Labels

| Pyac | English | Role |
|------|---------|------|
| `da` | adpositional | adpositional_case_ — prepositional construction |
| `tsi2h` | postpositional | postpositional_case_ — postpositional construction |

## Grammatical Cases (Common)

| Pyac | English (unique translation) | Role | Example Use |
|------|------------------------------|------|-------------|
| `na` | su | subject/nominative case | Entry headers, topic marking |
| `ka` | ob | object/accusative case | Direct objects, input arguments |
| `swih` | as | essive case | State/capacity descriptions |
| `so` | from | source/spatial case | Starting position, origin |
| `ma` | to | dative/allative case | Direction, recipient |
| `yu` | by | genitive/agentive case | Agent, means, manner |
| `bweh` | per | quantity_destination_case | Target quantity, rate of change |
| `dwoh` | how-much | quantity_way_case | Quantity measurement method |
| `tloh` | mult | multiplicative_case_ | Frequency/multiplication (quantity source) |
| `jlah` | fromindex | sequence_source_case_ | Sequence origin/index start |
| `pwoh` | atindex | sequence_way_case_ | Position within sequence |
| `fwuh` | toindex | sequence_destination_case_ | Sequence end/target index |

## Type Markers (Noun Classes)

| Pyac | English | Meaning |
|------|---------|---------|
| `do` | number | Numeric value type marker |
| `la` | dependent-clause | Subordinate clause structure |
| `tlat` | word | Lexical word unit |
| `kwon` | dictionary-entry | Compound with tlat: "dictionary entry" |
| `tyeh` | text | Text/string content |

## Mood Words

| Pyac | English | Meaning |
|------|---------|---------|
| `tu` | must/deontic | Obligation or permission mood |
| `ksuh` | def/declarative | Declarative mood (statement of fact) |
| `ya` | end-marker | Sentence terminator |

## Verb/Copula Markers

| Pyac | English | Meaning |
|------|---------|---------|
| `vi` | be | Copula/verb affix |
| `no` | neg-quant | Negation quantifier (NOT) |

## Result Markers

| Pyac | English | Meaning |
|------|---------|---------|
| `tlic ksik` | operation-result | Output/result declaration |
| `essive` | (case marker) | Marks result noun class in signatures |

## Number Width Types

These indicate the size/range of numeric values (not grammatical cases):

| Constant | Value | Range | Meaning |
|----------|-------|-------|---------|
| `PAUCAL_WIDTH` | 0x309e | ≤ u8::MAX | Small number (paucal) |
| `NUMBER_TYPE` | — | ≤ u16::MAX | Standard number |
| `PLURAL_WIDTH` | 0x289e | unbounded | Large/plural quantity |
| `MULTAL_WIDTH` | 0x6b57 | unbounded | Very large/multal quantity |

## JSON Sentence Pattern

Pyash English sentences follow the pattern `<case-marker> <type> <value>`:

```json
{
  "ob": {
    "text": "dictionary entry"
  },
  "be": "translation",
  "mood": "ya"
}
```

Top-level keys are case markers (`ob`, `as`) and verbs (`be`). Case marker values contain type as key and value as the content. Mood is always a separate top-level field.

## Usage in Operation Signatures

An operation signature encodes:
1. **Arguments**: `[type_words...] [case_suffix]` for each argument
2. **Verb**: The operation verb (e.g., `no` for negation)
3. **Mood**: Deontic (`tu`) or declarative (`ksuh`)
4. **Results** (optional): `tlic ksik [noun_class]` declarations

Example signature: `la la ka no tu ko`
- Argument: type=`[la, la]`, case=`ka` (oblique)
- Verb: `no` (negation quantifier)
- Mood: `tu` (deontic)
- Clause-tail: `ko` (structural closer)

### Intermediary Example: boolean_composition

Rust signature:
```rust
pub(super) fn boolean_composition(
    words: &[impl VliwWord],
    start: usize,
    codelet_count: usize,
) -> Option<CoreResult>
```

| Aspect | Rust Detail | Case | Type Noun Class | Context | Axis | JSON Key | Notes |
|--------|-------------|------|-----------------|---------|------|----------|-------|
| **Visibility** | pub(super) | `hyatzrih` (parent-register) | N/A | N/A | N/A | — | See visibility register mapping below |
| **Function keyword (fn)** | fn | `"be": "ceremony"` | N/A | N/A | N/A | `be` | The 'fn' keyword maps to ceremony as the verb |
| **Function name** | boolean_composition | `na` → nominative | N/A | N/A | N/A | `nom` | Subject/topic of the declaration; in na (nominative) case |
| **Parameter 1** | words: &[impl VliwWord] | `ka` → ob/accusative | la (dependent-clause) | space | destination? | `ob` | Input sentence/expression; simple accusative case |
| **Parameter 2** | start: usize | `fromindex` → jlah | do (number) | sequence | source | `fromindex` | Starting position in instruction stream |
| **Parameter 3** | codelet_count: usize | `howmuch` → dwoh | do (number) | quantity | way | `howmuch` | Number of codelets to read; stride/count |
| **Return value** | Option<CoreResult> with VALUE_BOOLEAN | `ma` → to/destination | bluh (boolean_) | space | destination | `to` | Scalar boolean output |
| **Mood** | (declaration) | `ksuh` → def/declarative | N/A | N/A | N/A | `mood` | Function declaration is a factual statement (def mood) |

Complete signature JSON:
```json
{
  "be": "ceremony",
  "nom": { "text": "boolean-composition" },
  "ob": { "text": "dependent-clause" },
  "fromindex": { "number": "start-position" },
  "howmuch": { "number": "codelet-count" },
  "to": { "boolean": "result-value" },
  "mood": "def"
}
```

Parameters 2 and 3 are runtime dispatch mechanics, not semantic arguments. They tell the handler where and how much to read, not what the operation does. The return value uses `ma` (destination/to) because it is the output produced by the operation.

### Visibility Register Mapping

Rust visibility maps to Pyac register compounds built from base register words:

| Rust Visibility | Pyac Compound | Components | Meaning |
|----------------|---------------|------------|---------|
| private (default) | `plih` | private_ | Most restricted; current module only |
| `pub(super)` | `hyatzrih` | hyat (parental) + zrih (formal_register_) | Parent-module scope |
| `pub(crate)` | `hcaszrih` | hcas (house) + zrih (formal_register_) | Crate/package scope |
| `pub(in path)` | TBD (needs text quote or genitive compound) | file type + path, or genitive branching | Specific named location |
| `pub` (bare) | `zrih` | formal_register_ | Fully public; unrestricted |

Register base words: `plih` (private_), `frih` (familiar_register_), `mrih` (polite_register_), `zrih` (formal_register_). Scope qualifiers combine with register bases to encode containment level.

## Related Documentation

- `software-documentation/design-specification/pyash-english-rendering.md` — Full rendering specification
- `software-documentation/design-specification/27-pyash-vliw-isa.md` — Instruction set architecture
- `crates/pyac/src/dictionary/source/keys.rs` — Structural key mappings (fromindex/toindex → jlah/fwuh)