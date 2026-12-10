# pyac

The VLIW implementation: a 16-bit-word instruction set, an execution runtime, and
the multilingual dictionary that lives inside it. Rust only.

This is the lean implementation. It bootstraps itself — it can compile its own
dictionary from source with no JavaScript, no `node`, and no generated tables.

## What is here

```
crates/pyac-vliw-core   the ISA
                        codelets, programlet execution, storage sections,
                        literal and vector encoding, the word codec
crates/pyac             the dictionary and runtime services
                        volume reader/writer, companion indexes, source parser,
                        catalog parser, IWSP evaluator, the pyac and
                        pyac-dictionary CLIs
crates/gpu/shader       SPIR-V compute kernel (Rust-GPU); builds, pipeline cache
                        unproven — see "GPU parity" below
crates/gpu/cuda-kernel  PTX/CUDA kernel
crates/gpu/worker       the GPU runtime service: wgpu + CUDA, HTTP execute API
container/              the CUDA image build (cubin compiled at build time)
dictionary/             the vocabulary: authored source, and how to build it
software-documentation/  all documentation: design-specification/ (the
                         normative specs this code implements), notes/
                         (design notes and handoffs), suggest/ (articles and
                         suggestions), minds/ (model profiles)
```

External dependencies, by crate:

- `pyac-vliw-core` — `spirv-std` (SPIR-V target only). Nothing else.
- `pyac` — `serde`, `serde_json`, `sha2`, `unicode-normalization`.
- `crates/gpu/worker` — `axum`, `base64`, `bytemuck`, `libloading`, `pollster`,
  `serde`, `serde_json`, `sha2`, `tokio`, `wgpu`.

Twelve distinct crates across the workspace. The core, which is the part that
matters for the ISA, has exactly one.

## Build and test

```sh
cargo build --release
cargo test --release
```

A clean clone is green with no dictionary volume present. The full-strength
dictionary gates skip until one exists; see `dictionary/README.md`.

## The dictionary self-hosts

```sh
# compile the glyph source files into the runtime volume
cargo run --release --bin pyac-dictionary -- \
  compile dictionary dictionary/reference.pyac

# what the volume says about a word
cargo run --release --bin pyac-dictionary -- search-dictionaryEntry \
  dictionary/reference.pyac en "noun class"

# apportion the volume back into the committed source layout
cargo run --release --bin pyac-dictionary -- \
  apportion dictionary/reference.pyac /tmp/dictionary-parts
cargo run --release --bin pyac-dictionary -- \
  compile /tmp/dictionary-parts /tmp/back.pyac
cmp dictionary/reference.pyac /tmp/back.pyac
```

## Global dictionary lookup

Build and link the Rust lookup command once:

```sh
cargo build --release --bin pyac
mkdir -p "$HOME/.local/bin"
ln -sfn "$PWD/target/release/pyac" "$HOME/.local/bin/pyac"
```

The link resolves the reference volume from this repository, so no volume copy
is needed. Lookup uses case-marked requests:

```sh
pyac dict from pyac hdiis
pyac dict from pyac kyut hdiis
pyac dict from en computer-address
pyac dict from computer-address
```

The last request uses the system locale to select a language. Results include
their linked English source glosses. `pyac help` and `pyac --help` print the
lookup tutorial.

The same CLI has a bounded English-to-Pyac sentence path. It emits a complete
`.pyac` pack only when the full paragraph resolves; see
[`software-documentation/design-specification/pyac-sentence-lowering.md`](software-documentation/design-specification/pyac-sentence-lowering.md) for the
supported grammar and refusal behavior:

```sh
pyac lower from en text "the dog sees the cat." to file /tmp/result.pyac
pyac lower from en text "the dog that sees the cat sleeps." to file /tmp/result.pyac
```

`compile` takes about 6.5 s for 64,601 entries. Its volume output is **byte-identical**
to the published artifact and it writes the derived `.idx.pyac` companion. The
glyph source and 67 MiB compiled volume are both checked in, so a clone needs no
LFS fetch to build or run the dictionary gates.

`apportion` then `compile` is byte-identical, and apportioning the published volume
recreates every checked-in source file byte for byte. There is no JSON form of the
dictionary.

## The instruction set in one paragraph

