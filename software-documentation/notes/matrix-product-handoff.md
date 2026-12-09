# `zric hwet` product: row-wise B2

Date: 2026-12-02. This implements Stage 1 of the revised
[`matrix-product-handoff-revision.md`](~/.commandcode/plans/matrix-product-handoff-revision.md).

## Vocabulary and operation

The existing `kl6m psas` (`SCALAR_WORD PRODUCE_WORD`) dot product is the
reduction operation. The relevant matrix concept is `zric hwet`, cited to Open
English WordNet 2025 `n:08284561-n` (“a rectangular array of quantities or
expressions set out by rows and columns”). The Sequence-way case `pwoh`
(`0x6127`) is the existing `atindex` case. No new vocabulary or verb is needed.

## Stage 1 semantics

For `A` of shape `m×k` and a row-major, pre-transposed `Bᵀ` of shape `n×k`,
one programlet call computes one row of `C = A·B`:

- `ACCUSATIVE` supplies rank-two `A`.
- `INSTRUMENTAL` supplies rank-two `Bᵀ`.
- `SEQUENCE_WAY` (`atindex`) supplies the selected row of `A`.
- The loop's `LOCATIVE` current index selects a row of `Bᵀ` and the same output
  lane.
- Both selected rows must have equal lengths. A mismatch or out-of-range row
  returns `ERROR_VECTOR_WIDTH`.
- The existing ascending-lane dot-product order is preserved.
- The output row is written to a caller-owned mutable float32 vector and
  returned as a working-storage reference. Up to 65,535 lanes are supported;
  a 768-column row fits.

The caller can place one named section per output row in a single sectioned
pack. Every section invokes the row programlet with its own left-row index;
the pack returns all output row vectors together. The current benchmark sends
the complete 768-row sweep as one `.pyac` request, not as standalone row jobs.
The right operand is prepared pre-transposed when its storage section is
authored, so runtime reads remain contiguous. The result is a set of returned
row vectors; a single rank-two mutable output binding is not introduced.

## Implementation

The shared Rust core extends the existing dot-product store to accept a rank-two
left operand when `SEQUENCE_WAY` provides its row. A rank-two left operand
requires a rank-two right operand. The counted-loop effect analysis recognizes
the fixed `atindex` parameter separately from the loop's `LOCATIVE` index, so
the existing parallel loop planner can assign each output lane independently.
This adds no instruction or execution model. The 768-row benchmark packet has
768 independently named sections, each with a counted 768-lane output loop.
The host verifies that every section has the same certified loop plan. CUDA
flattens `(section, loop index)` into one work-item range and executes the full
set in one kernel launch. This lets the GPU parallelize across both output rows
and columns while preserving the one-pack, one-request interface.
This sectioned matrix kernel is separate from CUDA's per-action
dependency-wave worker, which handles eligible flat programlets. The CPU pack
executor can also schedule eligible actions inside section bodies when its
worker budget permits.

The core test `rowwise_matrix_product_selects_a_left_row_and_transposed_right_rows`
uses a 2×3 left matrix and a 768×3 pre-transposed right matrix. It verifies the
768-lane output, the loop plan, and equality between sequential execution and
isolated loop iterations.

## Verification and measurements

The earlier single-row 768×768×768 probe selected row 384 and returned all 768
lanes with exact CPU/GPU bit parity on Mriczo's RTX 3090. It performs 589,824
multiply-accumulate operations (about 1.18 million FLOPs).

| Measurement | Result |
| --- | ---: |
| CPU sequential median, seven samples | 25.845 ms |
| CPU parallel median, 12 workers, seven samples | 15.071 ms |
| CUDA kernel, one timed sample after warmup | 3.703 ms |
| Housekeeper wall, one timed sample after warmup | 1,837 ms |
| CUDA speedup over sequential CPU for this row | 6.98× |

The row's measured CUDA throughput is about 0.319 GFLOP/s. Housekeeper wall
time includes admission, queue, and transfer overhead. Those historical figures
measure one output row only. The full-sweep pack is 5,303,744 bytes. The fresh
SWAC deployment processed all 768 rows from that pack in one Housekeeper job
and one CUDA kernel launch, with every row bit-identical to the CPU reference.

| Full sweep measurement on SWAC's RTX 3060 | Result |
| --- | ---: |
| CPU sequential median, three samples | 12,989.615 ms |
| CPU parallel median, 12 workers, three samples | 3,015.797 ms |
| CUDA kernel, previous serial-per-section path | 32,204.871 ms |
| CUDA kernel, row×lane parallel path, one timed sample after warmup | 1,606.741 ms |
| Housekeeper wall, row×lane path, one timed sample after warmup | 7,560 ms |
| One-job result check | All 768 rows matched bit-for-bit |

The row×lane path is about 20× faster than the previous serial-per-section
kernel, 8.08× faster than sequential CPU execution, and 1.88× faster than the
12-worker CPU run. Housekeeper wall time includes admission, queue, and transfer
overhead. A repeated one-row projection on the same RTX 3060 measured 3.413 ms,
with CPU sequential/12-worker medians of 21.619/9.372 ms. That one-row figure is
not a full-matrix timing: the sweep returns 768 output rows in the same
interval. In this matrix run, the 12 CPU workers were assigned across sections
with one inner worker per row; these timings measure row-level CPU parallelism,
not the separate per-action dependency-wave CPU adapter.

| Check | Result |
| --- | --- |
| `cargo test --release -q` | Passed |
| `gpu_parity_shape` | 5 passed; shared core remains `no_std` and device kernels build |
| Rowwise CUDA canary | Bit-identical 768-lane vector on NVIDIA GeForce RTX 3090 |
| Full 768-row CUDA sweep | One Housekeeper job and one CUDA launch; all 768 rows passed exact CPU comparison on SWAC's RTX 3060 |
| Housekeeper parity suite | 21 execution probes and 3 expected-error probes passed on SWAC's RTX 3060 |
| One-row projection repeat | 3.413 ms CUDA kernel on SWAC's RTX 3060 |
| Worker deployment | Fresh CUDA image retained on SWAC; Housekeeper remained running |
| Cubin SHA-256 | `2c83a9c59af817995316d1b9ae4f3a8c6f4e8273ae2e18ca7a34d2d15b10f2df` |

The row operation is implemented and verified on CPU and CUDA, and the current
one-request sweep returns all 768 result rows in a single pack. A persistent
rank-two mutable output binding remains a separate future capability. Vulkan
pipeline execution remains unproven.
