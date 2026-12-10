# QRNG channel: the instrument

Status: design note, 2026-12-07. Revises the earlier reading of the GPT-drafted
`pyash/documentation/reference/qrng-token.md`.

The previous draft had good machinery wrapped in a parapsychology pre-registration
protocol. This note keeps the machinery and drops the protocol.

The full entropy-and-steering scope (the channel, the Ouija-loop output side, and
the substrate premise) is captured in `software-documentation/notes/qrng-ouija-scope.md`.

## What the channel is

One draw is one concept. 64,618 concepts fit in a uint16 with 918 spare slots.

The channel has its own bit encoding, designed around the properties of the
stream the source actually produces. It is not the encoding used to spell words
elsewhere, and nothing here assumes that encoding or inherits its constraints.

Two modes, and they use different tools:

**Reading.** The stream is read. No statistic, no threshold. This is the
meditation mode and it needs nothing below.

**Detection.** A claim that the stream deviated from what the source should
produce. This is where the instrument applies.

## Where the boundary sits

The interpreter is pure. Nothing in the VLIW core reads entropy, and it must not:
`crates/pyac-vliw-core` is `no_std` and deterministic, and there is no randomness
anywhere in it.

That split is expressed in the language, not in module layout. A ceremony
definition declares its world with a verb modifier: `be ceremony def` is holy
(pure); `be public ceremony def` may touch a host peripheral. See
`software-documentation/notes/holy-and-public-ceremonies.md`.

For this channel:

```
su name entropy ... be public ceremony def    draws; touches a device
su name detect  ... be ceremony def           paired statistics; holy
su name read    ... be ceremony def           reading; holy
```

Two consequences follow, and they are why the marker matters here rather than
being a naming nicety:

- **The drawing half is the only public definition.** Everything below it is
  holy, so it is testable without a device and eligible for GPU dispatch.
- **A pack containing `entropy` cannot be dispatched to a device**, because a
  public root taints everything reachable from it. That follows from the call
  graph, not from a runtime check at the device.

The holy half also stays valid when a real source arrives: the statistics do not
care whether a block came from a quantum device or a replay buffer.

## The instrument: paired-delta

Two draws through the same pipeline, differenced. `subject` and `control` land
in the same physical call; per bit, `diff = subject - control` giving -1, 0, or
+1. On a fair source the mean sits at zero.

This is the primary channel, and it is independent of the encoding.

The reason is general: **any mapping from bit patterns to concepts is not
bit-neutral.** Assignment puts more concepts in some regions of the space than
others, so counting ones and zeros in a stream of concepts measures the
assignment as much as the source.

Paired-delta removes that. The assignment bias is identical for subject and
control, so it appears on both sides and subtracts out. What remains is the
source.

Consequence: **paired-delta needs no assignment table and no layout.** Two draws
and a subtraction. It can be built before the encoding is designed, and it stays
valid after.

## Features from the diff sequence

From the 150-step ±1 difference per block, the previous draft specified and this
keeps:

- `mean_diff` = sum(diff) / 150, the sensitive channel
- run lengths of the same sign
- autocorrelation at lags 1 through 16
- spectral power, FFT over the ±1 sequence

These carry over unchanged. They describe the *diff sequence*, not the concept
layer, so the assignment does not alter them. The extractor is deterministic and
versioned; changing it invalidates prior calibration. It is holy, so it can be
dispatched to a device.

Do not debias before taking the difference. Debiasing removes a mean shift, and
the mean shift is what the channel is for. Keep the raw channel primary and the
debiased stream as an audit.

## The detector

The previous draft's network, kept:

**Default, convolutional.** Stem conv 1-D, 1 → 32 channels, kernel 5, ReLU
(160 params). Two dilated causal blocks, 32 → 32, kernel 3, dilation 1 then 2,
ReLU with residual (~6.2k). Global mean concatenated with global max. Dense
64 → 1 (65). About 6.5k parameters total. Deliberately small.

