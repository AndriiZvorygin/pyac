#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

url="${PYAC_GPU_HOUSEKEEPER_URL:-http://127.0.0.1:18886}"
target_host="${PYAC_GPU_TARGET_HOST_ID:-mriczo}"
iterations="${PYAC_PROJECTION_BENCH_ITERATIONS:-1}"
wait_seconds="${PYAC_PROJECTION_BENCH_TIMEOUT_SECONDS:-1800}"

command -v cargo >/dev/null || { echo "projection-bench: cargo is required" >&2; exit 2; }
command -v curl >/dev/null || { echo "projection-bench: curl is required" >&2; exit 2; }
command -v jq >/dev/null || { echo "projection-bench: jq is required" >&2; exit 2; }
command -v od >/dev/null || { echo "projection-bench: od is required" >&2; exit 2; }
command -v tr >/dev/null || { echo "projection-bench: tr is required" >&2; exit 2; }
[[ "$iterations" =~ ^[1-9][0-9]*$ ]] || { echo "projection-bench: iterations must be positive" >&2; exit 2; }
(( iterations <= 99 )) || { echo "projection-bench: iterations must be 99 or fewer" >&2; exit 2; }
[[ "$wait_seconds" =~ ^[1-9][0-9]*$ ]] || { echo "projection-bench: timeout must be a positive number of seconds" >&2; exit 2; }

snapshot="$(curl --fail-with-body -sS --max-time 10 "$url/snapshot")"
[[ "$(jq -r '.capabilities.pyacVliwRuntimeProtocol // 0' <<<"$snapshot")" == 1 ]] || {
  echo "projection-bench: Housekeeper does not advertise VLIW protocol v1" >&2
  exit 1
}

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
cargo run --quiet --release -p pyac --bin pyac-projection-bench -- prepare "$workdir"
cargo run --quiet --release -p pyac --bin pyac-projection-bench -- prepare-sweep "$workdir/sweep"
source_user="${PYAC_PROJECTION_SOURCE_USER:-$(id -un)}"
source_host="${PYAC_PROJECTION_SOURCE_HOST_ID:-$target_host}"
source_worker="pyac-projection-bench"
secret_file="${PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH:-$HOME/pyac/pyash/configure/secret.pya}"
[[ -r "$secret_file" ]] || {
  echo "projection-bench: Housekeeper secret file is unreadable: $secret_file (set PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH)" >&2
  exit 2
}
handle_seed="$(od -An -N5 -tx1 /dev/urandom | tr -d ' \n')"
wall_times=()
kernel_times=()

run_job() {
  local ordinal="$1" handle response remote_id started finished wall_ms status deadline submit_code
  handle="p${handle_seed}${ordinal}"
  response="$workdir/response-${ordinal}.json"
  cargo run --quiet --release -p pyac --bin pyac-projection-bench -- authenticate \
    "$workdir/projection.pyac" "$workdir/upload-${ordinal}.pyac" \
    "$source_user" "$source_host" "$handle" "$secret_file"

  started="$(date +%s%N)"
  if ! submit_code="$(curl -sS --max-time 120 \
    --output "$workdir/submit-${ordinal}.json" --write-out '%{http_code}' \
    -H 'Content-Type: application/vnd.pyac-vliw-upload' \
    -H 'X-Pyash-Device-Id: gpu0' \
    -H "X-Pyash-Target-Host-Id: $target_host" \
    -H "X-Pyash-Worker-Id: $source_worker" \
    -H 'X-Pyash-Discharge-Allowed: false' \
    --data-binary "@$workdir/upload-${ordinal}.pyac" "$url/submit-pyac")"; then
      echo "projection-bench: Housekeeper submission transport failed" >&2
      return 1
  fi
  local submit
  submit="$(cat "$workdir/submit-${ordinal}.json")"
  if [[ "$submit_code" != 2* ]]; then
    echo "projection-bench: Housekeeper submission HTTP $submit_code: $submit" >&2
    return 1
  fi
  remote_id="$(jq -r '.remoteJobId // empty' <<<"$submit")"
  [[ -n "$remote_id" ]] || {
    echo "projection-bench: Housekeeper did not return remoteJobId: $submit" >&2
    return 1
  }

  deadline=$((SECONDS + wait_seconds))
  while (( SECONDS < deadline )); do
    local job
    job="$(curl --fail-with-body -sS --max-time 10 "$url/job/$remote_id")"
    status="$(jq -r '.status // .job.status // empty' <<<"$job")"
    case "$status" in
      success|succeeded|complete|completed)
        printf '%s\n' "$job" > "$response"
        finished="$(date +%s%N)"
        wall_ms="$(( (finished - started) / 1000000 ))"
        cargo run --quiet --release -p pyac --bin pyac-projection-bench -- \
          verify "$workdir" "$response" "$wall_ms"
        local kernel_ms
        kernel_ms="$(jq -r '[.. | objects | select(.runtimeTimingMs.kernelGpuMs? != null) | .runtimeTimingMs.kernelGpuMs][0] // empty' "$response")"
        [[ "$kernel_ms" =~ ^[0-9]+([.][0-9]+)?$ ]] || {
          echo "projection-bench: Housekeeper response has no CUDA kernel timing" >&2
          return 1
        }
        if [[ "$ordinal" != "0" ]]; then
          wall_times+=("$wall_ms")
          kernel_times+=("$kernel_ms")
        fi
        return 0
        ;;
      fail|failed|error|rejected|cancelled|canceled)
        echo "projection-bench: Housekeeper job $remote_id ended as $status: $job" >&2
        return 1
        ;;
    esac
    sleep 0.5
  done
  echo "projection-bench: Housekeeper job $remote_id did not finish within ${wait_seconds}s" >&2
  return 1
}

