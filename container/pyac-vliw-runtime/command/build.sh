#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

usage() {
  printf 'usage: %s [swac|mriczo] [deploy|verify]\n' "$0" >&2
  exit 2
}
host="${1:-}"
mode="${2:-deploy}"
if [[ $# -gt 0 ]]; then
  case "$host" in swac | mriczo) ;; *) usage ;; esac
  case "$mode" in verify | deploy) ;; *) usage ;; esac
fi

command -v docker >/dev/null 2>&1 || {
  printf 'build: docker is required\n' >&2
  exit 2
}
[[ -x /usr/local/cuda/bin/ptxas ]] || {
  printf 'build: /usr/local/cuda/bin/ptxas is required (CUDA 12.8 on the build host)\n' >&2
  exit 2
}
command -v cargo >/dev/null 2>&1 || {
  printf 'build: cargo is required on the build host\n' >&2
  exit 2
}
command -v rustup >/dev/null 2>&1 || {
  printf 'build: rustup is required on the build host\n' >&2
  exit 2
}

revision="$(git rev-parse HEAD)"
checkout=clean
[[ -z "$(git status --porcelain --untracked-files=no)" ]] || checkout=dirty
nightly=nightly-2026-08-15
rustup run "$nightly" rustc --version >/dev/null 2>&1 || {
  printf 'build: install pinned toolchain with rust-src: rustup toolchain install %s --profile minimal --component rust-src --component llvm-tools --component llvm-bitcode-linker\n' "$nightly" >&2
  exit 2
}
rustup component list --toolchain "$nightly" --installed | grep -qx rust-src || {
  printf 'build: pinned toolchain %s needs rust-src\n' "$nightly" >&2
  exit 2
}

build_dir="$(mktemp -d)"
metadata=""
trap 'rm -rf "$build_dir"; [[ -z "$metadata" ]] || rm -f "$metadata"' EXIT
RUSTFLAGS='-C target-cpu=sm_86' cargo "+$nightly" rustc --locked --release \
  --manifest-path crates/gpu/cuda-kernel/Cargo.toml \
  --target nvptx64-nvidia-cuda \
  -Z build-std=core -Z build-std-features=compiler-builtins-mem
/usr/local/cuda/bin/ptxas -v -arch=sm_86 \
  crates/gpu/cuda-kernel/target/nvptx64-nvidia-cuda/release/pyac_vliw_cuda_kernel.ptx \
  -o "$build_dir/pyac_vliw_gpu_kernel.cubin"
cubin_sha="$(sha256sum "$build_dir/pyac_vliw_gpu_kernel.cubin" | cut -d' ' -f1)"
PYAC_VLIW_BUILD_CUBIN_SHA256="$cubin_sha" cargo build --locked --release \
  --features cuda --manifest-path crates/gpu/worker/Cargo.toml \
  --bin pyac-vliw-runtime
install -m 0755 target/release/pyac-vliw-runtime "$build_dir/pyac-vliw-runtime"
compiler="$(rustc "+$nightly" --version)"
assembler="$(ptxas --version | sed -n 's/^Cuda compilation tools, //p')"
printf 'su name source revision ob text "%s" be text ya\nsu name source checkout ob text "%s" be text ya\nsu name kernel abi ob num 1 be number ya\nsu name device target ob text "sm_86" be text ya\nsu name cubin sha256 ob text "%s" be text ya\nsu name rust compiler ob text "%s" be text ya\nsu name cuda assembler ob text "%s" be text ya\n' \
  "$revision" "$checkout" "$cubin_sha" "$compiler" "$assembler" \
  > "$build_dir/cubin.metadata.pya"

base="liberit/pyac-vliw-runtime:cuda-sm86-build-${revision:0:12}"
DOCKER_BUILDKIT=1 docker build \
  --file container/pyac-vliw-runtime/Dockerfile.cuda \
  --build-context "artifacts=$build_dir" \
  --tag "$base" \
  .

container="$(docker create "$base")"
metadata="$(mktemp)"
docker cp "$container:/service/cubin.metadata.pya" "$metadata" >/dev/null
docker rm "$container" >/dev/null

image_cubin_sha="$(sed -n 's/^.*su name cubin sha256 ob text "\([0-9a-f]\{64\}\)" be text ya$/\1/p' "$metadata")"
if [[ -z "$image_cubin_sha" || "$image_cubin_sha" != "$cubin_sha" ]]; then
  printf 'build: could not read the cubin hash from the image metadata\n' >&2
  exit 1
fi
image="liberit/pyac-vliw-runtime:cuda-sm86-${image_cubin_sha:0:16}"
docker tag "$base" "$image"
docker rmi "$base" >/dev/null 2>&1 || true

printf 'CUDA_IMAGE=%s\nCUBIN_SHA256=%s\nSOURCE_REVISION=%s\nSOURCE_CHECKOUT=%s\n' \
  "$image" "$image_cubin_sha" "$revision" "$checkout"

if [[ -n "$host" ]]; then
  bash container/pyac-vliw-runtime/command/cuda-canary.sh "$host" "$image" "$mode"
fi
