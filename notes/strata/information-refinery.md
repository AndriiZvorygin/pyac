# The information refinery

A refinery takes raw material and returns something usable at the point of
decision. This one takes the dictionary — 64,622 entries, each with a Pyac key, a
definition, and a set of English surfaces — and returns, for a proposed English
name, which words are legal and what they mean.

It exists because two different failures had the same root:

1. A student added 21 function names containing `record`, `postings`,
   `relation`, and `source`. The naming gate rejected all of them. It had no way
   to know before it committed.
2. The teacher used `record` and `source` in its own guidance, and had built the
   grounding check that would have caught it without running it on its own words.

Both were guessing at vocabulary. Neither had to: the dictionary already holds the
answer, with a definition attached. The missing piece was a way to ask it for a
*name*, not just to validate one.

## The command

```
pyac-dictionary refine-name <dictionary-directory> <word> [<word>...]
```

For each candidate it reports three states, not two:

| state | meaning |
|---|---|
| `grounded` | a complete unique translation — legal in a function name |
| `surface-only` | the dictionary carries the word in a `ryan li` row (an ordinary translation), but no entry carries it in a `nwuk ryan li` row (the unique translation); a plausible concept, not a legal name |
| `absent` | the dictionary does not know the word |

And for every grounded or surface-only word, the evidence that makes it usable:

- the Pyac key to look it up by,
- its unique translation (the canonical English gloss),
- its definition, as the dictionary states it.

## Why the third state matters

`record` is not absent — the dictionary carries 11 English senses containing it —
but no entry has a `nwuk ryan li` row for the bare word, so it cannot name a
function. The `ka` before those verbs in the glyph source belongs to the value
phrase, not to the verb. A
checker that answered only "yes/no" would call it absent and send the author
looking for a different concept. Reporting `surface-only` with the entries that
carry it lets the author see that the concept exists and pick the compound that
actually names it.

## Worked example

```
$ pyac-dictionary refine-name kwon record source metadata line
record      surface-only   (11 senses, no unique translation)
source      surface-only
metadata    grounded       hzeut  metadata  "data about data"
line        grounded       ...
```

The author learns: `metadata` and `line` are safe; `record` and `source` name
real concepts the dictionary does not carry as bare names, so a name built from
them will fail the gate.

## Where it plugs in

- **Before naming.** `grounding` answers "is this legal"; `refine-name` answers
  "what should I call it, and what does that word mean". Both read the same
  concept-word set, so they cannot disagree.
- **In the rubric.** A run that introduces an ungrounded name fails C3
  regardless of whether the build passed.
- **For the teacher.** The teacher's own guidance is prose in the prompt, and
  prose naming a non-word misleads the student. The teacher runs this before
  writing a task, for the same reason it runs the tests before committing.