# One warmup removes first-request effects; the remaining jobs form the wall-time sample.
run_job 0
for ((iteration = 1; iteration <= iterations; iteration++)); do
  run_job "$iteration"
done

median="$(printf '%s\n' "${wall_times[@]}" | sort -n | awk '{ values[NR]=$1 } END { if (NR % 2) print values[(NR+1)/2]; else printf "%.3f", (values[NR/2]+values[NR/2+1])/2 }')"
kernel_median="$(printf '%s\n' "${kernel_times[@]}" | sort -n | awk '{ values[NR]=$1 } END { if (NR % 2) print values[(NR+1)/2]; else printf "%.3f", (values[NR/2]+values[NR/2+1])/2 }')"
cpu_ms="$(jq -r '.cpuSequentialMedianMs' "$workdir/expected.json")"
cpu_parallel_ms="$(jq -r '.cpuParallelMedianMs' "$workdir/expected.json")"
cpu_parallel_workers="$(jq -r '.cpuParallelWorkers' "$workdir/expected.json")"
cpu_parallel_speedup="$(jq -r '.cpuParallelSpeedup' "$workdir/expected.json")"
cpu_best_ms="$(jq -r '.cpuBestMedianMs' "$workdir/expected.json")"
cpu_best_workers="$(jq -r '.cpuBestWorkers' "$workdir/expected.json")"
cpu_best_speedup="$(jq -r '.cpuBestSpeedup' "$workdir/expected.json")"
cpu_storage_prepare_ms="$(jq -r '.cpuStoragePreparationMedianMs' "$workdir/expected.json")"
cpu_worker_scaling="$(jq -r '.cpuWorkerScaling | map("\(.workers):\((((.medianMs * 1000) | round) / 1000))ms") | join(",")' "$workdir/expected.json")"
kernel_vs_cpu="$(awk -v cpu="$cpu_ms" -v gpu="$kernel_median" 'BEGIN { if (cpu == 0) print "inf"; else printf "%.1fx", gpu/cpu }')"
kernel_vs_parallel_cpu="$(awk -v cpu="$cpu_parallel_ms" -v gpu="$kernel_median" 'BEGIN { if (cpu == 0) print "inf"; else printf "%.1fx", gpu/cpu }')"
wall_vs_cpu="$(awk -v cpu="$cpu_ms" -v wall="$median" 'BEGIN { if (cpu == 0) print "inf"; else printf "%.1fx", wall/cpu }')"
echo "PROJECTION_BENCH_OK runs=$iterations width=768 cpu_sequential_median_ms=$cpu_ms cpu_parallel_median_ms=$cpu_parallel_ms cpu_parallel_workers=$cpu_parallel_workers cpu_parallel_speedup=${cpu_parallel_speedup}x cpu_best_median_ms=$cpu_best_ms cpu_best_workers=$cpu_best_workers cpu_best_speedup=${cpu_best_speedup}x cpu_storage_prepare_median_ms=$cpu_storage_prepare_ms cpu_worker_scaling=$cpu_worker_scaling cuda_kernel_median_ms=$kernel_median cuda_kernel_vs_cpu=${kernel_vs_cpu} cuda_kernel_vs_parallel_cpu=${kernel_vs_parallel_cpu} housekeeper_wall_median_ms=$median housekeeper_wall_vs_cpu=${wall_vs_cpu} housekeeper=$url target=$target_host"

