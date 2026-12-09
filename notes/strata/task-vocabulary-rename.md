# Task: align function names with the dictionary

The dictionary defines every concept with a unique translation. Most function
names in `crates/pyac/src` use English words the dictionary does not carry, so
the naming gate reports 853 names checked and 661 violations. Reduce that number.

**BASELINE** (both, first, paste both numbers):

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep -c "ungrounded words"
```

**ACCEPT:** the gate's violation count drops by at least 100 from the baseline,
`cargo build --release --all-targets` succeeds, and `cargo test --release -q`
prints no `FAILED`.

## The naming rule

`_` separates words. A hyphen joins words into one concept, so a compound gloss
is written CamelCase: `signify-meaning` is `signifyMeaning` — one word — not
`signify_meaning`, which asks for two separate binds.

## How to check a name

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo run --release -q --bin pyac-dictionary -- refine-name kwon <word>...
cargo run --release -q --bin pyac-dictionary -- grounding kwon <word>...
```

`grounded` is legal. `surface-only` means the concept exists but the bare word
does not name it — the command prints the compound that does, with its Pyac key
and definition. That compound, CamelCased, is often the name you want.

## What to do

The 661 violations are mostly a small set of words repeated across many
functions. Start from the most frequent, find what the dictionary calls that
concept, rename the functions, and keep going until you pass the accept
threshold. Batch the work: one program that does many renames is far cheaper than
one dispatch per name.

Do not invent an English word. If a concept has no grounded name, leave that
function alone and list it in your report — an honest partial result passes
reporting and a fabricated name does not.

**Judgement:** which word maps to which concept. `parse` may correspond to a
different gloss than `decode` does; read the definitions the command prints
rather than matching on spelling. Good renames make the code clearer. Bad ones
satisfy the gate and make it worse — you are choosing names, not defeating a
check.

Commit your work with your report lines. Do not amend other commits.
