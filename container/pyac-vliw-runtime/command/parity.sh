#!/usr/bin/env bash
# Compare the Rust CPU result with a running CUDA worker using identical pack bytes.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."

url="${1:-http://127.0.0.1:18899}"

command -v curl >/dev/null || { printf 'parity: curl is required\n' >&2; exit 2; }
command -v jq >/dev/null || { printf 'parity: jq is required\n' >&2; exit 2; }

health="$(curl --fail-with-body -sS --max-time 10 "$url/health")" || {
  printf 'parity: could not read worker health from %s\n' "$url" >&2
  exit 1
}
backend="$(printf '%s' "$health" | jq -r .backend)"
device="$(printf '%s' "$health" | jq -r .device)"
[[ "$(printf '%s' "$health" | jq -r .gpuReady)" == "true" ]] || {
  printf 'parity: worker reports gpuReady=false: %s\n' "$health" >&2
  exit 1
}
[[ "$backend" == "rust-cuda-cubin" ]] || {
  printf 'parity: expected rust-cuda-cubin, worker reports %s\n' "$backend" >&2
  exit 1
}

cpu_probe="$(cargo run --quiet --release --bin pyac-dictionary -- parity-probe)" || {
  printf 'parity: Rust CPU probe failed\n' >&2
  exit 1
}

python3 - "$url" "$cpu_probe" "$device" <<'PY'
import json
import sys
import urllib.request

url, cpu_probe_json, device = sys.argv[1:]

try:
    cpu_probe = json.loads(cpu_probe_json)
    expected = cpu_probe["result"]
    pack = bytes.fromhex(cpu_probe["packHex"])
    request = urllib.request.Request(
        f"{url}/v1/execute-pack",
        data=pack,
        headers={
            "Content-Type": "application/octet-stream",
            "x-pyac-job-id": "cpu-cuda-parity-probe",
        },
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        gpu_result = json.loads(response.read())
    actual = gpu_result["values"]
    if actual != [expected]:
        raise ValueError(f"CPU returned {[expected]}, CUDA returned {actual}")
except Exception as error:
    print(f"parity: {error}", file=sys.stderr)
    raise SystemExit(1)

print(f"CUDA_PARITY_OK device={device} values={actual}")
PY