bench_bin="$PWD/target/release/pyac-projection-bench"
run_sweep_job() {
  local ordinal="$1" handle response remote_id started finished wall_ms status deadline submit_code submit job kernel_ms
  handle="s${handle_seed}${ordinal}"
  response="$workdir/sweep-response-${ordinal}.json"
  "$bench_bin" authenticate "$workdir/sweep/matrix-sweep.pyac" "$workdir/sweep-upload-${ordinal}.pyac" \
    "$source_user" "$source_host" "$handle" "$secret_file"

  started="$(date +%s%N)"
  if ! submit_code="$(curl -sS --max-time 120 \
    --output "$workdir/sweep-submit-${ordinal}.json" --write-out '%{http_code}' \
    -H 'Content-Type: application/vnd.pyac-vliw-upload' \
    -H 'X-Pyash-Device-Id: gpu0' \
    -H "X-Pyash-Target-Host-Id: $target_host" \
    -H "X-Pyash-Worker-Id: $source_worker" \
    -H 'X-Pyash-Discharge-Allowed: false' \
    --data-binary "@$workdir/sweep-upload-${ordinal}.pyac" "$url/submit-pyac")"; then
    echo "projection-bench: Housekeeper matrix sweep submission transport failed" >&2
    return 1
  fi
  submit="$(cat "$workdir/sweep-submit-${ordinal}.json")"
  if [[ "$submit_code" != 2* ]]; then
    echo "projection-bench: Housekeeper matrix sweep submission HTTP $submit_code: $submit" >&2
    return 1
  fi
  remote_id="$(jq -r '.remoteJobId // empty' <<<"$submit")"
  [[ -n "$remote_id" ]] || {
    echo "projection-bench: Housekeeper matrix sweep returned no remoteJobId: $submit" >&2
    return 1
  }

  deadline=$((SECONDS + wait_seconds))
  while (( SECONDS < deadline )); do
    job="$(curl --fail-with-body -sS --max-time 10 "$url/job/$remote_id")"
    status="$(jq -r '.status // .job.status // empty' <<<"$job")"
    case "$status" in
      success|succeeded|complete|completed)
        printf '%s\n' "$job" > "$response"
        finished="$(date +%s%N)"
        wall_ms="$(( (finished - started) / 1000000 ))"
        "$bench_bin" verify-sweep "$workdir/sweep" "$response" "$wall_ms"
        kernel_ms="$(jq -r '[.. | objects | select(.runtimeTimingMs.kernelGpuMs? != null) | .runtimeTimingMs.kernelGpuMs][0] // empty' "$response")"
        [[ "$kernel_ms" =~ ^[0-9]+([.][0-9]+)?$ ]] || {
          echo "projection-bench: matrix sweep response has no CUDA kernel timing" >&2
          return 1
        }
        kernel_source="$(jq -r '[.. | objects | select(.runtimeTimingMs.kernelTimingSource? != null) | .runtimeTimingMs.kernelTimingSource][0] // empty' "$response")"
        [[ "$kernel_source" == "cuda-event-section-parallel-loop" ]] || {
          echo "projection-bench: matrix sweep did not use the row×lane CUDA path (kernelTimingSource=${kernel_source:-missing})" >&2
          return 1
        }
        if [[ "$ordinal" != "0" ]]; then
          sweep_wall_times+=("$wall_ms")
          sweep_kernel_times+=("$kernel_ms")
        fi
        return 0
        ;;
      fail|failed|error|rejected|cancelled|canceled)
        echo "projection-bench: Housekeeper matrix sweep $remote_id ended as $status: $job" >&2
        return 1
        ;;
    esac
    sleep 0.5
  done
  echo "projection-bench: Housekeeper matrix sweep $remote_id did not finish within ${wait_seconds}s" >&2
  return 1
}

[[ -x "$bench_bin" ]] || { echo "projection-bench: built benchmark binary is missing" >&2; exit 2; }
sweep_wall_times=()
sweep_kernel_times=()
run_sweep_job 0
for ((iteration = 1; iteration <= iterations; iteration++)); do
  run_sweep_job "$iteration"
done

sweep_wall_median="$(printf '%s\n' "${sweep_wall_times[@]}" | sort -n | awk '{ values[NR]=$1 } END { if (NR % 2) print values[(NR+1)/2]; else printf "%.3f", (values[NR/2]+values[NR/2+1])/2 }')"
sweep_kernel_median="$(printf '%s\n' "${sweep_kernel_times[@]}" | sort -n | awk '{ values[NR]=$1 } END { if (NR % 2) print values[(NR+1)/2]; else printf "%.3f", (values[NR/2]+values[NR/2+1])/2 }')"
sweep_cpu_ms="$(jq -r '.cpuSequentialMedianMs' "$workdir/sweep/matrix-sweep.json")"
sweep_cpu_parallel_ms="$(jq -r '.cpuParallelMedianMs' "$workdir/sweep/matrix-sweep.json")"
sweep_cpu_workers="$(jq -r '.cpuParallelWorkers' "$workdir/sweep/matrix-sweep.json")"
sweep_cuda_gflops="$(awk -v ms="$sweep_kernel_median" 'BEGIN { printf "%.3f", 905969664 / (ms * 1000000) }')"
sweep_wall_gflops="$(awk -v ms="$sweep_wall_median" 'BEGIN { printf "%.6f", 905969664 / (ms * 1000000) }')"
echo "MATRIX_SWEEP_BENCH_OK timed_runs=$iterations warmups=1 shape=768x768x768 rows_verified=768 cpu_sequential_median_ms=$sweep_cpu_ms cpu_parallel_median_ms=$sweep_cpu_parallel_ms cpu_parallel_workers=$sweep_cpu_workers cuda_kernel_path=cuda-event-section-parallel-loop cuda_kernel_ms=$sweep_kernel_median cuda_kernel_gflops=$sweep_cuda_gflops housekeeper_wall_ms=$sweep_wall_median housekeeper_wall_gflops=$sweep_wall_gflops one_request_per_sweep=true housekeeper=$url target=$target_host"
