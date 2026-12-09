# Task: simplify `decode_entry`

`decode_entry` in `crates/pyac/src/dictionary/decode.rs` is one of the most
nested procedures in the crate. Make it simpler. Do not change what it does.

**BASELINE** (both, first, paste both numbers):

```
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep "naming gate: checked"
cargo run --release -q -p pyac --bin pyac-complexity -- crates/pyac/src/dictionary/decode.rs
```

The second lists each procedure in that file. `decode_entry` is now `59`
(depth 6, 41 branches, 121 statements).

**ACCEPT:**
- `decode_entry`'s first column is **41 or lower** (a 30% cut from 59),
- its statement count stays within 10% of 121 — you may not lower the score by
  deleting work,
- `cargo build --release --all-targets` succeeds,
- `cargo test --release -q` prints no `FAILED`,
- the naming gate does not rise above its baseline.

**Simpler** means a named helper pulled out of a nested block, early returns
replacing a deep conditional chain, or a collapsed repeated arm. All three lower
nesting or branches and keep behaviour. Moving the same complexity into a helper
does not count if the helper scores what the original lost — the measurement
covers the whole file, and you should say so if that is what you find.

**Do not change** any public signature or name, any behaviour (the tests are the
specification), or the naming gate count.

**Names.** Any helper you add must use words the dictionary carries. Check before
you use one:

```
cargo run --release -q --bin pyac-dictionary -- refine-name kwon <word>...
```

`grounded` is legal. `surface-only` is not — it means a compound names the
concept, and the command prints that compound. Report the words you checked.

**The judgement.** Which nested block is worth extracting. Extracting a block that
appears once and is not deep adds a function and removes no nesting. The
measurement shows whether you got it right.

Report the before and after figures for `decode_entry`, what you changed, and
the words you checked.
