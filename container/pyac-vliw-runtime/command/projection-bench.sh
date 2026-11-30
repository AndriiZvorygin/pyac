#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

url="${PYAC_GPU_HOUSEKEEPER_URL:-http://127.0.0.1:18886}"
target_host="${PYAC_GPU_TARGET_HOST_ID:-mriczo}"
iterations="${PYAC_PROJECTION_BENCH_ITERATIONS:-5}"

command -v cargo >/dev/null || { echo "projection-bench: cargo is required" >&2; exit 2; }
command -v curl >/dev/null || { echo "projection-bench: curl is required" >&2; exit 2; }
command -v jq >/dev/null || { echo "projection-bench: jq is required" >&2; exit 2; }
command -v base64 >/dev/null || { echo "projection-bench: base64 is required" >&2; exit 2; }
[[ "$iterations" =~ ^[1-9][0-9]*$ ]] || { echo "projection-bench: iterations must be positive" >&2; exit 2; }

snapshot="$(curl --fail-with-body -sS --max-time 10 "$url/snapshot")"
[[ "$(jq -r '.capabilities.pyacVliwRuntimeProtocol // 0' <<<"$snapshot")" == 1 ]] || {
  echo "projection-bench: Housekeeper does not advertise VLIW protocol v1" >&2
  exit 1
}

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
cargo run --quiet --release -p pyac --bin pyac-projection-bench -- prepare "$workdir"
base64 -w 0 "$workdir/projection.pyac" > "$workdir/projection.pyac.b64"
source_user="${PYAC_PROJECTION_SOURCE_USER:-$(id -un)}"
source_worker="pyac-projection-bench"
handle_seed="$(date -u +%Y%m%dT%H%M%S)-$$"
wall_times=()

run_job() {
  local ordinal="$1" handle response remote_id started finished wall_ms status deadline submit_code
  handle="pyac-768-projection-${handle_seed}-${ordinal}"
  response="$workdir/response-${ordinal}.json"
  jq -n \
    --rawfile packBase64 "$workdir/projection.pyac.b64" \
    --arg handleId "$handle" \
    --arg username "$source_user" \
    --arg sourceWorker "$source_worker" \
    --arg hostId "$target_host" \
    --arg targetHost "$target_host" \
    '{
      handleId: $handleId,
      runtimeName: "vliw",
      profileName: "pyac-vliw-rust-gpu",
      workerId: $sourceWorker,
      deviceId: "gpu0",
      targetHostId: $targetHost,
      dischargeAllowed: false,
      source: {username: $username, hostId: $hostId, workerId: $sourceWorker},
      routing: {},
      jobSpec: {
        kind: "pyac-pack-execute",
        resourceRequest: {vramRequiredMb: 64},
        payload: {packBase64: $packBase64}
      }
    }' > "$workdir/job-${ordinal}.json"

  started="$(date +%s%N)"
  if ! submit_code="$(curl -sS --max-time 120 \
    --output "$workdir/submit-${ordinal}.json" --write-out '%{http_code}' \
    -H 'Content-Type: application/json' \
    --data-binary "@$workdir/job-${ordinal}.json" "$url/submit")"; then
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

  deadline=$((SECONDS + 300))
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
        wall_times+=("$wall_ms")
        return 0
        ;;
      fail|failed|error|rejected|cancelled|canceled)
        echo "projection-bench: Housekeeper job $remote_id ended as $status: $job" >&2
        return 1
        ;;
    esac
    sleep 0.5
  done
  echo "projection-bench: Housekeeper job $remote_id did not finish within five minutes" >&2
  return 1
}

# One warmup removes first-request effects; the remaining jobs form the wall-time sample.
run_job warmup
for ((iteration = 1; iteration <= iterations; iteration++)); do
  run_job "$iteration"
done

median="$(printf '%s\n' "${wall_times[@]}" | sort -n | awk '{ values[NR]=$1 } END { print values[int((NR+1)/2)] }')"
cpu_ms="$(jq -r '.cpuMedianMs' "$workdir/expected.json")"
ratio="$(awk -v cpu="$cpu_ms" -v gpu="$median" 'BEGIN { if (gpu == 0) print "inf"; else printf "%.2fx", cpu/gpu }')"
echo "PROJECTION_BENCH_OK runs=$iterations width=$((768)) cpu_median_ms=$cpu_ms housekeeper_wall_median_ms=$median cpu_to_service_ratio=$ratio housekeeper=$url target=$target_host"
