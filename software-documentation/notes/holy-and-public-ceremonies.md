# Holy and public ceremonies

Status: design note, 2026-12-07. Records a decision made in conversation about
how a definition declares whether it touches the host. Nothing here is
implemented yet.

## The decision

A ceremony definition declares which world it lives in, using a verb modifier
that is already in the definition's verb slot:

```
su name detect ... be ceremony def            holy, pure            (default)
su name entropy ... be public ceremony def    public, may touch host
```

`public` is a modifier on the existing `ceremony` verb, not a new verb. A
definition without it is holy.

This is not a new keyword system. `is_ceremony_definition`
(`crates/pyac-vliw-core/src/semantics_runtime/programlet_symbols.rs:296`) already
recognises a definition by its mood, its one-word verb, and that the verb is
`CEREMONY` (`vocabulary.rs:211`, `0xe8c9`). A public definition is the same test
with a two-word verb whose first word is `PUBLIC` and second is `CEREMONY`.

## Why holy is the default

Because everything that exists is already holy. The default costs nothing:
every ceremony in the corpus, in `software-documentation/design-specification/`, and in the tests stays legal without
an edit, and nothing has to be audited before the rule can be turned on.

And because it fails closed. A missing declaration cannot smuggle an effect
in — the only way to reach the host is to say the word. That is the direction
the mistake should point.

## Why no separate primitive table

Every operation is declared somewhere, so every operation has a definition.
There is no "trusted primitive" whose world has to be assumed. A call edge has a
world at both ends, and a definition is checked once.

That makes the rule uniform and the analysis a graph property rather than a
special case:

- A **holy** definition may reference only holy definitions.
- A **public** definition may reference anything.
- Checking each definition once checks every edge, and the property is
  transitive by construction.

The only requirement is that the call graph be closed before the check runs.
Programlets are already resolved through the dispatch index, so the graph is
available.

## The GPU consequence

A holy definition is GPU-eligible by construction: it cannot touch a host
peripheral because it cannot reach a public definition.

The check that matters for dispatch is the reverse direction — a pack may be
placed on a device only if its root is holy *and* everything reachable from that
root is holy. A public root taints its whole reachable subgraph, and that
subgraph is what gets refused.

So the same graph answers both questions:

| question | traversal | used by |
| --- | --- | --- |
| may this holy definition reference that? | forward, from each definition | authoring check |
| may this pack run on a device? | forward, from the pack's root | dispatcher |

## Where the check runs

Not in the encoder or decoder. Encoding is 1:1 — one sentence in, one codelet
group out — and the world of a definition is not a property of that mapping.
Pushing it into the codec would give the codec semantics it does not have.

It belongs in the suite of checks that run after parsing, alongside the
dictionary constraints that already exist in spirit (one unique translation per
entry per language, no duplicate translations across entries). Those live under
the `pyac-dictionary` binary (`crates/pyac/src/bin/pyac_dictionary/checks.rs`,
`unique_forms.rs`, `duplicate_groups.rs`, `fix_unique_violations.rs`), which is
where a reader already looks for "is this data well formed".

The difference worth naming: the dictionary checks operate on the volume, while
this one operates on the **call graph**. If that turns out to be a poor fit for
`checks.rs`, the alternative home is beside the gates in
`crates/pyac/tests/dictionary_gates/`, which is where structural invariants
already assert. That is a small decision, deliberately left open.

## What a violation looks like

```
holy ceremony "detect" reaches public ceremony "entropy"
```

One line, naming both ends. That is enough to fix it without a trace.

## What this does not do

- It does not change the encoder or decoder.
- It does not change the existing ceremony syntax for holy definitions.
- It does not require touching the corpus.

## Open questions

1. **Does a public definition declare its effect, or only that it has one?**
   `be public ceremony` says "may touch host". It does not say which device. A
   reader wanting to know whether a pack needs a QRNG versus a file still has to
   look at the body. Per-operation effect markers would answer that, and are a
   larger change.

2. **What happens to a public definition called from a holy one at run time,
   rather than at check time?** The check is static, so a correctly built pack
   never has this. A hand-built pack could. Refusing at dispatch is the second
   line of defence, and it costs one graph traversal per pack.

3. **Is `public` the right word?** It reads as "exported" in most languages, and
   Pyac already uses visibility-in-adjacent senses. The word is a decision for
   the dictionary, not for this note.

## Related

`software-documentation/notes/qrng-channel.md` splits the QRNG instrument along exactly this line:
drawing entropy is public, computing statistics and reading the stream are holy.
That note currently expresses the split as Rust module layout, which is a weaker
statement than this one. Once the marker exists, the instrument's pure half
should be holy ceremonies rather than merely pure functions in a module named
purity.

The QRNG/Ouija scope note (`software-documentation/notes/qrng-ouija-scope.md`)
collects this rule together with the instrument and the substrate premise.
