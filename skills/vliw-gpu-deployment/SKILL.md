---
name: vliw-gpu-deployment
description: Build, deploy, verify, measure, and roll back the Rust PyAC VLIW CUDA worker through GPU Housekeeper. Use for CUDA cubin changes or GPU service tests.
---

# Deploying the VLIW GPU worker

This repository owns the Rust VLIW worker and its CUDA cubin. GPU Housekeeper is
a separate scheduler and job queue. A worker deployment replaces the
`pyac-vliw-runtime` container; it does not rebuild or restart Housekeeper.

## Pick the command for the task

Run these from the repository root on Mriczo. The host needs Docker, CUDA 12.8
`ptxas` at `/usr/local/cuda/bin/ptxas`, and the installed pinned nightly
`nightly-2026-08-15` with `rust-src`, `llvm-tools`, and `llvm-bitcode-linker`.
The build compiles the cubin and worker locally, then packages those artifacts
into the runtime image. Do not use a stale cubin or rebuild the Housekeeper.

```sh
# Build the CUDA image only. This does not replace a running worker.
bash container/pyac-vliw-runtime/command/build.sh

# Build, replace the worker, and run the Housekeeper canary. deploy is default.
bash container/pyac-vliw-runtime/command/build.sh mriczo

# Build and temporarily verify; restore the previous worker at the end.
bash container/pyac-vliw-runtime/command/build.sh mriczo verify

# Measure the already active worker without replacing its container.
bash container/pyac-vliw-runtime/command/projection-bench.sh

# Restore the stopped worker saved by a retained deployment.
bash container/pyac-vliw-runtime/command/cuda-canary.sh mriczo <CUDA_IMAGE> rollback
```

`build.sh` prints the image tag and full cubin SHA-256. The image tag includes
the cubin hash. Pass that printed tag to `cuda-canary.sh` when managing an
already-built image. A canary requires an existing worker and a verified
rollback target; it stops before switching if those checks fail.

## What deployment does

Before changing the worker, the canary checks that no non-VLIW GPU job is
running. It exits before stopping VLIW if the GPU is occupied, avoiding a
CUDA out-of-memory failure while another model is resident. Once idle, it asks
Housekeeper to hold VLIW admission and drain active VLIW jobs, then stops and
renames the worker container. It starts the image with the new
cubin, checks that `/health` reports `rust-cuda-cubin` and the expected device
within 60 seconds, and resumes VLIW admission through Housekeeper. Housekeeper
stays running throughout.

After readiness, the canary submits a 768×768 projection and the complete
768×768×768 product of **matrices**, Pyac key `zric hwet` (Open English
WordNet 2025 `n:08284561-n`), through Housekeeper. It compares every output
lane bit-for-bit with the Rust CPU interpreter. The matrix product is one
5.3 MB `.pyac` pack and one Housekeeper job containing all 768 independent row
sections. Each row section uses counted Sequence-way `atindex` (`pwoh`, HNUC
`0x6127`) to select its left row, then a counted loop's Locative index to
select the pre-transposed right row and output lane. The host requires every
section to pass the same certified loop plan, then CUDA maps each `(section,
loop index)` pair to a work item in one launch. General section packets use up
to 256 CUDA blocks that reuse interpreter frames while striding across section
ordinals. The matrix sweep remains one worker request and one device launch.
Section metadata grows with the packet; section ordinals are represented as
`u32` at the device boundary.
The projection reports sequential
and host-parallel `execute_pack` times, a powers-of-two worker sweep through the maximum, the
best measured worker count, storage-preparation time, CUDA kernel time, and
Housekeeper wall time. The matrix sweep reports sequential and host-parallel
CPU medians, CUDA kernel time, and Housekeeper wall time. It also requires
`kernelTimingSource=cuda-event-section-parallel-loop`, so a passing sweep proves
that the row×lane path ran. CPU paths use the same interpreter as the device
worker. Timed GPU samples exclude their warmups.
Housekeeper wall time includes admission and queue delays; use `kernelGpuMs`
to inspect GPU compute time. The default run is one warmup and one timed job for
each probe.

Housekeeper's idle reaper can stop the VLIW container with SIGTERM after the
queue drains. It leaves Housekeeper running and keeps the candidate container
and cubin installed. To run another parity probe against that same image,
start `pyac-vliw-runtime` and verify its `/health` response from the
`gpu-housekeeper` container; a new cubin still goes through the build-and-deploy
script.

After a CUDA change, run the Housekeeper parity suite as well:

