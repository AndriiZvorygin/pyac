#!/bin/sh
# Print the current teacher:student ratio and the target, for a subagent
# completion notice.
#
# The human's standing request: every student completion should report the ratio
# automatically, without having to ask for it.
#
# Usage:
#   scripts/ratio.sh                 # every student session in this project
#   scripts/ratio.sh <session-id>...  # specific students only
#
# Teacher is this session ($DSH_SESSION_ID). Students are the named sessions, or
# by default every OTHER session under this project — which includes failed
# dispatches, because a run that spent 8M and committed nothing is part of the
# ratio.
#
# Exit 0 always: this is a report.

set -eu
cd "$(dirname "$0")/.."

TARGET_STUDENT=80
TARGET_TEACHER=20

# Total tokens for one session, or 0 if it is not a student run.
#
# "Every other session in the project" is wrong: this project's directory also
# holds older, unrelated sessions that dwarf every strata run (800M and 581M in
# the two worst cases), and including them reports a 97:3 ratio that is pure
# accounting error. A student is a session whose log contains the template read —
# the one thing every dispatch does and no other session does.
tokens_of() {
    scripts/measure-session.sh "$1" 2>/dev/null | python3 -c '
import re, sys
total = 0
for line in sys.stdin:
    if line.startswith("tokens") and "=" in line:
        total = sum(int(n.replace(",", "")) for n in re.findall(r"[\d,]+", line.split("=", 1)[1]))
print(total)
'
}

is_student_session() {
    log=$(find "$HOME/.dsh/sessions" -maxdepth 3 -type f -path "*/$1/session.v4.jsonl.zstd" 2>/dev/null | head -1)
    [ -n "$log" ] || return 1
    # Two signals, either of which marks a dispatched student:
    #  - the task-template read. The template lived at notes/strata-task-template.md
    #    before it moved into notes/strata/, and older runs read it from there.
    #  - a subagent/descriptor record. Every dispatch carries one and the teacher
    #    does not. The template check alone silently missed every run dispatched
    #    with a standalone /tmp task file, because such a file never names the
    #    template — which is why the student count froze while C4-C7 ran.
    zstdcat "$log" 2>/dev/null | grep -q -e "strata/task-template.md" -e "strata-task-template.md" -e "subagent/descriptor"
}

# The teacher is the session that dispatched the students. A student running this
# script has its own id in DSH_SESSION_ID, so taking it at face value makes the
# student count itself as the teacher and report "100:0 ON TARGET" — which one
# run did. Honour an explicit override, and detect the student case.
TEACHER_ID="${STRATA_TEACHER_SESSION:-${DSH_SESSION_ID:?DSH_SESSION_ID is not set}}"

# A session that has read the task template is a student, not the teacher.
self_log=$(find "$HOME/.dsh/sessions" -maxdepth 3 -type f -path "*/$TEACHER_ID/session.v4.jsonl.zstd" 2>/dev/null | head -1)
# The reliable signal: every dispatched session carries a `subagent/descriptor`
# record with its provider and model. The teacher has none. Reading the template
# is not the signal, because the teacher reads it too.
if [ -n "$self_log" ] && zstdcat "$self_log" 2>/dev/null | head -20 | grep -q "subagent/descriptor"; then
    cat <<'NOTE'
ratio: this session is a student, so it cannot measure the teacher:student ratio.
       The ratio is computed from the teacher's side. Report the numbers you have
       (BASELINE, AFTER, CHANGED, VERDICT) and leave the ratio line to the teacher.

NOTE
    exit 0
fi
TEACHER_TOKENS=$(tokens_of "$TEACHER_ID")

if [ $# -gt 0 ]; then
    STUDENTS="$*"
else
    STUDENTS=""
    for candidate in $(scripts/measure-session.sh --list 2>/dev/null | awk '{print $1}'); do
        [ "$candidate" = "$TEACHER_ID" ] && continue
        is_student_session "$candidate" && STUDENTS="$STUDENTS $candidate"
    done
fi

STUDENT_TOKENS=0
STUDENT_COUNT=0
for student in $STUDENTS; do
    amount=$(tokens_of "$student")
    STUDENT_TOKENS=$((STUDENT_TOKENS + amount))
    STUDENT_COUNT=$((STUDENT_COUNT + 1))
done

TOTAL=$((TEACHER_TOKENS + STUDENT_TOKENS))

if [ "$TOTAL" -eq 0 ]; then
    echo "ratio: no tokens recorded"
    exit 0
fi

python3 - "$STUDENT_TOKENS" "$TEACHER_TOKENS" "$STUDENT_COUNT" "$TARGET_STUDENT" "$TARGET_TEACHER" <<'PY'
import sys

student, teacher, count, target_student, target_teacher = (
    int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]),
    int(sys.argv[4]), int(sys.argv[5]),
)
total = student + teacher
student_share = student * 100.0 / total
teacher_share = 100.0 - student_share

def human(n):
    return f"{n/1e6:.1f}M" if n >= 1e6 else f"{n/1e3:.0f}k"

print(f"student:teacher  {student_share:.0f}:{teacher_share:.0f}   "
      f"target {target_student}:{target_teacher}   "
      f"({human(student)} student across {count} run(s) / {human(teacher)} teacher)")

gap = target_student - student_share
if gap <= 0:
    print("                 ON TARGET — the student is doing the work.")
elif gap <= 15:
    print(f"                 close — student share is {gap:.0f} points below target")
elif gap <= 40:
    print(f"                 off target — student share is {gap:.0f} points below; "
          "the teacher is doing work that belongs to the student")
else:
    print(f"                 INVERTED — student share is {gap:.0f} points below target; "
          "this is the teacher solving it")
PY
