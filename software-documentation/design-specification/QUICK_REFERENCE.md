# Pyac Quick Reference Card

## Essential Commands

### Dictionary Operations
```bash
# Compile source to volume
cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon kwon/reference.pyac

# Verify volume integrity
cargo run --release --bin pyac-dictionary -- verify dictionary/reference.pyac

# Decode volume to glyph source
cargo run --release --bin pyac-dictionary -- decode-to-glyph dictionary/reference.pyac /tmp/decoded.pya

# Render English (for reading)
cargo run --release --bin pyac-dictionary -- render-english dictionary/reference.pyac

# Look up an entry (uses proper Pyac parsing!)
./target/release/pyac-dictionary lookup-entry dictionary/reference.pyac "tlatkwon"
./target/release/pyac-dictionary lookup-entry dictionary/reference.pyac "tlat kwon"  # Same result!
```

### Testing
```bash
# Run all tests (fast, no volume needed)
cargo test --release

# Run dictionary gates (requires volume)
PYAC_REFERENCE_VOLUME=kwon/reference.pyac cargo test --release --test dictionary_gates

# Run specific test category
cargo test --release --test dictionary_gates lookup  # Pyac parsing tests
cargo test --release --test dictionary_constraints   # Constraint checks
```

### Building
```bash
# Build everything
cargo build --release

# Build specific binary
cargo build --release --bin pyac-dictionary
cargo build --release --bin pyac
```

## Key Concepts

### The Three Rules (from AGENTS.md)
1. **Rust is normative** - Word identity is spelling, volume is build artifact
2. **A word's identity is its spelling** - Never use sense ids as keys
3. **The volume is a build artifact** - Regenerate from source, don't edit directly

### Pyac Key Parsing
- **Spaces are NOT meaningful** in Pyac
- `"tlatkwon"` and `"tlat kwon"` are the same thing
- Use `first_word_length()` + `word_code::encode()` for proper parsing
- Never do string matching on Pyac keys!

### Case-Type-Value Pattern
English rendering follows: `<case-marker> <type> <value>`
- Example: `by-index number zero` (not `number zero by-index`)
- Case markers come BEFORE their type/value pairs

### Grammar Term Mappings
| Pyac | English | Notes |
|------|---------|-------|
| `na` | `su` | subject case (was "nom") |
| `vi` | `be` | verb affix/copula (was "verb-affx") |
| `ka` | `ob` | object/accusative case |
| `tlatkwon` | `dictionary-entry` | compound word! |

## File Locations

### Source Code
- `crates/pyac-vliw-core/` - ISA core (no_std, compiles for host/CUDA/SPIR-V)
- `crates/pyac/` - Dictionary, compiler, CLI tools
- `crates/gpu/` - GPU kernels and runtime

### Documentation
- `software-documentation/design-specification/README.md` - Full documentation index
- `software-documentation/design-specification/27-pyash-vliw-isa.md` - Instruction set specification
- `software-documentation/design-specification/pyac-vliw-dictionary.md` - Volume format spec
- `software-documentation/design-specification/pyash-english-rendering.md` - English rendering guide

### Dictionary
- `dictionary/reference.pyac` - Compiled volume (build artifact)
- `dictionary/*.pya` - Glyph source files (two-char prefix shards + operation files)
- `dictionary/en/` - English rendering output (gitignored)

### Tests
- `crates/pyac/tests/dictionary_gates/` - Dictionary gate tests
- `crates/pyac/tests/dictionary_constraints.rs` - Constraint checks

## Common Tasks

### Adding a New Unique Translation
1. Check availability: `./target/release/pyac-dictionary duplicate-groups dictionary/ "term"`
2. Find the entry in glyph source
3. Update the `nwuk ryan li` line with new surface
4. Compile: `cargo run --release --bin pyac-dictionary -- compile-from-glyph kwon kwon/reference.pyac`
5. Run gates to verify

### Debugging Lookup Issues
1. Test with both spaced and unspaced forms
2. Check that `first_word_length` detects boundaries correctly
3. Verify `word_code::encode` works for the words
4. Run lookup tests: `cargo test --release --test dictionary_gates lookup`

### Understanding Entry Structure
Glyph source entry header: `<key> <case-marker> <type> <mood>`
Example: `ca na tlat kwon ksuh` means "declare that 'ca' is a dictionary entry"

English rendering: `su ca be dictionary-entry def`
- `su` = subject case (from `na`)
- `ca` = the key
- `be` = copula
- `dictionary-entry` = compound word `tlatkwon`
- `def` = declarative mood

## Getting Help

1. **Check AGENTS.md** - Repository orientation and rules
2. **Read software-documentation/design-specification/README.md** - Full documentation index
3. **Search existing docs** - Most questions are already answered
4. **Run tests** - Tests often show expected behavior
5. **Check git history** - Recent commits may explain changes

## Important Warnings

⚠️ **Never edit `dictionary/reference.pyac` directly** - It's a build artifact!
⚠️ **Never use sense ids as keys** - They change between releases
⚠️ **Never do string matching on Pyac** - Use proper parsing
⚠️ **Keep files under 16 KB** - Split if larger
⚠️ **Rust only, no JavaScript** - By design decision

---

**Quick Links**: [AGENTS.md](../../AGENTS.md) | [Docs Index](README.md) | [ISA Spec](27-pyash-vliw-isa.md) | [Dictionary Spec](pyac-vliw-dictionary.md)