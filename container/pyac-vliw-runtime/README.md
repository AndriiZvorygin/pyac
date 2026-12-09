# Rust PyAC VLIW Runtime

This service owns the Rust VLIW interpreter process and its selected backend
(Vulkan or CUDA cubin). GPU Housekeeper is a separate scheduler: it admits jobs,
starts and stops this container, and remains running while the worker is
updated. Updating the worker does not rebuild or restart Housekeeper.

## CUDA validation and deployment

The CUDA image runs the same Rust semantics core, including typed dispatch,
from an offline-assembled `sm_86` cubin. The CUDA and Vulkan images are separate
deployment paths; use the CUDA commands below for cubin changes. Host-specific
verification history is recorded in `software-documentation/design-specification/rust-vliw-verification-ledger.md`.
Housekeeper uses the same `pyac-pack-execute` execution protocol for both
backends. The CUDA image includes only the runtime, cubin, and build metadata:
there is no PTX, compiler, or fallback to Vulkan or CPU.

PyAC v1 codelet inputs stay 16-bit through CPU and CUDA execution. The shared
semantics core reads either `u16` or `u32` sources and widens one word only when
accessing its semantic value; dispatch directories and result records remain
`u32`. CUDA validates a borrowed pack view and uploads the original codelet
payload bytes directly, without a pack-sized `u32` expansion. The WebGPU/WGSL
path converts at its own `u32` storage-buffer boundary and keeps the same pack
format and runtime behavior.

Build on Mriczo, not SWAC. The build needs Docker, the host CUDA 12.8
`ptxas` at `/usr/local/cuda/bin/ptxas`, and the installed Rust toolchain
`nightly-2026-08-15` with `rust-src`, `llvm-tools`, and
`llvm-bitcode-linker`. `command/build.sh` compiles the cubin and runtime binary
on the host, then assembles the image from those artifacts. This keeps Ubuntu
package mirrors out of the build path. The runtime image contains only compiled
artifacts, never a compiler or toolchain.

The repo workflow checklist is [the VLIW GPU deployment skill](../../skills/vliw-gpu-deployment/SKILL.md).

### Normal CUDA deployment

Build only (no service replacement):

```sh
bash container/pyac-vliw-runtime/command/build.sh
```

Build, replace the VLIW worker container, and benchmark it through the
still-running Housekeeper:

```sh
bash container/pyac-vliw-runtime/command/build.sh mriczo
```

Passing a host runs the CUDA canary; its default mode is `deploy`. The worker
container is replaced directly while Housekeeper holds and resumes only VLIW
admission. Housekeeper itself is not restarted. After the canary reaches worker
readiness, `deploy` keeps the candidate active even if a benchmark check fails,
so the failure can be inspected without another reload. The previous worker is
kept stopped as the rollback target. A failure before candidate readiness
restores the previous worker automatically.

The canary requires an existing `pyac-vliw-runtime` container and a verified
rollback target. It submits through Housekeeper's authenticated raw
`/submit-pyac` endpoint, not its JSON `/submit` endpoint. The sender wraps the
canonical `.pyac` pack in Housekeeper's legacy transport frame; the Rust worker
unwraps that frame before decoding the unchanged canonical pack. The shared key
defaults to `~/pyac/pyash/configure/secret.pya`; set
`PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH` if it is elsewhere.

The canary builds a real framed PyAC pack for a 768x768 row-major float32
projection. One VLIW programlet loops over all 768 matrix rows and writes each
dot-product result into a declared working-storage output vector. The pack is
submitted to Housekeeper, and all 768 GPU output lanes are checked bit for bit
against the Rust CPU interpreter. The CPU reference reports sequential and
host-parallel `execute_pack` timing, a powers-of-two worker sweep through the
maximum, the best measured worker count, and separate storage-preparation time.
The host and CUDA paths share the core's
loop eligibility plan and execute the same per-iteration interpreter entry
point. One warmup job is
followed by one timed GPU job by default; only timed jobs contribute to the GPU
medians. The report includes both CPU medians, CUDA kernel median, Housekeeper
wall-time median, and kernel/service-to-CPU ratios. Housekeeper wall time
includes job admission, queueing, service handling, GPU work, and readback.

