#!/usr/bin/env bash
# Compare CPU outputs with the deployed CUDA worker through GPU Housekeeper.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."

url="${PYAC_GPU_HOUSEKEEPER_URL:-http://127.0.0.1:18886}"
target_host="${PYAC_GPU_TARGET_HOST_ID:-mriczo}"
source_user="${PYAC_PROJECTION_SOURCE_USER:-$(id -un)}"
secret_file="${PYAC_GPU_HOUSEKEEPER_SECRET_PYA_PATH:-$HOME/pyac/pyash/configure/secret.pya}"
timeout_seconds="${PYAC_PARITY_TIMEOUT_SECONDS:-1800}"

command -v cargo >/dev/null || { echo "parity: cargo is required" >&2; exit 2; }
command -v curl >/dev/null || { echo "parity: curl is required" >&2; exit 2; }
command -v jq >/dev/null || { echo "parity: jq is required" >&2; exit 2; }
[[ -r "$secret_file" ]] || {
  echo "parity: Housekeeper secret is unreadable: $secret_file" >&2
  exit 2
}

snapshot="$(curl --fail-with-body -sS --max-time 10 "$url/snapshot")" || {
  echo "parity: could not read Housekeeper snapshot from $url" >&2
  exit 1
}
[[ "$(jq -r '.capabilities.pyacVliwRuntimeProtocol // 0' <<<"$snapshot")" == 1 ]] || {
  echo "parity: Housekeeper does not advertise VLIW protocol v1" >&2
  exit 1
}

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
cargo run --quiet --release --bin pyac-dictionary -- parity-probe > "$workdir/cpu-probe.json"

python3 - "$url" "$workdir/cpu-probe.json" "$target_host" "$source_user" "$secret_file" "$workdir" "$timeout_seconds" <<'PY'
import json
import pathlib
import secrets
import subprocess
import sys
import time
import urllib.error
import urllib.request

url, probe_path, target_host, source_user, secret_file, workdir, timeout_text = sys.argv[1:]
timeout_seconds = int(timeout_text)
probe = json.loads(pathlib.Path(probe_path).read_text())
work = pathlib.Path(workdir)


def find_execution_result(value):
    if (
        isinstance(value, dict)
        and isinstance(value.get("values"), list)
        and isinstance(value.get("backend"), str)
    ):
        return value
    if isinstance(value, dict):
        for nested in value.values():
            result = find_execution_result(nested)
            if result is not None:
                return result
    if isinstance(value, list):
        for nested in value:
            result = find_execution_result(nested)
            if result is not None:
                return result
    return None


def find_error_text(value):
    if isinstance(value, str):
        return value
    if isinstance(value, dict):
        text = []
        for key in ("error", "message", "errorMessage", "detail"):
            candidate = value.get(key)
            if isinstance(candidate, str):
                text.append(candidate)
        for nested in value.values():
            text.append(find_error_text(nested))
        return " ".join(part for part in text if part)
    if isinstance(value, list):
        return " ".join(find_error_text(nested) for nested in value)
    return ""


