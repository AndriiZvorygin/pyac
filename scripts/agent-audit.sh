#!/bin/sh
# Report every source file in crates/ that exceeds the 16 KB limit.
#
# The limit is a reviewability rule, not a style preference: a file too large to
# read in one pass is a file whose diff gets taken on trust, which is how a
# weakened test survives review. AGENTS.md, "Keep every file under 16 KB".
#
# Usage:
#   scripts/agent-audit.sh           # list offenders, exit 1 if any
#   scripts/agent-audit.sh --check   # same, but exit 0 always (CI reporting)
#
# Measured in bytes, matching the rule as stated. Sorted largest first so the
# worst offender is the first line.

set -eu

LIMIT=16384
CHECK_ONLY=0
case "${1:-}" in
    "")        ;;
    --check)   CHECK_ONLY=1 ;;
    *)
        echo "agent-audit: unknown option $1 (use --check)" >&2
        exit 2
        ;;
esac

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

# `find -size` counts blocks, so the size is read directly to compare bytes.
offenders=$(find crates -name '*.rs' -type f -not -path '*/target/*' -print | while IFS= read -r file; do
    bytes=$(wc -c < "$file" | tr -d ' ')
    if [ "$bytes" -gt "$LIMIT" ]; then
        printf '%s %s\n' "$bytes" "$file"
    fi
done | sort -rn)

if [ -z "$offenders" ]; then
    printf 'all files in crates/ are under %s bytes\n' "$LIMIT"
    exit 0
fi

count=$(printf '%s\n' "$offenders" | wc -l | tr -d ' ')
printf '%s file(s) over %s bytes:\n\n' "$count" "$LIMIT"
printf '%s\n' "$offenders" | while IFS=' ' read -r bytes file; do
    kb=$((bytes / 1024))
    printf '  %5s KB  %s\n' "$kb" "$file"
done

[ "$CHECK_ONLY" -eq 1 ] && exit 0
exit 1
