# Implementation plan — per-agent token cost plugin

Date: 2026-12-09. Target: DSH `0.2.2-rc.5` (npm install), profile `web`.

## The request

A live, per-model view of token consumption: what the main model is spending,
what each subagent is spending, at what rate — not just a whole-session total.

## What already exists, verified

I checked each of these against the installed package sources before designing.

| Fact | Evidence |
|---|---|
| DSH exposes **no** live metrics endpoint | `curl` to the gateway returns `unauthorized`; no telemetry port; no `tokensPerSecond` outside the chat client's per-message display |
| The session log is the only source of truth | `dsh-session-projection` README: projections are "synchronous projections from committed session events" |
| Every `assistant/message` carries usage | log record `data.usage = {inputTokens, outputTokens, totalTokens}` |
| Model attribution is per-step, not per-session | `request/header` records `header.config.{provider,model}` before each step |
| Subagent identity is a session-level event | `subagent/descriptor` = `{mode, provider, label, agentProvider, agentModel}` |
| **Decode time and tokens are already folded** | `@deepseek-ai/dsh-session-stats` provides `decodeMs` and `decodeTokens` in `sessionStats` |
| There is a projection seam for UI | `ctx.sessionProjections.register(definition)` with an optional `wire` block; the chat already consumes `sessionStats` |

Two consequences that shape the design:

1. **A plugin, not a script.** `scripts/token-usage.sh` already reads these logs
   from outside DSH, and it cannot attribute per-model or split main from
   subagent. Both facts live in events, so the correct home is a projection.
2. **The rate is already computed.** `decodeTokens / decodeMs` is exactly the
   tokens-per-second I proposed deriving crudely from timestamps. Reusing the
   existing fold is both cheaper and more accurate than re-deriving it.

## Design

One new bundle, `dsh-plugin-token-cost`, contributing:

### Host

A `sessionProjections` unit under key `tokenCost`, versioned `stateVersion: 1`.

State is **per agent**, keyed by agent identity:

```
{
  agents: {
    "<agentKey>": {
      label, provider, model, kind: "main" | "subagent",
      inputTokens, outputTokens, cacheReadTokens,
      decodeMs, decodeTokens,   // summed, from the same rules as sessionStats
      steps, lastStepAt
    }
  }
}
```

`agentKey` is `"main"` for the root session and the `subagent/descriptor`
label (falling back to its session id) for each child. `agentModel` from the
descriptor wins over `request/header` when both are present, because the
descriptor is authoritative for what a subagent was told to run as.

The fold subscribes to the existing events only — `request/header`,
`assistant/message`, `subagent/descriptor`, `step/end`. It appends **no** new
event type (`practices.md`: a new `type` makes the Session refuse to reopen).

**Deriving rate.** Do not divide by wall clock. Use
`decodeTokens / (decodeMs / 1000)` per agent, and mark a rate `null` until that
agent has `decodeTokens > 0`. This is the same figure the chat strip shows, so
the plugin agrees with the UI rather than contradicting it.

### Client

A slot registration rendering a compact table, one row per agent:

```
main       deepseek-v4.1-flash   1.9M in   107k out   120M cache   41.2 tok/s
subagent   qwen4-35b-…-iq4-xs    2.4M in   430k out   164M cache   27.8 tok/s
```

Sortable by cache-read descending, since that is ~99% of real cost. Styled with
`--dsw-alias-*` tokens only, following the Plugin Manager list as the reference
page per `practices.md`.

**Where it goes.** Not a new page — a row or a strip beside the existing chat
stats strip, because the user's question is "what am I spending right now," and
answering it should not require navigating away mid-run. Confirm the exact slot
with `cordis_inspect_query` `Slots.listSubTree` before writing the component;
this plan does not assume the slot name.

## Cost, stated honestly

The plugin pays for itself only if it is cheaper than the alternative. Two real
costs:

- **Projection fold.** Pure, synchronous, returns the same reference for events it
  ignores. Per `sessionStats`, an eight-field fold over ~6,000 events is not a
  throughput problem. Marginal.
- **Client publication.** Only when a view *changes by reference*. The table
  therefore publishes once per completed step, not per token. Marginal.

The saving is larger: it replaces a per-question `zstd` decompress plus Python
correlation over the whole log (which I ran three times during this session,
each a full replay) with an incremental fold already being driven.

**What it does not do.** It does not reduce what a subagent spends. It only makes
spend visible. Section "Open problem" covers that separately.

## Implementation steps

1. Create `plugins/dsh-plugin-token-cost/` from the decoration template —
   `package.json`, `cordis.patch.yml`, `index.js`, `client.js`, `locale/`,
   `software-documentation/design-specification/DETAIL.md`, `icon.svg`. Complete the display checklist in
   `references/host-plugin.md` before installing.
2. Host: `src/projection.ts` with the `tokenCost` unit; `src/types.ts` holding
   the key declaration in one place. Follow `dsh-session-stats`'s file split.
3. Verify the fold against a real log first — load
   `~/.dsh/sessions/--home-htaf-pyac-pyac--/session-c0ef4810-…` and assert the
   per-model totals equal the numbers I already extracted by hand:
   `strata/iq3xxs 2051 steps / 1.70M in / 303.5k out / 280.1M cache`,
   `strata/iq4-xs 1335 / 2.38M / 430.0k / 164.5M`,
   `deepseek-v4.1-flash 454 / 1.99M / 107.3k / 120.7M`,
   `qwen4_fast 27 / 3.93M / 7.3k / 0`.
   A projection that disagrees with hand-counted truth is wrong, whatever it
   renders.
4. Client: the table component, registered in the slot confirmed by inspection.
5. `install_bundle` with the absolute package directory, then read
   `application` — not logs — to decide whether it is live.
6. Verify in a fresh session; report what stayed unverified.

## Risks

- **`subagent/descriptor` may be absent** for sessions predating it. Fold must
  tolerate a missing descriptor and fall back to `request/header` plus the
  header's `origin`.
- **One session may run several models** (this session runs two strata backends
  and DeepSeek). Keying by `(agentKey, model)` rather than by agent alone is
  probably right; decide with real data at step 3, and if agentKey collides
  across models the projection must show both rows rather than merging.
- **`request/header` precedes every step**, so a naive fold could double-count
  usage if it counts both the header and the message. Count usage once, on
  `assistant/message`; use `request/header` only to attribute it.

## Open problem, not solved here

This makes spend visible. The actual goal behind the request was *maximising
useful work per token*, and the measured data says the lever is not visibility:
the previous run spent 33.7M tokens for five commits, two of which needed rework,
one of which made its metric worse while claiming otherwise. A cost meter helps
you see that. It does not fix it.

The fix is the prompt template in the handoff — mechanical tasks with
self-measured baselines and one accept predicate. This plugin and that template
are complements: the template reduces spend, the plugin shows whether it worked.

## Acceptance

- Per-agent rows match the hand-counted totals in step 3 exactly.
- The header total matches `scripts/token-usage.sh --all` for the same session.
- Main and subagent rows are distinguishable without reading a raw log.
- Rate is `null`, never `0`, before an agent's first decode.
- No new session event type; log still reopens.