def json_request(path, data=None, headers=None, method=None, timeout=30):
    request = urllib.request.Request(
        f"{url}{path}", data=data, headers=headers or {}, method=method
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return json.loads(response.read())
    except urllib.error.HTTPError as error:
        body = error.read().decode("utf-8", errors="replace")[:1000]
        raise RuntimeError(f"Housekeeper HTTP {error.code} {path}: {body}") from error


probes = [
    ("scalar", probe["result"], probe["packHex"]),
    (
        "dependency-wave",
        probe["dependencyResult"],
        probe["dependencyPackHex"],
    ),
    (
        "vector-dependency-wave",
        probe["vectorDependencyResult"],
        probe["vectorDependencyPackHex"],
    ),
    (
        "sections",
        probe["sectionsResult"],
        probe["sectionsPackHex"],
    ),
    (
        "vector-lanes",
        probe["vectorLaneResult"],
        probe["vectorLanePackHex"],
    ),
    (
        "vector-f64-lanes",
        probe["vectorF64LaneResult"],
        probe["vectorF64LanePackHex"],
    ),
    (
        "vector-argmax",
        probe["maximumIndexResult"],
        probe["maximumIndexPackHex"],
    ),
    (
        "vector-maximum-value",
        probe["maximumValueResult"],
        probe["maximumValuePackHex"],
    ),
    (
        "vector-argmin",
        probe["minimumIndexResult"],
        probe["minimumIndexPackHex"],
    ),
    (
        "vector-minimum-value",
        probe["minimumValueResult"],
        probe["minimumValuePackHex"],
    ),
    (
        "storage-vector-argmax",
        probe["storageMaximumIndexResult"],
        probe["storageMaximumIndexPackHex"],
    ),
    (
        "storage-vector-minimum-value",
        probe["storageMinimumValueResult"],
        probe["storageMinimumValuePackHex"],
    ),
    (
        "vector-wide-lane-ops",
        probe["wideLaneResult"],
        probe["wideLanePackHex"],
    ),
    ("vector-wide-sum", probe["wideSumResult"], probe["wideSumPackHex"]),
    (
        "vector-wide-f64-sum",
        probe["wideF64SumResult"],
        probe["wideF64SumPackHex"],
    ),
    (
        "vector-wide-f64-argmax",
        probe["wideF64ArgmaxResult"],
        probe["wideF64ArgmaxPackHex"],
    ),
    (
        "vector-wide-f64-minimum-value",
        probe["wideF64MinimumResult"],
        probe["wideF64MinimumPackHex"],
    ),
    (
        "vector-wide-f64-argmin",
        probe["wideF64ArgminResult"],
        probe["wideF64ArgminPackHex"],
    ),
    (
        "vector-wide-f64-storage-argmin",
        probe["wideF64StorageArgminResult"],
        probe["wideF64StorageArgminPackHex"],
    ),
    (
        "vector-wide-f64-storage-minimum-value",
        probe["wideF64StorageMinimumResult"],
        probe["wideF64StorageMinimumPackHex"],
    ),
    ("post-reduction-scalar", probe["result"], probe["packHex"]),
    (
        "vector-f64-divide-by-zero",
        None,
        probe["vectorF64DivideByZeroPackHex"],
        "dvis zron",
    ),
    ("excess-return", None, probe["excessReturnPackHex"], "klok hwit"),
    (
        "inadequate-return",
        None,
        probe["inadequateReturnPackHex"],
        "pret hwit",
    ),
]
for ordinal, case in enumerate(probes):
    name, expected, pack_hex = case[:3]
    expected_error = case[3] if len(case) == 4 else None
    pack_path = work / f"{name}.pyac"
    upload_path = work / f"{name}.upload.pyac"
    pack_path.write_bytes(bytes.fromhex(pack_hex))
    handle = f"p{secrets.token_hex(5)}{ordinal}"
    subprocess.run(
        [
            "cargo",
            "run",
            "--quiet",
            "--release",
            "-p",
            "pyac",
            "--bin",
            "pyac-projection-bench",
            "--",
            "authenticate",
            str(pack_path),
            str(upload_path),
            source_user,
            target_host,
            handle,
            secret_file,
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    headers = {
        "Content-Type": "application/vnd.pyac-vliw-upload",
        "X-Pyash-Device-Id": "gpu0",
        "X-Pyash-Target-Host-Id": target_host,
        "X-Pyash-Worker-Id": "pyac-parallel-parity",
        "X-Pyash-Discharge-Allowed": "false",
    }
    submitted = json_request(
        "/submit-pyac",
        data=upload_path.read_bytes(),
        headers=headers,
        method="POST",
        timeout=120,
    )
    remote_id = submitted.get("remoteJobId")
    if not remote_id:
        raise RuntimeError(f"{name}: Housekeeper returned no remoteJobId: {submitted}")

    deadline = time.monotonic() + timeout_seconds
    while time.monotonic() < deadline:
        job = json_request(f"/job/{remote_id}", timeout=30)
        status = job.get("status") or job.get("job", {}).get("status")
        if status in {"success", "succeeded", "complete", "completed"}:
            if expected_error is not None:
                raise RuntimeError(
                    f"{name}: expected CUDA failure containing {expected_error}, job succeeded"
                )
            result = find_execution_result(job)
            if result is None:
                raise RuntimeError(f"{name}: no VLIW result in Housekeeper job: {job}")
            if result["backend"] != "rust-cuda-cubin":
                raise RuntimeError(
                    f"{name}: expected rust-cuda-cubin, received {result['backend']}"
                )
            actual = result["values"]
            if name == "sections":
                actual_sections = {
                    str(section["sectionIndex"]): section["value"]
                    for section in result.get("sections", [])
                }
                if actual_sections != expected:
                    raise RuntimeError(
                        f"{name}: CPU returned {expected}, CUDA returned {actual_sections}"
                    )
            elif actual != [expected]:
                raise RuntimeError(f"{name}: CPU returned {[expected]}, CUDA returned {actual}")
            if name == "dependency-wave" and result.get("cudaDependencyWaveCount", 0) < 4:
                raise RuntimeError(
                    f"{name}: expected dependency graph depth four, including the shared "
                    f"Perlative route, got "
                    f"{result.get('cudaDependencyWaveCount', 0)}"
                )
            if name == "dependency-wave" and result.get("cudaDependencyActionCount", 0) < 5:
                raise RuntimeError(
                    f"{name}: expected all five actions, including the conditional join, "
                    f"on CUDA; got {result.get('cudaDependencyActionCount', 0)}"
                )
            if name == "vector-dependency-wave":
                if result.get("cudaDependencyWaveCount", 0) != 2:
                    raise RuntimeError(
                        f"{name}: expected two dependency waves, got "
                        f"{result.get('cudaDependencyWaveCount', 0)}"
                    )
                if result.get("cudaDependencyActionCount", 0) != 8:
                    raise RuntimeError(
                        f"{name}: expected all eight vector actions on CUDA, got "
                        f"{result.get('cudaDependencyActionCount', 0)}"
                    )
                if result.get("cudaVectorLaneCount", 0) != 0:
                    raise RuntimeError(
                        f"{name}: inline dependency actions should use the dependency "
                        f"worker, got {result.get('cudaVectorLaneCount', 0)} lane actions"
                    )
            if name == "vector-lanes":
                lane_count = result.get("cudaVectorLaneCount", 0)
                dependency_actions = result.get("cudaDependencyActionCount", 0)
                device_operations = dependency_actions + lane_count // 16
                if lane_count % 16 != 0 or device_operations != 7:
                    raise RuntimeError(
                        f"{name}: expected all seven vector operations to run on CUDA "
                        f"(dependency actions plus 16-lane operations), got "
                        f"{dependency_actions} dependency actions and {lane_count} lanes"
                    )
            if name == "vector-f64-lanes":
                lane_count = result.get("cudaVectorLaneCount", 0)
                dependency_actions = result.get("cudaDependencyActionCount", 0)
                device_operations = dependency_actions + lane_count // 4
                if lane_count % 4 != 0 or device_operations != 7:
                    raise RuntimeError(
                        f"{name}: expected all seven float64 vector operations to run "
                        f"on CUDA (dependency actions plus 4-lane operations), got "
                        f"{dependency_actions} dependency actions and {lane_count} lanes"
                    )
            if name in {
                "vector-argmax",
                "vector-maximum-value",
                "vector-argmin",
                "vector-minimum-value",
                "storage-vector-argmax",
                "storage-vector-minimum-value",
            } and result.get("cudaVectorLaneCount", 0) != 65535:
                raise RuntimeError(
                    f"{name}: expected all 65,535 CUDA vector lanes, got "
                    f"{result.get('cudaVectorLaneCount', 0)}"
                )
            if name == "vector-wide-lane-ops" and result.get("cudaVectorLaneCount", 0) != 458745:
                raise RuntimeError(
                    f"{name}: expected seven full-width CUDA elementwise maps (458,745 lanes), got "
                    f"{result.get('cudaVectorLaneCount', 0)}"
                )
            if name == "vector-wide-f64-sum" and result.get("cudaVectorLaneCount", 0) != 0:
                raise RuntimeError(
                    f"{name}: source-order float64 sum must not use the CUDA lane worker, got "
                    f"{result.get('cudaVectorLaneCount', 0)} lane executions"
                )
            if name == "vector-wide-f64-argmax" and result.get("cudaVectorLaneCount", 0) != 65535:
                raise RuntimeError(
                    f"{name}: expected all 65,535 float64 lanes on CUDA, got "
                    f"{result.get('cudaVectorLaneCount', 0)} lane executions"
                )
            if name in {
                "vector-wide-f64-minimum-value",
                "vector-wide-f64-argmin",
                "vector-wide-f64-storage-argmin",
                "vector-wide-f64-storage-minimum-value",
            } and result.get("cudaVectorLaneCount", 0) != 65535:
                raise RuntimeError(
                    f"{name}: expected all 65,535 float64 lanes on CUDA, got "
                    f"{result.get('cudaVectorLaneCount', 0)} lane executions"
                )
            display_values = actual
            if name == "vector-wide-lane-ops":
                vector = actual[0]
                lanes = vector.get("values", [])
                display_values = (
                    f"float32 lanes={len(lanes)} first={lanes[0]} last={lanes[-1]}"
                    if lanes
                    else "float32 lanes=0"
                )
            print(
                f"CUDA_PARITY_OK case={name} device={result.get('device', 'unknown')} "
                f"values={display_values} dependency_depth={result.get('cudaDependencyWaveCount', 0)} "
                f"dependency_actions={result.get('cudaDependencyActionCount', 0)} "
                f"max_in_flight={result.get('cudaDependencyMaxInFlight', 0)} "
                f"overlap_dispatches={result.get('cudaDependencyOverlapDispatchCount', 0)} "
                f"vector_lanes={result.get('cudaVectorLaneCount', 0)}"
            )
            break
        if status in {
            "fail",
            "failed",
            "failure",
            "error",
            "rejected",
            "cancelled",
            "canceled",
        }:
            if expected_error is None:
                raise RuntimeError(f"{name}: Housekeeper job ended as {status}: {job}")
            actual_error = find_error_text(job)
            if expected_error not in actual_error:
                raise RuntimeError(
                    f"{name}: CPU cause {expected_error!r}, CUDA route returned {actual_error!r}"
                )
            print(
                f"CUDA_ERROR_PARITY_OK case={name} device={target_host} cause={expected_error}"
            )
            break
        time.sleep(0.5)
    else:
        raise TimeoutError(f"{name}: Housekeeper job {remote_id} exceeded {timeout_seconds}s")
PY
