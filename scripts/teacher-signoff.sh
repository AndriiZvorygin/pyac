#!/bin/sh
# Add the teacher's sign-off trailers to the HEAD commit.
#
# Commit trailer convention (AGENTS.md, "Sign the commit with the exact model
# that wrote it"):
#
#   Co-authored-by:  <author model>   who wrote the change (the student, when a
#                                     student made it)
#   harness:         <runtime>        which runtime produced the commit
#   tokens-used:     <author spend>   the author's own tokens, appended by the
#                                     prepare-commit-msg hook
#   Signed-off-by:   <teacher model>  who supervised and verified the change
#   teacher-tokens:  <teacher spend>  the supervising session's tokens
#
# A commit made with no teacher carries only `Co-authored-by:`. The two lines
# this script adds are the teacher's, and they are added by amending the
# author's commit — so run it immediately after verifying a student commit,
# while that commit is still HEAD.
#
# Why amend rather than a follow-up commit: the point of `teacher-tokens:` is
# that the teacher:student split is readable from the history itself. A separate
# sign-off commit would put the teacher's spend on a commit that contains none
# of the work, and the pairing would only be recoverable by reading messages.
#
# Token window. `teacher-tokens:` is measured over the same window as the
# author's `tokens-used:` — from the previous commit to now — so the two numbers
# are directly comparable. The previous commit is HEAD~1, which for a student
# commit is whatever the teacher committed last (typically the previous run's
# log row). That window covers the teacher's dispatch *and* its verification of
# this run, not just the post-commit review; the hook's `tokens-used:` has the
# same property for the student. Pass --since to name the marker explicitly.
#
# Usage:
#   scripts/teacher-signoff.sh                 # sign off HEAD
#   scripts/teacher-signoff.sh --since <ms>    # explicit marker time (epoch ms)
#
# Like the other scripts here, exits non-zero rather than guess: it refuses to
# sign a commit that is not an agent commit, and refuses when the index has
# staged changes, because --amend would sweep them into the commit.

set -eu
cd "$(dirname "$0")/.."

SINCE=""

while [ $# -gt 0 ]; do
    case "$1" in
        --since)
            SINCE="${2:?--since requires an epoch-ms argument}"
            shift 2
            ;;
        -h | --help)
            sed -n '2,40p' "$0"
            exit 0
            ;;
        *)
            echo "teacher-signoff.sh: unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

git rev-parse --verify HEAD >/dev/null 2>&1 || {
    echo "teacher-signoff.sh: no HEAD commit to sign off" >&2
    exit 1
}

# --amend commits whatever is staged. A student may have edits in progress;
# sweeping them into a sign-off would misattribute them to the student's commit.
if ! git diff --cached --quiet; then
    echo "teacher-signoff.sh: the index has staged changes; unstage them first" >&2
    echo "  (git commit --amend would fold them into the signed-off commit)" >&2
    exit 1
fi

MSG=$(git log -1 --format=%B)

if printf '%s\n' "$MSG" | grep -q '^Signed-off-by: '; then
    echo "teacher-signoff.sh: HEAD already carries Signed-off-by; nothing to do" >&2
    exit 0
fi

# A teacher signs off on agent work. A commit with no Co-authored-by trailer is
# not one, and signing it would claim supervision the teacher did not give.
if ! printf '%s\n' "$MSG" | grep -q '^Co-authored-by: '; then
    echo "teacher-signoff.sh: HEAD has no Co-authored-by trailer; not an agent commit" >&2
    exit 1
fi

MODEL=$(scripts/model-id.sh)

# Default window: since the previous commit, matching tokens-used:.
if [ -z "$SINCE" ]; then
    PREV=$(git log -1 --format='%ct' HEAD~1 2>/dev/null || true)
    if [ -n "$PREV" ]; then
        SINCE="${PREV}000"
    fi
fi

if [ -n "$SINCE" ]; then
    TOKENS=$(scripts/token-usage.sh --since "$SINCE" --trailer)
else
    # No parent (first commit in the repository): the whole session is the only
    # honest window.
    TOKENS=$(scripts/token-usage.sh --all --trailer)
fi

# Same numbers as tokens-used:, different trailer name.
TEACHER_TOKENS=$(printf '%s\n' "$TOKENS" | sed 's/^tokens-used: /teacher-tokens: /')

MSGFILE=$(mktemp "${TMPDIR:-/tmp}/teacher-signoff.XXXXXX")
trap 'rm -f "$MSGFILE"' EXIT

{
    printf '%s\n' "$MSG"
    printf 'Signed-off-by: %s\n' "$MODEL"
    printf '%s\n' "$TEACHER_TOKENS"
} >"$MSGFILE"

git commit --amend -F "$MSGFILE" >/dev/null

echo "teacher-signoff.sh: signed off $(git log -1 --format='%h %s')"
echo "  Signed-off-by: $MODEL"
echo "  $TEACHER_TOKENS"