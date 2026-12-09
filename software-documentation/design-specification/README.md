# Pyac Documentation Index

This directory contains the normative specifications and documentation for the Pyac VLIW system and dictionary.

## Quick Navigation

### 🎯 Start Here
- **[AGENTS.md](../../AGENTS.md)** - Repository orientation, rules, and commands (root level)
- **[parity-gate.md](parity-gate.md)** - Authority map: Rust is normative, JS is out of scope

### 📖 Core Specifications

#### Instruction Set & Architecture
- **[27-pyash-vliw-isa.md](27-pyash-vliw-isa.md)** - The VLIW instruction set architecture (ISA)
  - Normative specification for the instruction set
  - Codelets, programlets, storage, literals/vectors
  - Word codec and classification

- **[28-pyash-vliw-targets.md](28-pyash-vliw-targets.md)** - Target-specific implementations
  - CUDA kernel specifications
  - Device-specific optimizations

- **[pyash-vliw-compiler-architecture.md](pyash-vliw-compiler-architecture.md)** - Compiler design and architecture

#### Dictionary & Vocabulary
- **[pyac-vliw-dictionary.md](pyac-vliw-dictionary.md)** - Volume format specification
  - Binary volume structure
  - Entry encoding and decoding
  - Index formats

- **[pyac-vliw-database.md](pyac-vliw-database.md)** - Pack + catalog pair
  - Translation records
  - Compound words
  - Morpheme analysis

- **[pyash-english-rendering.md](pyash-english-rendering.md)** - Pyash English rendering format
  - Case-type-value pattern
  - Glyph-to-English correspondence
  - Grammar term mappings
  - **NEW**: Proper Pyac parsing for lookups

### 🔧 Implementation Guides

#### Development & Building
- **[development.md](development.md)** - Development workflow and build instructions
- **[rust-vliw-verification-ledger.md](rust-vliw-verification-ledger.md)** - Verification ledger for Rust implementations

#### Runtime & Execution
- **[pyash-vliw-decode-and-dispatch.md](pyash-vliw-decode-and-dispatch.md)** - Decoding and dispatch mechanisms
- **[pyac-vliw-semantic-slices.md](pyac-vliw-semantic-slices.md)** - Semantic slice implementations

#### Language Features
- **[pyac-pronunciation.md](pyac-pronunciation.md)** - Pronunciation guide for Pyac words
- **[pyac-sentence-lowering.md](pyac-sentence-lowering.md)** - Sentence lowering transformations

### 🛡️ Quality & Integration

- **[guard-integration.md](guard-integration.md)** - GUARD self-improvement paper integration
- **[parity-gate.md](parity-gate.md)** - Parity gate specifications and authority map

## Documentation by Use Case

### "I want to understand the instruction set"
→ Start with [27-pyash-vliw-isa.md](27-pyash-vliw-isa.md)

### "I want to work with the dictionary"
→ Read [pyac-vliw-dictionary.md](pyac-vliw-dictionary.md) and [pyac-vliw-database.md](pyac-vliw-database.md)

### "I want to understand English rendering"
→ See [pyash-english-rendering.md](pyash-english-rendering.md)

### "I want to build or deploy"
→ Check [development.md](development.md) and [rust-vliw-verification-ledger.md](rust-vliw-verification-ledger.md)

### "I want to understand the authority map"
→ Read [parity-gate.md](parity-gate.md) first, then [AGENTS.md](../../AGENTS.md)

### "I'm new to this repository"
→ Start with [AGENTS.md](../../AGENTS.md), then [parity-gate.md](parity-gate.md)

## File Naming Conventions

- **Numbered files** (`27-*`, `28-*`): Normative specifications that are versioned
- **Descriptive names**: Implementation guides and supporting documentation
- **README.md**: This index file for navigation

## Contributing to Documentation

When adding new documentation:
1. Place it in this `design-specification/` directory
2. Add an entry to this README.md under the appropriate section
3. Follow the existing naming conventions
4. Keep files under 16 KB (split if larger)
5. Cross-reference related documents

## External References

- **Skills**: See `skills/` directory for agent-specific guides
  - `skills/pyac-vocabulary/SKILL.md` - Working with vocabulary
  - `skills/vliw-gpu-deployment/SKILL.md` - GPU deployment guide

- **Source Code**: See `crates/` for implementation
  - `crates/pyac-vliw-core/` - ISA core (no_std)
  - `crates/pyac/` - Dictionary, compiler, CLI
  - `crates/gpu/` - GPU kernels and runtime

---

**Last Updated**: December 6, 2025  
**Maintained by**: Pyac development team