After deploying a cubin that changes programlet execution, run
`bash container/pyac-vliw-runtime/command/parity.sh`. It submits the scalar
baseline and a programlet with two independent local writes plus a dependent
write through Housekeeper, then compares their CUDA values with the Rust CPU
results. The sentence dependency waves currently execute serially inside one
CUDA worker thread; this parity probe verifies that the CUDA interpreter uses
the same scheduler path and semantics, not intra-wave GPU parallel speedup.

To measure the already active worker without replacing its container, run:

```sh
bash container/pyac-vliw-runtime/command/projection-bench.sh
```

The default is one warmup plus one timed job. Set
`PYAC_PROJECTION_BENCH_ITERATIONS` to change the timed job count,
`PYAC_PROJECTION_BENCH_TIMEOUT_SECONDS` to change the per-job queue wait, and
`PYAC_GPU_HOUSEKEEPER_URL` or `PYAC_GPU_TARGET_HOST_ID` to target another
Housekeeper host. `PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH` selects the local key
file. The request is admitted by Housekeeper with discharge disabled; the
script never opens a direct GPU-service endpoint.

The build tags the image `cuda-sm86-<cubin-sha>` and records the source revision
and checkout state in `cubin.metadata.pya`. To build and verify without retaining
the new worker, or to manage an already-built image directly:

```sh
bash container/pyac-vliw-runtime/command/build.sh mriczo verify
bash container/pyac-vliw-runtime/command/cuda-canary.sh mriczo <CUDA_IMAGE> verify
bash container/pyac-vliw-runtime/command/cuda-canary.sh swac <CUDA_IMAGE> verify
bash container/pyac-vliw-runtime/command/cuda-canary.sh mriczo <CUDA_IMAGE>
bash container/pyac-vliw-runtime/command/cuda-canary.sh mriczo <CUDA_IMAGE> rollback
```

Manual `docker build` must pass the tool context:
`--build-context cuda-tools=/usr/local/cuda/bin` and `--network=host`; the
builder's embedded DNS does not resolve the package archive on Mriczo.

`verify` restores the old worker after the canary, whether the comparison passes
or fails. `deploy` keeps the candidate active once it is ready, even when the
comparison fails; inspect the result and run the printed rollback command if the
old worker should be restored. `rollback` requires the candidate image tag from
the deployment and restores its matching stopped backup. To repeat measurements
on an already deployed image, run `projection-bench.sh` instead of deploying the
same image again. If rollback cannot be verified, VLIW admission stays held for
recovery. Do not compile a cache during startup or reuse an artifact from a
different GPU architecture.

The internal HTTP contract is protocol version 1. The framed pack's uint32
`total_bytes` field is the wire-format ceiling; the former 16 MiB software cap
has been removed. Practical host/GPU memory or storage-binding limits can
still reject a particular allocation with an explicit error.

- `GET /health` returns `ready`, `protocolVersion`, and available worker slots.
- `POST /v1/execute` accepts `{protocolVersion, jobId, jobSpec}` where
  `jobSpec.kind` is `pyac-pack-execute` and `jobSpec.payload.packBase64` is the
  canonical PyAC pack. Housekeeper uses the raw pack endpoint to avoid base64
  expansion. Immutable storage descriptors and payload bytes are bound as
  separate read-only GPU inputs; named rank-one float32/float64 vectors and
  rank-two float matrices participate in dot products beyond the inline lane
  limit. Independent `myocpfun` sections are dispatched as
  separate workgroups.
- The response includes `ok`, `backend`, `device`, and typed `values`. For a
  sectioned pack it also includes named `sections` and `completionOrder`; those
  are in actual completion order, and each record retains its source
  `sectionIndex` and HNUC name. Raw shaders, arbitrary source code, and
  arbitrary commands are not accepted.

The service binds inside Docker only. It publishes no host port and joins the
Housekeeper's private Docker network. The Housekeeper's API remains the only
job admission path. GPU access is granted to this container, while per-device
execution admission remains in Housekeeper.

## Legacy Vulkan install/update path

Use this section only when intentionally deploying the Vulkan image. It is a
separate workflow from the CUDA/cubin commands above. For CUDA updates, use
`command/build.sh <host>` and the Housekeeper-routed canary.
`command/deploy.sh` builds and installs the Vulkan pipeline-cache path; do not
use it to deploy or roll back a CUDA cubin.