A program is a flat stream of 16-word codelets, each 16-bit word. Its first
codelet encodes the header sentence `pyac na do hyik mwah hyif hwus li`; the
remaining codelets are the payload. This crate executes sentences lowered into
codelets: numbers, vectors, conditionals, programlets with routines and frames,
storage sections, and the index-word dispatch that resolves a verb by its case
and noun-class signature. Rust is the normative implementation — see
`software-documentation/design-specification/parity-gate.md`.

## Pyac spelling and pronunciation

Pyac's ASCII spellings represent phonemes. For example, `c` is /ʃ/ (the “sh”
sound), so `ca` is pronounced approximately /ʃä/. The IPA form is a
glyph-by-glyph pronunciation rendering, not a translation or a separate
dictionary identity. The word codec packs glyph codes by position into an HNUC
and reads those fields back; it does not look up each word in a pronunciation
table. The Rust word codec converts between HNUCs, glyph-default ASCII spellings,
raw IPA, and historical `2`/`7` aliases. Glyph `.pya` source writes low/high
tones as `u`/`i`; older `2`/`7` source remains accepted. See [the pronunciation
guide](software-documentation/design-specification/pyac-pronunciation.md) for the correspondence table and format
boundary.

## Relation to `pyash`

`pyash` is the general-intelligence operating system project this was extracted
from. It keeps the language, the applications, the agents, and the runtime. This
repository is the compiled core: the ISA, its execution, and the vocabulary.

The authority story is already settled in the extracted `software-documentation/design-specification/parity-gate.md`: the
JavaScript interpreter is **historical and out of scope**, and the Rust
implementation is normative. This is not a fork of the reference implementation;
it is the reference implementation, separated from the tree it grew in.

Some examples and specifications still live in `pyash` and are linked rather than
copied.

## GPU parity is a constraint, not an add-on

`pyac-vliw-core` is `#![no_std]`, and both GPU kernels call into it directly:

| target | how |
|---|---|
| CPU | `pyac` executes core directly |
| CUDA / PTX | `crates/gpu/cuda-kernel` compiles core for `nvptx64-nvidia-cuda`, then `ptxas` assembles the cubin |
| SPIR-V | `crates/gpu/shader` compiles core via Rust-GPU, but see below |

The CPU and both GPU kernels use the same core, so there is no second semantic
implementation to drift. The CUDA parity script also compares typed CPU and live
GPU results for the same encoded pack.

The **CUDA/PTX path is the proven one.** Build and prove it:

```sh
bash container/pyac-vliw-runtime/command/build.sh          # 90 s, needs Docker + ptxas
docker run -d --rm --name pyac-parity-test --network host --runtime nvidia --gpus all \
  -e PYAC_VLIW_RUNTIME_HOST=127.0.0.1 -e PYAC_VLIW_RUNTIME_PORT=18899 \
  liberit/pyac-vliw-runtime:cuda-sm86-<cubin-sha-prefix>

bash container/pyac-vliw-runtime/command/parity.sh
```

On an RTX 3090 that reports `backend: rust-cuda-cubin`, loads the cubin in 0.13 s
at startup, and returns `1 plus 1 = 2` from the kernel. `parity.sh` exits non-zero
if the GPU disagrees.

The image compiles the cubin at **build** time and the runtime stage copies only
artifacts — service startup never compiles. Startup has a 60-second ceiling.

### Only the CUDA path is proven

The SPIR-V shader **compiles**, and `Dockerfile` validates its memory model, but
the Vulkan pipeline cache is not known to work and has not been demonstrated here.
Do not treat Vulkan as a supported backend on the strength of it building.

The cubin path is the working one: built, loaded, and exercised on an RTX 3090
returning the expected result.

## What is not here yet

`pyac-browser` (wasm/wgpu bindings) still lives in `pyash/rust/`. It has no path
dependency outside what is present, so it moves when it has something to be
proven on.

The RISC-V backend was retired: there is no RISC-V hardware or emulator here to
run its output on, so its only proof was its own executor agreeing with the
interpreter. That is a test of the encoder, not of the destination. When there is
a machine to run on, the backend comes back from `pyash/rust/`.

## Working on the vocabulary

Before changing an entry, the source grammar, the volume format, or the word and
quote encoding, read [`skills/pyac-vocabulary/SKILL.md`](skills/pyac-vocabulary/SKILL.md).
It is plain Markdown, not tied to any tool: the three invariants, the two source
forms, the record grammar, the value encodings, and the traps that have already
cost time. `AGENTS.md` is the orientation for the repository as a whole.

## Licence

Apache 2.0. See `LICENSE`. This crate is extracted from the `pyash` project and
carries the same licence.
