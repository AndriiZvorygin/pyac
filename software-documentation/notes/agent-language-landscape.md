# Agent-language landscape: how Pyac/GI-OS compares

**Captured:** 2026-12-10
**Purpose:** a positioning note — where Pyac/GI-OS sits among other designed
languages, especially those aimed at agents or machine-readable precision.

## The short version

Pyac/GI-OS is the only entry here that is a **compiled system** rather than a
language or a protocol. Lojban, SOLAIKOR, and Toki Pona are designed languages;
FIPA-ACL is an agent-communication protocol. Pyac/GI-OS uses a dictionary as the
core of an operating system — a VLIW ISA, a byte-identity-gated volume, CUDA
kernels. The others describe how to say things; this repo *is* the machine.

## Comparison

| | Pyac/GI-OS | Lojban | SOLAIKOR | Toki Pona | FIPA-ACL |
|---|---|---|---|---|---|
| **What it is** | compiled OS/ISA + dictionary | logical conlang | dual-layer agent conlang | minimalist conlang | agent comm. protocol |
| **Goal** | language as the core of a GI-OS | unambiguous, machine-parseable human speech | AI-to-AI coordination + human-auditable projection | simplicity / "simple thoughts" | formal agent speech acts |
| **Vocabulary** | multilingual dictionary (open, sourced) | ~1,300 roots + compounds | 2,047 closed words, 16 BPE atoms | ~120–137 words | performatives (no natural lexicon) |
| **Grammar** | Pyac cases + compositional grid | predicate logic, no ambiguity | deterministic V-S-O + 5 evidentials | minimal SVO | speech-act performatives |
| **Machine-readable** | native (compiled, byte-identity gates) | yes (designed for parsing) | yes (Layer 1 wire format) | no (ambiguous by design) | yes (formal protocol) |
| **Human-audible** | glyphs are authored/readable | yes | yes (Layer 2 roman) | yes | partly (performatives) |
| **Agent focus** | GI-OS (language as substrate) | adjacent (parseable) | yes (multi-agent) | no (AI-adjacent popularity) | yes (multi-agent) |
| **Maturity** | active project | established (1987) | new (2026, pre-publication) | established (2001) | established, largely superseded |
| **Compiled/native** | **yes** (Rust, VLIW, CUDA) | no | no (browser validator) | no | no |

## Profiles

### Pyac/GI-OS (us)

A compiled core of a GI-OS. The dictionary volume is a build artifact with
byte-identical round-trip gates; "a word's identity is its spelling." Rust
`no_std`, VLIW ISA, CUDA kernels proven on an RTX 3090. Language is not a
communication layer here — it is the substrate the OS executes.

### Lojban

A logical constructed language (from Loglan, 1955; Lojban 1987) built on
predicate logic so that sentences have exactly one parse. ~1,300 root words plus
compounds. Designed to be spoken by humans *and* parsed by machines without
ambiguity. The closest analogue to "precision," but it is a human language, not
a system.

### SOLAIKOR

A 2026 "dual-layer language of agents": a 2,047-word closed lexicon, 16
single-BPE-token atoms with mandatory evidential tags (Layer 1, AI-to-AI), and a
1-to-1 singable roman projection (Layer 2, human). Deterministic grammar, browser
validator. Very early: the paper is unpublished and the claimed Node.js engine is
not in its repo. The closest in *spirit* to a "language of agents."

### Toki Pona

A minimalist conlang (Sonja Lang, 2001) of ~120–137 words for expressing "simple
thoughts." Deliberately ambiguous and not machine-parseable. Popular in some
AI/philosophy circles as a compression or grounding exercise, but it is a human
art project, not an agent language.

### FIPA-ACL

An agent communication language from the FIPA era (1990s–2000s): a fixed set of
speech-act performatives (`inform`, `request`, `propose`, …) plus a content
language. It is a protocol for structured agent dialogue, not a natural or
auxiliary language. KQML was its predecessor. Largely superseded in practice by
LLM-based dialogue, but the "formal performative" idea rhymes with SOLAIKOR's
evidential tags.

## Also in the field (not tabled)

- **Loglan** (1955) — Lojban's predecessor, the first logical language.
- **Esperanto** (1926) — the most widely spoken auxiliary language (~1,400 roots);
  naturalistic, not machine-oriented.
- **RDF / OWL / SPARQL** — semantic-web languages for machine-readable knowledge;
  adjacent to "language for agents" but aimed at triples and queries, not dialogue.
- **KQML** (1990s) — the agent-communication protocol FIPA-ACL replaced.
- **Interlingua / Interlingue** — auxiliary languages for passive intelligibility.

## The other "for agents" category: programming languages

A SearXNG sweep (tsoc.liberit.ca, 2026-12-11) surfaced a distinct cluster the first draft
of this note missed: **programming languages designed for AI agents to author code** —
token-optimized, agent-friendly syntax, structured diagnostics. These are not conlangs for
communication; they are languages whose *primary user is an agent*.

- **GENT** (gentlang.org) — "The Programming Language for AI Agents."
- **ilo** (ilo-lang.ai) — a token-optimized open-source language for agents, named from
  Toki Pona for "tool" (~120 words).
- **AINL** (ainativelang.com) — "AI Native Lang," a graph-first system for AI-oriented
  workflow generation and execution.
- **Pel** (arXiv 2505.13453) — a language for orchestrating agent societies.
- **Zero** (Vercel, open-sourced 2026-05) — a language "designed with agents as the primary
  user," with structured diagnostics and capability-based I/O.
- **agentlanguages.dev** — a community catalogue of exactly this category.

Separately, the **emergent** side: agents inventing their own languages (Schmidt Sciences'
GlossoGen; the "neuralese" / "Gibberlink" stories). Those are not designed languages — they
are the phenomenon the designed ones react to.

Pyac/GI-OS is in neither category. It is not a language for agents to *write code in* (that
is GENT/ilo/Zero), nor an emergent agent dialect. It is a compiled OS whose dictionary is the
executable core. The agent-language crowd optimizes the *interface* between humans/agents and
code; this repo makes the language itself the machine.

## Where we sit

If the question is "what is the closest competitor," the honest answer is: **no
one here is a direct competitor.** SOLAIKOR is the closest in framing (a "language
of agents") but is a conlang and content project, not a compiled system. Lojban is
the closest in precision but is a human language. FIPA-ACL is the closest in agent
focus but is a protocol. Pyac/GI-OS is the only one where the language *is* the
machine — the dictionary is not a way to talk to agents, it is the executable core.

The useful takeaway for us: SOLAIKOR's epistemic-honesty layer (every claim must
declare how the speaker knows it) and Lojban's unambiguity are design ideas worth
borrowing; neither is a threat to the compiled-core position.

## Sources

- SOLAIKOR: https://solaikor.com/ + github.com/solaikor/soraivel (reviewed 2026-12-10).
- Lojban, Toki Pona, FIPA-ACL, Esperanto: general reference knowledge; word counts
  approximate.
- "Programming languages for AI agents" cluster: SearXNG sweep via tsoc.liberit.ca,
  2026-12-11.