```sh
bash container/pyac-vliw-runtime/command/parity.sh
```

It submits scalar, dependency-wave, section-order, and vector-lane `.pyac`
fixtures through Housekeeper and checks each result against the CPU reference.
The vector dependency fixture runs all seven existing inline elementwise
operations, then a dependent vector add. It requires two dependency waves, all
eight actions to report through the CUDA dependency worker, and zero lane-worker
actions for that fixture. The probe first checks that the Rust CPU scheduler
returns the same vector as source-order execution of that `.pyac` program.
The vector fixture adds two 16-lane float32 vectors, takes elementwise maximum
and minimum, then multiplies, subtracts, and divides by scalars and applies
`exponential`. Binary vector actions read the left vector from `source` and the
right vector from comitative case `mwah`. The suite requires all 112 lane executions to be reported by the
CUDA lane worker. A separate 128-lane argmax fixture checks first-index tie
behavior across multiple reduction stages and requires all 128 input lanes to be
reported by the CUDA reduction worker.
The maximum-reduction path reads a counted type-6 quote directly and supports
its full 16-bit lane count without copying through the 16-lane local vector
frame. This is specific to reduction; other local vector operations retain
their own width limits. The minimum operation uses the Pyac compound
`psec bwit` (*"the smallest possible quantity"*) and reuses the same CUDA maximum kernel by
flipping the float32 sign bit before and after reduction. Housekeeper fixtures
use the full 65,535-lane count, check argmax, maximum value, argmin, and minimum
value, and put equal extrema in the final two lanes. A final scalar request
checks that the CUDA context
remains usable after reductions. The worker sets CUDA's context stack limit to
32 KiB at initialization; the section interpreter's compiled frame is 9.4 KiB,
and section parity fails with `CUresult 700` under the default limit.

`deploy` is deliberately persistent: once the new worker is ready, it remains
active even if the comparison fails. Inspect the error and use the printed
rollback command if the previous worker should be restored. A failure before
candidate readiness triggers automatic recovery. If recovery cannot be
verified, VLIW admission stays held for manual recovery.

`verify` is the temporary mode: it restores the previous worker after the
canary, whether the comparison passes or fails. `rollback` restores the stopped
backup from a retained deployment. Do not run the same retained image through
the canary again: its rollback container name is already reserved. Use
`projection-bench.sh` for repeat measurements without another worker reload.

## Housekeeper submission format

The canary uses the authenticated raw `/submit-pyac` endpoint. Do not send
`packBase64` to JSON `/submit`: Housekeeper validates that path using its older
transport framing. The raw upload carries an authentication frame and a job
frame. The job frame wraps the canonical `.pyac` bytes; the Rust worker removes
the outer legacy transport frame and validates the inner canonical pack before
execution.

The client reads the shared key from
`~/pyac/pyash/configure/secret.pya`. Set
`PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH` to select another key file. Never print
or commit the key. Housekeeper jobs remain the only route to GPU execution;
port 18887 is private to the Docker network.

## Benchmark controls and checks

- `PYAC_PROJECTION_BENCH_ITERATIONS` sets timed jobs (default `1`).
- `PYAC_PROJECTION_BENCH_TIMEOUT_SECONDS` sets the per-job Housekeeper queue
  wait (default `1800`).
- `PYAC_GPU_HOUSEKEEPER_URL` and `PYAC_GPU_TARGET_HOST_ID` select the
  Housekeeper endpoint and destination.
- `PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH` selects the local authentication key.

Housekeeper may have other GPU jobs ahead of the projection. The benchmark
waits for its own job; do not restart Housekeeper or cancel unrelated queued
work to shorten the measurement.

For local checks after worker changes:

```sh
cargo fmt --all --check
cargo test --release -p pyac-vliw-gpu-worker --bin pyac-vliw-runtime
cargo build --release -p pyac --bin pyac-projection-bench
bash -n container/pyac-vliw-runtime/command/build.sh \
  container/pyac-vliw-runtime/command/cuda-canary.sh \
  container/pyac-vliw-runtime/command/projection-bench.sh
```

For deployment status, check the worker container and query health from the
Housekeeper container; the worker has no host-published port:

```sh
docker inspect pyac-vliw-runtime --format '{{.State.Status}} {{.Image}}'
docker exec gpu-housekeeper python3 -c 'import json,urllib.request; r=json.load(urllib.request.urlopen("http://pyac-vliw-runtime:18887/health", timeout=3)); print(json.dumps({k:r.get(k) for k in ("ready","backend","device")}))'
```
