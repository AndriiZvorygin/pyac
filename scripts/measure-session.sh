#!/bin/sh
# Report turns and token usage for one session, by session directory.
#
# This is the measurement half of the strata experiments: `token-usage.sh`
# reports the *current* session, which is the agent that dispatched a subagent,
# not the subagent itself. To cost a delegated run you have to read the child's
# own log, so this script takes a session directory explicitly.
#
# Usage:
#   scripts/measure-session.sh <session-dir>
#   scripts/measure-session.sh --list        # candidate session dirs, newest first
#
# Prints, for the session:
#   turns           number of completed turns
#   assistant       number of assistant messages (one per model step)
#   tools           number of tool calls
#   tokens          input / output / cache-read / total
#   fresh input     input tokens only — the number the prompt controls
#
# Exits non-zero rather than emit a guess if the directory has no log.

set -eu

PROJECT_SLUG=$(printf '%s' "$(cd "$(dirname "$0")/.." && pwd)" | sed 's|/|-|g; s|^|-|; s|$|-|')
# The harness wraps the path in a dash at each end *in addition to* the dash each
# separator becomes, so /home/htaf/pyac/pyac is --home-htaf-pyac-pyac-- (two at
# each end). Add the missing trailing dash rather than re-deriving the rule.
if [ ! -d "$HOME/.dsh/sessions/$PROJECT_SLUG" ] && [ -d "$HOME/.dsh/sessions/${PROJECT_SLUG}-" ]; then
    PROJECT_SLUG="${PROJECT_SLUG}-"
fi
SESSIONS="$HOME/.dsh/sessions/$PROJECT_SLUG"

if [ "${1:-}" = "--list" ]; then
    for dir in $(ls -dt "$SESSIONS"/*/ 2>/dev/null); do
        log="$dir/session.v4.jsonl.zstd"
        [ -f "$log" ] || continue
        first=$(zstdcat "$log" 2>/dev/null | head -1 | python3 -c '
import json,sys
try:
    print(json.load(sys.stdin).get("time",""))
except Exception:
    print("")
' 2>/dev/null || true)
        printf '%s  %s\n' "$(basename "$dir")" "$first"
    done
    exit 0
fi

if [ $# -lt 1 ]; then
    echo "usage: scripts/measure-session.sh <session-dir> | --list" >&2
    exit 2
fi

DIR="$1"
LOG="$DIR/session.v4.jsonl.zstd"
if [ ! -f "$LOG" ]; then
    # Accept a bare session id as well as a directory.
    FOUND=$(find "$HOME/.dsh/sessions" -maxdepth 2 -type d -name "$DIR" 2>/dev/null | head -1)
    if [ -n "$FOUND" ] && [ -f "$FOUND/session.v4.jsonl.zstd" ]; then
        LOG="$FOUND/session.v4.jsonl.zstd"
    else
        echo "measure-session.sh: no session log for $DIR (try --list)" >&2
        exit 1
    fi
fi

zstdcat "$LOG" | python3 -c '
import json, sys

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

turns = 0
assistant = 0
tools = 0
ti = to = tc = 0
for line in sys.stdin:
    try:
        rec = json.loads(line)
    except ValueError:
        continue
    t = rec.get("type")
    if t == "turn/end":
        turns += 1
    elif t == "assistant/message":
        assistant += 1
        u = find_usage(rec.get("data", {}))
        if u:
            ti += u.get("inputTokens", 0)
            to += u.get("outputTokens", 0)
            tc += u.get("cacheReadTokens", 0)
    elif t in ("tool/call", "tool/call/start", "tool/execute"):
        tools += 1

total = ti + to + tc

def human(n):
    if n >= 1_000_000:
        return f"{n / 1_000_000:.1f}M"
    if n >= 1_000:
        return f"{n / 1_000:.1f}k"
    return str(n)

print(f"turns           {turns}")
print(f"assistant       {assistant}")
print(f"tools           {tools}")
print(f"tokens          {human(total)} total = {ti:,} in / {to:,} out / {tc:,} cache-read")
print(f"fresh input     {ti:,}")
'