The first rollout has two steps so Housekeeper never points at a missing
container:

1. From the repository root, run
   `container/pyac-vliw-runtime/command/deploy.sh`. It builds the separate
   image and creates the
   stopped runtime container if absent. If Housekeeper does not advertise
   `pyacVliwRuntimeProtocol: 1` in `/snapshot`, the script stops there without
   changing the running service.
2. Deploy the updated Housekeeper image once in a planned maintenance window.
   Rerun `container/pyac-vliw-runtime/command/deploy.sh` after the snapshot
   advertises protocol v1.

On later code or shader updates, rerunning
`container/pyac-vliw-runtime/command/deploy.sh` builds the
runtime image first, asks Housekeeper to hold new VLIW duties and drain active
VLIW jobs, compiles all three Vulkan pipelines into a persistent, GPU-specific
artifact file, and only then recreates `pyac-vliw-runtime`. The artifact is
stored at `~/.local/share/pyash/pyac-vliw/pyac_vliw_pipeline_cache.bin` and
mounted read-only by the service. This file is the GPU driver's compiled
pipeline data; the `.spv` file in the image is an input to that compilation,
not the final GPU artifact. The service requires the saved artifact and will
fail startup if it is missing or rejected. It must not silently create an
empty cache or fall back to compilation. The new service must become ready
within 60 seconds. There is no longer a long startup wait or timeout override.

The deploy helper retains the latest pipeline compiler output at
`~/.local/share/pyash/pyac-vliw/pipeline-cache-build.log`. The conformance
command extracts per-pipeline build times from that log when available;
otherwise it records cached pipeline-load times from runtime logs. Each run
also writes a dated `.pya` metrics record under
`artifacts/YYYYMMDD-NNNN-rust-vliw-conformance/result.pya`, including separate
CPU request wall times, local worker queue/wall and separately timestamped
Housekeeper queue/active/round-trip GPU timings, remote job identity, service
pack decode and slot/lock waits, GPU buffer/command setup, submit-to-
readback wait, result decode, and Vulkan timestamp-query compute-pass duration
when the adapter supports it. Runtime timings are preserved for expected-error
responses too. It also records executable and shader sizes/hashes,
pipeline-cache identity, device, and test outcomes. The report is written on
both pass and failure. `kernelGpuMs` is the GPU timestamp interval around the
compute pass; `submitWaitReadbackMs` is host-observed submit, synchronization,
and map/readback time, not kernel execution time.
`Housekeeper active` measures the remote job interval, while `worker wall`
includes local dispatch and waiting for the remote terminal result. Neither is
a substitute for the Vulkan kernel timestamp.

After readiness, Housekeeper resumes queued VLIW work. Ollama, ComfyUI, Strata,
and the Housekeeper process are not restarted. If artifact generation or the
runtime update fails, the helper restores the prior runtime when available;
dispatch remains held if rollback cannot be verified.

This contract follows the November 18, 2026 startup incident: Rust-GPU had
already emitted SPIR-V to disk, but runtime `create_compute_pipeline` calls
still invoked the NVIDIA driver compiler before binding the HTTP listener. A
30-minute readiness allowance hid that build/runtime boundary error. The
required deliverable is now the persisted GPU pipeline artifact, generated
before service replacement and loaded by the service.

Useful checks:

```sh
curl -fsS http://127.0.0.1:18886/runtime/vliw
curl -fsS http://127.0.0.1:18886/queue
docker inspect pyac-vliw-runtime --format '{{.State.Status}}'
```

The host must already have the `gpu-housekeeper_default` Docker network, the
NVIDIA Container Toolkit, Vulkan loader support, and the host NVIDIA Vulkan
ICD JSON at `/usr/share/vulkan/icd.d/nvidia_icd.json` (or set
`NVIDIA_VULKAN_ICD_PATH`). The HTTP API is unauthenticated and must remain on
this trusted internal network; do not publish port `18887` to the host or
internet.

The runtime stage uses Ubuntu 24.04's Vulkan loader. The older Ubuntu 22.04
loader could not initialize the host's NVIDIA Vulkan ICD on Mriczo, even
though CUDA devices and the ICD libraries were visible inside the container.
