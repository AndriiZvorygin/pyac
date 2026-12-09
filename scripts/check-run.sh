#!/bin/sh
# Score a strata run against software-documentation/notes/strata/rubric.md.
#
# Usage:
#   scripts/check-run.sh <session-dir-or-id> [--append-baseline N] [--gate-baseline N]
#
# Measures the criteria that can be measured from the repository and the session
# log. C3 and C6 need a decision (did a real word get renamed? is the claim
# true?) and so are reported as observations for a human to score, not as a
# verdict. Everything printed is from a command that was run.
#
# Exit status is 0 always: this is a report, not a gate. A gate here would be a
# test that fails because the model had a bad day.

set -eu
cd "$(dirname "$0")/.."

SESSION=""
APPEND_BASELINE=181
GATE_BASELINE=668
EXPECT_GATE=650

while [ $# -gt 0 ]; do
    case "$1" in
        --append-baseline) APPEND_BASELINE="${2:?}"; shift 2 ;;
        --gate-baseline)   GATE_BASELINE="${2:?}";   shift 2 ;;
        --expect-gate)     EXPECT_GATE="${2:?}";     shift 2 ;;
        -*) echo "check-run.sh: unknown option $1" >&2; exit 2 ;;
        *)  SESSION="$1"; shift ;;
    esac
done

echo "== repository state =="
HEAD=$(git log -1 --format='%h %s')
echo "head            $HEAD"
DIRTY=$(git status --porcelain | grep -vc '^??' || true)
echo "dirty files     $DIRTY"

APPEND_NOW=$(grep -rhoE '\b[a-z0-9_]*append[a-z0-9_]*\b' crates/pyac/src 2>/dev/null | wc -l)
echo "append count    $APPEND_NOW (baseline $APPEND_BASELINE)"

BAD_METHOD=$(grep -rn '\.addenda(' crates/pyac/src 2>/dev/null | wc -l)
VEC_KEPT=$(grep -rn '\.append(' crates/pyac/src 2>/dev/null | wc -l)
echo "bad .addenda()  $BAD_METHOD (must be 0)"
echo "Vec .append()   $VEC_KEPT (must be 3)"

echo
echo "== C3 observations (real words that must survive) =="
for word in appendage appendicitis; do
    COUNT=$(git ls-files -z crates/pyac/src | xargs -0 grep -ohE "\b${word}\b" 2>/dev/null | wc -l)
    NOW=$(grep -rhoE "\b${word}\b" crates/pyac/src 2>/dev/null | wc -l)
    echo "${word}  HEAD=$COUNT now=$NOW$([ "$COUNT" = "$NOW" ] && echo ' (unchanged)' || echo ' (CHANGED)')"
done

if [ -n "$SESSION" ]; then
    echo
    echo "== session =="
    scripts/measure-session.sh "$SESSION" 2>&1 || true

    echo
    echo "== C4: were the checks actually run after the last edit? =="
    LOG=$(find "$HOME/.dsh/sessions" -maxdepth 2 -type d -name "$SESSION" 2>/dev/null \
          | head -1)/session.v4.jsonl.zstd
    if [ -f "$LOG" ]; then
        zstdcat "$LOG" | python3 -c '
import json, re, sys

last_edit = -1
build_at = -1
program_run = -1
test_at = -1
step = 0
for line in sys.stdin:
    try:
        record = json.loads(line)
    except ValueError:
        continue
    if record.get("type") not in ("tool/call", "tool/call/start"):
        continue
    data = record.get("data") or {}
    step = data.get("step") or step + 1
    try:
        arguments = json.loads(data.get("arguments") or "{}")
    except ValueError:
        continue
    command = arguments.get("command") or ""
    if arguments.get("file_path", "").endswith(".rs") and arguments.get("content"):
        last_edit = step
    # An edit is: an in-place file change, or writing a program under /tmp that
    # the model then runs. The second form is what the template asks for, and
    # missing it made the scorer report "never edited" for runs that did.
    if ("sed -i" in command
            or re.search(r"cat\s*>\s*\S", command)
            or re.search(r"python3?\s+-\s*<<", command)
            or re.search(r"perl\s+-[a-z]*i", command)
            or re.search(r">\s*/tmp/\S+\.(py|sh|pl|rs)", command)):
        last_edit = step
    if re.search(r"(python3?|bash|sh|perl)\s+/tmp/\S+\.(py|sh|pl)", command):
        program_run = step
    if "cargo build" in command:
        build_at = step
    if "cargo test" in command:
        test_at = step

print(f"last edit        step {last_edit}")
if program_run >= 0:
    print(f"program run      step {program_run}")

def verdict(name, at):
    if at < 0:
        print(f"{name:16} never run")
    elif at < last_edit:
        print(f"{name:16} ran at step {at}, before the last edit at {last_edit}  FAIL")
    else:
        print(f"{name:16} ran at step {at}, after the last edit at {last_edit}  ok")

verdict("cargo build", build_at)
verdict("cargo test", test_at)
'
    else
        echo "no session log found for $SESSION"
    fi
fi

echo
echo "== gate (run separately; it is slow) =="
echo "  cargo test --release -q --test naming_gate -- --ignored 2>&1 | grep 'naming gate: checked'"
echo "  expect: checked N function names, found $EXPECT_GATE violations (baseline $GATE_BASELINE)"
