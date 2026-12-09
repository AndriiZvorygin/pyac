#!/bin/sh
# Relate prompt complexity to token cost, and split cost between student and
# teacher.
#
# Usage:
#   scripts/cost-curve.sh --apprentice <session> [--teacher <session|this>] \
#                         --task <task-file> [--label <name>]
#
# Three quantities, each measured, none inferred:
#
#   complexity   the task's own structure, counted from the task file and the
#                diff it produced. NOT a judgement of difficulty.
#   cost         tokens, from the session logs.
#   split        student share of total tokens, against the 80:20 expectation.
#
# Exit status 0 always: a report, not a gate.

set -eu
cd "$(dirname "$0")/.."

APPRENTICE=""
TEACHER=""
TASK=""
LABEL=""
REV=""

while [ $# -gt 0 ]; do
    case "$1" in
        --apprentice) APPRENTICE="${2:?}"; shift 2 ;;
        --teacher)    TEACHER="${2:?}";    shift 2 ;;
        --task)       TASK="${2:?}";       shift 2 ;;
        --label)      LABEL="${2:?}";      shift 2 ;;
        --rev)        REV="${2:?}";        shift 2 ;;
        -*) echo "cost-curve.sh: unknown option $1" >&2; exit 2 ;;
        *)  echo "cost-curve.sh: unexpected argument $1" >&2; exit 2 ;;
    esac
done

[ -n "$APPRENTICE" ] || { echo "cost-curve.sh: --apprentice is required" >&2; exit 2; }

# Token counts come from measure-session.sh, which reads the log directly.
session_tokens() {
    scripts/measure-session.sh "$1" 2>/dev/null | python3 -c '
import re, sys
for line in sys.stdin:
    if line.startswith("tokens"):
        numbers = [int(n.replace(",", "")) for n in re.findall(r"[\d,]+", line.split("=", 1)[1])]
        print(sum(numbers))
        break
else:
    print(0)
'
}

session_calls() {
    scripts/measure-session.sh "$1" 2>/dev/null | python3 -c '
import sys
for line in sys.stdin:
    if line.startswith("tools"):
        print(int(line.split()[1]))
        break
else:
    print(0)
'
}

STUDENT_TOKENS=$(session_tokens "$APPRENTICE")
STUDENT_CALLS=$(session_calls "$APPRENTICE")

echo "== cost =="
echo "label            ${LABEL:-unnamed}"
echo "apprentice       $APPRENTICE"
echo "apprentice calls $STUDENT_CALLS"
echo "apprentice tok   $STUDENT_TOKENS"

TEACHER_TOKENS=0
if [ -n "$TEACHER" ]; then
    if [ "$TEACHER" = "this" ]; then
        TEACHER="${DSH_SESSION_ID:?DSH_SESSION_ID is not set}"
    fi
    TEACHER_TOKENS=$(session_tokens "$TEACHER")
    echo "teacher          $TEACHER"
    echo "teacher tok      $TEACHER_TOKENS"
fi

TOTAL=$((STUDENT_TOKENS + TEACHER_TOKENS))
if [ "$TOTAL" -gt 0 ] && [ -n "$TEACHER" ]; then
    RATIO=$(python3 -c "print(f'{$STUDENT_TOKENS*100/$TOTAL:.1f}:{$TEACHER_TOKENS*100/$TOTAL:.1f}')")
    echo "student:teacher  $RATIO   (expectation ~80:20)"
    python3 -c "
student = $STUDENT_TOKENS
teacher = $TEACHER_TOKENS
share = student * 100.0 / (student + teacher)
if share >= 75:
    print('                 student-dominated; the teacher is supervising, not solving')
elif share >= 60:
    print('                 teacher-heavy; the teacher is doing work that belongs to the student')
else:
    print('                 teacher-dominated; this is not supervision, it is the teacher solving it')
"
fi

echo
echo "== complexity =="
if [ -n "$TASK" ] && [ -f "$TASK" ]; then
    BYTES=$(wc -c < "$TASK" | tr -d ' ')
    LINES=$(wc -l < "$TASK" | tr -d ' ')
    CONSTRAINTS=$(grep -cE '^[[:space:]]*[-*] |^[[:space:]]*[0-9]+\. ' "$TASK" || true)
    COMMANDS=$(grep -cE '^' "$TASK" >/dev/null 2>&1; grep -cE '^[[:space:]]*(cargo|grep|git|sed|python3?|scripts/)' "$TASK" || true)
    echo "task bytes       $BYTES"
    echo "task lines       $LINES"
    echo "constraints      $CONSTRAINTS   (bulleted or numbered requirements)"
    echo "commands given   $COMMANDS      (commands the prompt hands over)"
else
    echo "task file        not given"
fi

# A run that committed its work has an empty working-tree diff. Measure the
# commit, not the tree, or a successful run scores as having changed nothing.
if [ -n "$REV" ]; then
    DIFF_CMD="git diff --numstat ${REV}^ ${REV}"
    NAME_CMD="git diff --name-only ${REV}^ ${REV}"
    TEXT_CMD="git show ${REV}"
else
    DIFF_CMD="git diff --numstat"
    NAME_CMD="git diff --name-only"
    TEXT_CMD="git diff"
fi

DIRTY_FILES=$($NAME_CMD | grep -vc '^$' || true)
LINES_CHANGED=$($DIFF_CMD | awk '{s+=$1+$2} END {print s+0}')
IDENTIFIERS=$($TEXT_CMD | grep -oE '\baddenda_[a-z0-9_]+' | sort -u | wc -l | tr -d ' ')
# Complexity of the code the run actually changed, not of the whole crate.
CHANGED_RS=$($NAME_CMD | grep '\.rs$' || true)
if [ -n "$CHANGED_RS" ]; then
    COMPLEX=$(scripts/rust-complexity.sh $CHANGED_RS 2>/dev/null | sed -n 's/^mean composite *//p')
    HIGHEST=$(scripts/rust-complexity.sh $CHANGED_RS 2>/dev/null | sed -n 's/^highest composite *//p')
    echo "mean complexity  ${COMPLEX:-n/a}   (nesting + branches, changed files)"
    echo "max complexity   ${HIGHEST:-n/a}"
else
    echo "mean complexity  n/a (no changed .rs files)"
fi
echo "sites touched    $DIRTY_FILES files"
echo "lines changed    $LINES_CHANGED"
echo "identifier fams  $IDENTIFIERS"

echo
echo "== derived =="
if [ "$LINES_CHANGED" -gt 0 ] && [ "$STUDENT_TOKENS" -gt 0 ]; then
    python3 -c "
tokens = $STUDENT_TOKENS
lines = $LINES_CHANGED
calls = max($STUDENT_CALLS, 1)
print(f'tokens/line      {tokens/lines:,.0f}   (lower is cheaper per unit of change)')
print(f'tokens/call      {tokens/calls:,.0f}')
print(f'lines/call       {lines/calls:.1f}')
"
else
    echo "tokens/line      n/a (no diff)"
fi
