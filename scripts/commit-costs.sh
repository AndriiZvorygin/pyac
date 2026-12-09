#!/bin/sh
# Show the token cost recorded on each recent commit, so student and teacher
# spend are visible per commit rather than only as a running total.
#
# Every agent commit carries a `tokens-used:` trailer, appended by the
# prepare-commit-msg hook from that agent's own session log. A student's commits
# therefore record the student's spend, and the teacher's record the teacher's.
#
# Usage: scripts/commit-costs.sh [count]     (default 15)

set -eu
cd "$(dirname "$0")/.."

COUNT="${1:-15}"

git log -"$COUNT" --format='%h%x09%an%x09%s' | while IFS="$(printf '\t')" read -r hash author subject; do
    trailer=$(git log -1 --format=%B "$hash" | sed -n 's/^tokens-used: //p' | head -1)
    [ -n "$trailer" ] || trailer="(no tokens-used trailer)"
    printf '%s  %-22s %s\n' "$hash" "$(printf '%s' "$author" | cut -c1-22)" "$trailer"
    printf '        %s\n' "$(printf '%s' "$subject" | cut -c1-74)"
done
