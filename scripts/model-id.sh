#!/bin/sh
# Print the model that produced the most recent assistant turn in this session.
#
# The source depends on the harness running the script:
#
#   pi            PI_SESSION_FILE points at the session jsonl; every assistant
#                 record carries the model that ran, so the last one is read
#                 from there. PI_MODEL is the fallback when the log is absent.
#   deepseek      DSH_INSTALL_DIR is set and no commandcode session log exists.
#                 The runtime reports the model through PI_MODEL; the history
#                 log at ~/.dsh/dsh-code/history.jsonl carries only user text,
#                 so it cannot answer this question.
#   commandcode   the historical path: ~/.commandcode/projects/<project>/
#                 <session>.jsonl records `model` on every assistant message.
#
# Why not the other sources:
#
#   ~/.commandcode/config.json  holds the configured *default*, which stops
#                               matching the active model as soon as /model is
#                               used.
#   <session>.meta.json         records the model the session *opened* with, so
#                               it goes stale after a switch.
#   introspection               a model cannot read its own id; asking it is not
#                               a source.
#
# Exits non-zero rather than emit a guess. A caller that commits must propagate
# that failure, never sign anyway.
#
# Usage:
#   scripts/model-id.sh            # the model id
#   scripts/model-id.sh --trailer  # Signed-off-by: <model id>

set -eu

if [ -n "${PI_SESSION_FILE:-}" ] && [ -f "$PI_SESSION_FILE" ]; then
    # pi harness: read the last assistant model from the session log.
    model=$(python3 - "$PI_SESSION_FILE" <<'PY' 2>/dev/null || true
import json
import sys

last = None
with open(sys.argv[1], errors="replace") as log:
    for line in log:
        line = line.strip()
        if not line:
            continue
        try:
            record = json.loads(line)
        except ValueError:
            continue
        message = record.get("message") or {}
        if message.get("role") != "assistant":
            continue
        found = record.get("model")
        if found:
            last = found
sys.stdout.write(last or "")
PY
)
    [ -n "$model" ] || model="${PI_MODEL:-}"
elif [ -n "${DSH_INSTALL_DIR:-}" ] && [ -n "${DSH_SESSION_ID:-}" ]; then
    # deepseek harness: read the last assistant model from the session log.
    # The log is zstd-compressed jsonl at ~/.dsh/sessions/<project>/<session>/
    # session.v4.jsonl.zstd; each assistant/message record carries the model
    # under data.message.source.model.
    dsh_log=$(python3 - <<'PY' 2>/dev/null || true
import glob
import os
import sys

home = os.path.expanduser("~/.dsh")
session_id = os.environ.get("DSH_SESSION_ID", "")
if not session_id:
    sys.exit(0)

# Find the session directory matching this session id.
for path in glob.glob(os.path.join(home, "sessions", "*", session_id)):
    log = os.path.join(path, "session.v4.jsonl.zstd")
    if os.path.exists(log):
        sys.stdout.write(log)
        break
PY
)
    if [ -n "$dsh_log" ] && command -v zstdcat >/dev/null 2>&1; then
        model=$(zstdcat "$dsh_log" 2>/dev/null | python3 -c "
import json
import sys

last = None
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        record = json.loads(line)
    except ValueError:
        continue
    if record.get('type') != 'assistant/message':
        continue
    source = (record.get('data') or {}).get('message', {}).get('source') or {}
    found = source.get('model')
    if found:
        last = found
sys.stdout.write(last or '')
" 2>/dev/null || true)
    fi
    [ -n "$model" ] || model="${PI_MODEL:-}"
else
    # commandcode harness: the historical session-log path.
    if ! command -v python3 >/dev/null 2>&1; then
        echo "model-id: python3 is required to read the session records" >&2
        exit 1
    fi
    model=$(python3 - <<'PY'
import glob
import json
import os
import sys

home = os.path.expanduser("~/.commandcode")


def find_repo(start):
    """Walk up from the working directory to the enclosing git repository."""
    path = os.path.realpath(start)
    while True:
        if os.path.isdir(os.path.join(path, ".git")):
            return path
        parent = os.path.dirname(path)
        if parent == path:
            return None
        path = parent


repo_here = find_repo(os.getcwd())
if repo_here is None:
    sys.exit(0)

# Newest live session for this repository. Each live session writes a
# peers/*.json record and keeps updating it; an abandoned record stops moving.
best = None  # (updatedAt, log path)
for path in glob.glob(os.path.join(home, "peers", "*.json")):
    try:
        with open(path, errors="replace") as handle:
            peer = json.load(handle)
    except (OSError, ValueError):
        continue
    session = peer.get("sessionId")
    repo = peer.get("repoRoot") or peer.get("cwd") or ""
    if not session or not repo:
        continue
    if os.path.realpath(repo) != repo_here:
        continue
    project = repo_here.lstrip("/").replace("/", "-")
    for name in (project, "-" + project):
        log = os.path.join(home, "projects", name, session + ".jsonl")
        if not os.path.exists(log):
            continue
        updated = peer.get("updatedAt") or 0
        if best is None or updated > best[0]:
            best = (updated, log)
        break

if best is None:
    sys.exit(0)

last = None
with open(best[1], errors="replace") as log:
    for line in log:
        line = line.strip()
        if not line:
            continue
        try:
            record = json.loads(line)
        except ValueError:
            continue
        if record.get("type") != "message":
            continue
        message = record.get("message") or {}
        if message.get("role") != "assistant":
            continue
        found = record.get("model")
        if found:
            last = found
sys.stdout.write(last or "")
PY
)
fi

if [ -z "$model" ]; then
    echo "model-id: no model record was found for this session" >&2
    exit 1
fi

case "${1:-}" in
    "")         printf '%s\n' "$model" ;;
    --trailer)  printf 'Signed-off-by: %s\n' "$model" ;;
    *)
        echo "model-id: unknown option $1 (use --trailer)" >&2
        exit 1
        ;;
esac