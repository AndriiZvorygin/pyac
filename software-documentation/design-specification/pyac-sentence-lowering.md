# English sentence lowering

The Rust `pyac` command can lower a bounded subset of English to complete Pyac
sentence codelets and write them in a `.pyac` pack. It uses the Rust dictionary
reader and the normative VLIW sentence codec. It does not produce a stream of
individually translated words.

```sh
pyac lower from en text "the dog sees the cat." to file /tmp/result.pyac
pyac lower from text "the teacher knows that the dog sleeps." to file /tmp/result.pyac
pyac lower from en text "the dog that sees the cat sleeps." to file /tmp/result.pyac
```

The source language can be omitted; the command then follows the system locale
using the same priority as dictionary lookup. This grammar version supports
English only, so a non-English locale is reported as unsupported. The output
path is part of the `to file` case. The command writes only after every source
sentence has a complete parse and every required surface resolves safely.

## Supported grammar

- Paragraphs contain one or more period-terminated or unpunctuated sentences.
- Each clause has one subject, one verb, optionally one direct object, and zero
  or more oblique phrase fields.
- An object may be a dependent clause introduced by English `that`; dependent
  clauses may nest up to four levels.
- A subject noun phrase may take a subject-gap relative clause introduced by
  `that`, as in “the dog that sees the cat sleeps”. The head noun supplies the
  omitted subject, and the relative predicate is embedded inside the noun's
  field with the local Rust ABI's `la … ko` markers.
- A noun phrase may coordinate two exact dictionary forms with `and`. The forms
  stay separate Pyac keys and the conjunction is emitted as `wa` inside the
  phrase's case field. The whole phrase is not assigned a fabricated key.
- Common prepositions map to their corresponding authored Pyac case identities:
  `of` (genitive), `from` (source), `to` (destination), `at`, `in`/`inside`,
  `on`/`along`, `out of`, `off of`, `into`, `from under`, `under`, `beneath`,
  `since`, `during`, `until`, `with`, `for`, `among`, `by`, and `according to`.
  The full 12-context × 3-axis case inventory is accepted by the Rust codec;
  this list describes the English prepositions currently mapped by the lowerer.
- `a`, `an`, and `the` are parsed as determiners. `that` is parsed as the object
  complement marker. These function words are not dictionary content.
- Content phrases use an exact English dictionary form, including an exact
  multiword form. A required form must resolve to one distinct Pyac key and
  carry a WordNet noun or verb citation appropriate to its role. No stemming,
  WordNet sense ranking, gloss similarity, or contextual model is applied.
- The emitter puts the subject in the nominative field, the direct object in the
  accusative field, obliques in their corresponding case fields, and the
  predicate last with realis mood. Obliques retain source order after the direct
  object. A complement clause is encoded inside the object field with the local
  `la … ko` clause markers.

Multiple sentences retain source order. If any sentence is unknown, ambiguous,
or outside this grammar, the entire paragraph request fails and no output file is
written. The error lists unresolved forms and candidate Pyac keys when lexical
resolution is the reason. Unsupported syntax is reported separately.

## Current boundary

This is a deterministic first grammar, not a general English parser or a
complete WSD system. It does not yet lower questions, imperatives, copulas,
negation, tense or aspect, adverbs, clause coordination, object-gap relative
clauses, or shared-head ellipsis beyond the subject-relative pattern above. It
handles only two-member noun coordination with `and`; lists, comma-separated
phrases, and punctuation other than periods are rejected. Each additional
construction needs a grammar rule, a Pyac role mapping, and a decoded sentence
fixture.

The sister repository's `documentation/specifications/01-sentence-and-grammar.md`
and `11-translation.md` were used as semantic references for the case grid,
phrase conjunction, and sentence-valued dependent clauses. The case mapping
and lowering are implemented here in Rust; local decoder fixtures verify the
`la … ko` boundaries.
