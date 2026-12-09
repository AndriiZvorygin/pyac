# SOURCE TEXT (verbatim)

**Title:** Gemini 4 Neon + Local Qwen4-35B Together: 2 Tests, 4x Less Usage, and the Exact Setup.
**Author:** bebu (@bebuu_ai) — https://x.com/bebuu_ai/status/2129594519897460892
**Published:** 10:11 AM · Dec 6, 2026 · 11.8K views
**Saved by user paste:** 2026-12-09

---

Test 1: Multi-Environment pelican riding bicycle Video

First test was a programmatic Canvas 2D animation of a pelican riding a bicycle across multiple environments.

Instead of letting Neon write all the code itself, I had Neon plan and orchestrate while delegating the actual code generation to local Qwen4-35B. It finished in about an hour and used around 8% of my 5-hour usage window.

That was already a good sign, so I wanted a clean side-by-side.

Test > https://x.com/bebuu_ai/status/2129196321680904551

Test 2: Neon Solo vs. Neon + Local Qwen4

For the second test, I built Windows XP OS, once with Gemini 4 Neon solo, and once with Gemini 4 Neon + local Qwen4-35B.

Two things caught me off guard:👇🔥

1. The output quality was way closer than I expected. Both OS ended up looking pretty similar overall. The Neon + Qwen4 version actually ran super smooth, had a slightly more pixelated vibe, and felt like it packed in more features.
2. The usage gap was 4x.🤯
   - Neon + Qwen4: 3% of my 5-hour window
   - Neon solo: 12% of my 5-hour window

Same ballpark of quality, a quarter of the rate-limit burn. I genuinely didn't expect the gap to be that big.

test 2 > https://x.com/bebuu_ai/status/2129588817560830192

How the Setup Actually Works

A bunch of people asked how I'm wiring this up inside AntiGravity. It's a little messy, but the idea is simple:

- I built a custom MCP server and connected it inside AntiGravity.
- Behind that MCP server sits my locally hosted Qwen4-35B (running on oMLX, which easily hits 40–50 tok/s on an M5 Pro, plenty fast for daily work).
- Neon stays strictly in the orchestrator role. It plans, breaks down tasks, and delegates all the heavy lifting + code gen, UI/design, reviews straight to Qwen4 over MCP.
- Qwen4 does almost all the actual execution. Implementing or fixing bugs, code reintegration, etc.

How You Can Set This Up Yourself

You don't even have to wire the whole thing by hand.

1. just open Antigravity and tell it to build a local MCP server connected to your locally hosted model.
2. Have it generate a skill file that documents how to call that MCP server and use the local model as a worker agent.
3. Whenever you start a new session, pass that skill. Your main agent automatically takes the orchestrator role and delegates the heavy work to your local model.

What I Still Don't Know

I'm not going to pretend this solves everything. There are a few things I haven't stress-tested yet:

- Long debugging loops: When a bug spans multiple layers, passing context back and forth between an orchestrator and a local worker over MCP can get clunky fast. If you saw this just tell your orchestrator agent to fix.
- Smaller local models: Qwen4-35B-A3B is strong enough to carry the worker role. I don't know how far down the model-size ladder you can go before the orchestrator spends more tokens fixing the worker's mistakes than it saves. But you can try Inklink 2 Mini or Qwen 3.8 27B also. on my recommendation you should use, Qwen4-35B, via API. It's too fast and more reliable than running locally and it's much cheaper to be honest.

What Not to Do

- Don't force this on a 16GB machine. 4-bit Qwen4-35B-A3B sits around 32–35GB of RAM because of its n-gram table (around ~22GB if you enable SSD n-gram offload). On 16GB you'll just end up swapping to SSD or dropping to heavily quantized models where quality tanks.
- Don't use the MCP workaround if you don't have to. Wiring a custom MCP server inside AntiGravity works, but it's still a workaround. If you want a agent orchestrator + local worker natively out of the box, just use OpenCode or another harness that supports multi-model routing natively. It would be better.

That's the whole setup. If you're hitting your 5-hour limits constantly and you have a local machine that can actually run a decent 30B+ model, offloading the execution to a local worker is the easiest way to stretch your usage window without taking a real hit on quality.