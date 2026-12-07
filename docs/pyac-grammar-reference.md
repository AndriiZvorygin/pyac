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

### Axis × Context Grid (key cells)

| Context | Source keyword → Case (Pyac) | Way keyword → Case (Pyac) | Dest keyword → Case (Pyac) |
|---------|------------------------------|---------------------------|----------------------------|
| space | `from` → source_case_ (`so`) | `at` → way_case_ (`ga`) | `to` → destination_case_ (`ma`) |
| quantity | `times` → multiplicative_case_ (`tloh`) | `by` → quantity_way_case_ (`dwoh`) | `per` → quantity_destination_case_ (`bweh`) |
| sequence | `fromindex` → sequence_source_case_ (`jlah`) | `atindex` → sequence_way_case_ (`pwoh`) | `toindex` → sequence_destination_case_ (`fwuh`) |
| time | `since` → abessive_case_ (`pyah`) | `during` → temporal_case_ (`gwoh`) | `until` → inceptive_case_ (`kruh`) |
| limit | `atleast` → limit_source_case_ (`kwuh`) | `exactly` → limit_way_case_ (`pwuh`) | `atmost` → limit_destination_case_ (`fyuh`) |

**Note:** Quantity source uses `tloh` (mult), NOT `fromindex`. The keyword `fromindex` belongs exclusively to sequence.source. See `crates/pyac/src/dictionary/source/keys.rs` for the structural key mapping.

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

## Related Documentation

- `docs/pyash-english-rendering.md` — Full rendering specification
- `docs/27-pyash-vliw-isa.md` — Instruction set architecture
- `crates/pyac/src/dictionary/source/keys.rs` — Structural key mappings (fromindex/toindex → jlah/fwuh)