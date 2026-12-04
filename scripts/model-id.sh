#!/bin/sh
# Print the model that produced the most recent assistant turn in this session.
#
# Why not the other sources:
#
#   ~/.commandcode/config.json  holds the configured *default*, which stops
#                               matching the active model as soon as /model is
#                               used. `cmd config get model` reads it and
#                               therefore reports the wrong model.
#   <session>.meta.json         records the model the session *opened* with, so
#                               it goes stale after a switch.
#   introspection               a model cannot read its own id; asking it is not
#                               a source.
#
# The session log at ~/.commandcode/projects/<project>/<session>.jsonl records
# `model` on every assistant message and an explicit `model_change` event on
# each switch, so the last assistant record is the model that actually ran.
# Sessions switch models often, which is why this reads the log and not the
# session's opening model.
#
# The log is located through ~/.commandcode/peers/*.json, which each live session
# writes with its own sessionId, repoRoot, and model. COMMANDCODE_SCRATCHPAD is
# not used: it can name a scratch directory (for example a taste-onboarding one)
# that has no session log at all.
#
# Parsing is done with python3's json module, not a regex: the log contains
# assistant text that quotes `"type":"message"` and model ids verbatim, so a
# pattern match would false-positive on a message that merely mentions a model.
#
# Usage:
#   scripts/model-id.sh            # deepseek/deepseek-v4.1-flash
#   scripts/model-id.sh --trailer  # Signed-off-by: deepseek/deepseek-v4.1-flash
#
# Exits non-zero rather than emit a guess. A caller that commits must propagate
# that failure, never sign anyway.

set -eu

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

if [ -z "$model" ]; then
    echo "model-id: no live session log with an assistant model record was found" >&2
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