**Alternative, transformer.** Embedding 1 → 64 plus positional over 150 steps;
two or three encoder blocks at width 64, 4 heads, feed-forward 128, dropout
0.1–0.3; mean + max pool; dense 128 → 1. About 0.15–0.25M parameters. Cap at
four layers — depth beyond that memorises null noise. Only if injection tests
show the convolutional baseline missing longer-range structure.

## Training on the baseline only

Train exclusively on quiet blocks. A binary classifier on "session versus
baseline" confounds session-correlated artefacts with signal, so it is not the
design. Splits are disjoint by time rather than shuffled: a shuffled split puts
near-identical windows on both sides and hides drift, which is the artefact you
are trying to catch. The previous draft's 50k / 20k / 20k training, calibration
and held-out split is a reasonable floor, not a law.

Loss is a one-class objective or the likelihood of a calibrated density.

**Note on the concept layer.** Once concepts are being counted rather than bits
being differenced, the null is arithmetic — a fair draw gives each concept the
probability the layout assigns it — and no net is needed for that test. The net
is for the bit-level diff sequence. They are separate instruments for separate
questions and neither replaces the other. Both are holy.

## Calibration and gate

From the previous draft, kept and shortened:

1. Score the held-out baseline set, fit an empirical CDF (or an extreme-value
   tail, stated as such), map a score to a quantile.
2. Fix the threshold before the run.
3. Report the measured false-positive rate at that threshold. If it departs
   from the design value by more than binomial error, the calibration is wrong,
   whatever the run looked like.

Closed gate means zero effect. The pipeline must be able to run a long stretch
of quiet output; that is the baseline, not a failure.

## Drift and source health

Re-run baseline calibration periodically on freshly collected quiet blocks and
compare old against new with a KS test. Recalibration is recorded.

A biased source makes slots recur for mundane reasons. Two monitors: the
empirical distribution against the layout, and the rate of unassigned slots. A
sustained shift invalidates the prior until recalibrated.

## Controls worth keeping

**Injection recovery.** Plant a known deviation and confirm the pipeline reports
it at the expected rate. If it cannot see a planted signal, a quiet stream means
the instrument is blind, not that the source is silent. This is the most useful
control in the previous draft.

**Shuffle.** Mispair subject against control, or shuffle word order. The
gate-open rate must not rise. If it does, the pipeline is reporting its own
aggregation.

## Cheap first experiment

Sentence yield, and it does not need the channel's encoding to run.

Draw concepts from a distribution, render each to its Pyac spelling, and ask the
existing parser how many parseable sentences it finds. Compare against a
shuffled control.

The number to watch is the ratio against that control, not the absolute count.
It settles one question: whether the channel speaks in **sentences** or in
**words**. If sentences, the stream is readable directly. If words, it needs a
reader that supplies structure.

Grammar density decides this, and grammar density is set by the assignment, so
it is a layout lever rather than an encoding one.

## Dropped from the previous draft

Only the protocol, not the machinery:

- **Pre-registration checklist, run-labelling taxonomy, epistemic contract.**
  Publication protocol applied to an engineering instrument.
- **"What must not be claimed."** Answered a question nobody asked.
- **Letter mode over `{A..Z, space}` and logit-space salience.** Wrong
  granularity for a concept stream — 5 bits per draw instead of 16, and it puts
  English in the middle of the channel. If GI-OS is later steered by a reading,
  the output side is worth revisiting, but it is not this layer.

## Open questions

1. Does the layout assign all 64,618, or a working subset? A smaller vocabulary
   makes per-concept tests far less punishing — a statistical argument for
   starting small that has nothing to do with the source.
2. Is the stream sampled on a clock or on demand? A fixed cadence makes window
   boundaries honest; on-demand sampling makes window length a design choice
   rather than a physical one.
3. For sentence yield: is the comparator shuffled words or an independent
   uniform draw? They answer different questions — one about ordering, one about
   composition.
