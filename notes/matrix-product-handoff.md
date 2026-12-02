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

The caller invokes the programlet for each row it needs. Full `m×n` output
materialization is a later stage, needed only by a consumer that requires it.
The right operand is prepared pre-transposed when its storage section is
authored, so runtime reads remain contiguous.

## Implementation

The shared Rust core extends the existing dot-product store to accept a rank-two
left operand when `SEQUENCE_WAY` provides its row. A rank-two left operand
requires a rank-two right operand. The counted-loop effect analysis recognizes
the fixed `atindex` parameter separately from the loop's `LOCATIVE` index, so
the existing parallel loop planner can assign each output lane independently.
This adds no instruction or execution model.

The core test `rowwise_matrix_product_selects_a_left_row_and_transposed_right_rows`
uses a 2×3 left matrix and a 768×3 pre-transposed right matrix. It verifies the
768-lane output, the loop plan, and equality between sequential execution and
isolated loop iterations.

## Verification and measurements

The 768×768×768 probe selected row 384 and returned all 768 lanes with exact
CPU/GPU bit parity on Mriczo's RTX 3090. It performs 589,824 multiply-accumulate
operations (about 1.18 million FLOPs).

| Measurement | Result |
| --- | ---: |
| CPU sequential median, seven samples | 25.845 ms |
| CPU parallel median, 12 workers, seven samples | 15.071 ms |
| CUDA kernel, one timed sample after warmup | 3.703 ms |
| Housekeeper wall, one timed sample after warmup | 1,837 ms |
| CUDA speedup over sequential CPU for this row | 6.98× |

The row's measured CUDA throughput is about 0.319 GFLOP/s. Housekeeper wall
time includes admission, queue, and transfer overhead. These figures measure
one output row; the 768-row sweep has not been measured.

| Check | Result |
| --- | --- |
| `cargo test --release -q` | Passed |
| `gpu_parity_shape` | 5 passed; shared core remains `no_std` and device kernels build |
| Rowwise CUDA canary | Bit-identical 768-lane vector on NVIDIA GeForce RTX 3090 |
| Housekeeper parity suite | 21 execution probes and 3 expected-error probes passed |
| Worker deployment | New CUDA image retained on Mriczo; Housekeeper remained running |
| Cubin SHA-256 | `4ceaf06b9cd67d567f0b7121666227228075d188d852b71b8af544d705e51ce1` |

Stage 1 is implemented and verified on CPU and CUDA. A consumer can invoke the
programlet once per left row; materializing a full `m×n` output remains a later
stage for a consumer that needs it. Vulkan pipeline execution remains
unproven.
