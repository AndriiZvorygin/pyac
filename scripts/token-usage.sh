#!/bin/sh
# Print the token usage for this session, optionally scoped to turns since a
# marker time (the previous commit).
#
# The source is the DeepSeek harness session log:
#   ~/.dsh/sessions/<project>/<session-id>/session.v4.jsonl.zstd
# Every `assistant/message` record carries a `usage` block with inputTokens,
# outputTokens, and cacheReadTokens. Cache reads are the bulk of real
# consumption (~50x fresh input this session), so they are reported alongside,
# never folded into input.
#
# `totalTokens` on each record is the context size at that turn (input + cache
# read), not a per-turn sum; adding those across turns double-counts and is
# deliberately ignored here.
#
# Usage:
#   scripts/token-usage.sh                    # turns since the last commit
#   scripts/token-usage.sh --since <epoch-ms> # explicit marker time instead
#   scripts/token-usage.sh --trailer          # tokens-used: <line> for a commit
#
# The default scope is "since the last commit": the script reads the HEAD
# commit's timestamp and reports only the turns after it, so each commit's
# trailer carries what that commit's work consumed. Pass --all for the whole
# session. Like model-id.sh, exits non-zero rather than emit a guess.

set -eu

SINCE=""
TRAILER=0
ALL=0

while [ $# -gt 0 ]; do
    case "$1" in
        --since)
            SINCE="${2:?--since requires an epoch-ms argument}"
            shift 2
            ;;
        --trailer)
            TRAILER=1
            shift
            ;;
        --all)
            ALL=1
            shift
            ;;
        *)
            echo "token-usage.sh: unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

# Default scope: since the last commit. The HEAD timestamp is the marker; a
# repository with no commits yet falls back to the whole session.
if [ -z "$SINCE" ] && [ "$ALL" -eq 0 ]; then
    HEAD_TIME=$(git log -1 --format='%ct' 2>/dev/null || true)
    if [ -n "$HEAD_TIME" ]; then
        SINCE="${HEAD_TIME}000"
    fi
fi

# Locate the session log. DSH_SESSION_ID names the active session; the project
# directory slug is derived from the working directory the same way the harness
# stores it: every path separator becomes a dash, with an extra dash at each
# end, so /home/htaf/pyac/pyac becomes --home-htaf-pyac-pyac--. If the derived
# slug does not exist, fall back to the single directory matching the session id.
if [ -z "${DSH_SESSION_ID:-}" ]; then
    echo "token-usage.sh: DSH_SESSION_ID is not set; cannot find the session log" >&2
    exit 1
fi

PROJECT_SLUG=$(printf '%s' "$(pwd)" | sed 's|/|-|g; s|^|-|; s|$|-|')
SESSION_DIR="$HOME/.dsh/sessions/$PROJECT_SLUG/$DSH_SESSION_ID"

if [ ! -f "$SESSION_DIR/session.v4.jsonl.zstd" ]; then
    # The slug rule above is a guess about the harness's naming; find the real
    # directory by session id rather than guessing again.
    SESSION_DIR=$(find "$HOME/.dsh/sessions" -maxdepth 2 -type d -name "$DSH_SESSION_ID" 2>/dev/null | head -1)
fi

if [ -z "$SESSION_DIR" ]; then
    echo "token-usage.sh: no session directory for $DSH_SESSION_ID under ~/.dsh/sessions" >&2
    exit 1
fi

LOG="$SESSION_DIR/session.v4.jsonl.zstd"

if [ ! -f "$LOG" ]; then
    echo "token-usage.sh: no session log at $LOG" >&2
    exit 1
fi

# The python program is passed via -c so that stdin stays connected to the
# zstdcat pipe; a heredoc would consume stdin as the program text.
zstdcat "$LOG" | python3 -c '
import json, sys

since_ms = int(sys.argv[1]) if sys.argv[1] else None

def find_usage(o):
    if isinstance(o, dict):
        if "usage" in o and isinstance(o["usage"], dict) and "inputTokens" in o["usage"]:
            return o["usage"]
        for v in o.values():
            r = find_usage(v)
            if r:
                return r
    elif isinstance(o, list):
        for v in o:
            r = find_usage(v)
            if r:
                return r

all_turns = []
current = None
for line in sys.stdin:
    try:
        rec = json.loads(line)
    except ValueError:
        continue
    t = rec.get("type")
    if t == "turn/start":
        current = {"start": rec.get("time"), "in": 0, "out": 0, "cache": 0}
    elif t == "assistant/message" and current is not None:
        u = find_usage(rec.get("data", {}))
        if u:
            current["in"] += u.get("inputTokens", 0)
            current["out"] += u.get("outputTokens", 0)
            current["cache"] += u.get("cacheReadTokens", 0)
    elif t == "turn/end" and current is not None:
        all_turns.append(current)
        current = None

# The turn in progress has no turn/end yet; include it so a commit made
# mid-turn still reports its own consumption.
if current is not None and (current["in"] or current["out"] or current["cache"]):
    all_turns.append(current)

turns = all_turns
if since_ms is not None:
    turns = [t for t in turns if (t.get("start") or 0) >= since_ms]

# A commit made immediately after the previous one can land before any new
# turn has started; the marker then excludes every turn and the trailer would
# be empty. Fall back to the most recent turn so the trailer always carries
# the work that produced the commit.
if not turns:
    turns = all_turns[-1:]

if not turns:
    sys.stderr.write("token-usage.sh: no usage records found\n")
    sys.exit(1)

ti = sum(t["in"] for t in turns)
to = sum(t["out"] for t in turns)
tc = sum(t["cache"] for t in turns)
total = ti + to + tc

def human(n):
    if n >= 1_000_000:
        return f"{n / 1_000_000:.1f}M"
    if n >= 1_000:
        return f"{n / 1_000:.1f}k"
    return str(n)

line = (f"{human(total)} total = {human(ti)} in / {human(to)} out / "
        f"{human(tc)} cache-read")
print(f"tokens-used: {line}")
' "${SINCE}"