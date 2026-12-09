#!/bin/sh
# Score Rust procedures with the same branch-and-nesting metric GNU Complexity
# applies to C.
#
# `complexity` cannot parse Rust, so this reimplements its *scoring shape* and
# reports the components separately rather than inventing a single opaque number.
#
# What was established by measurement, not assumed:
#
#   - GNU Complexity's default output column 1 ("Score") is 1 for every
#     procedure in a small file and varies 0..10 across lwonprom's real corpus
#     (its histogram shows 15,847 at 0-9 and 195 at 10-19). It is a real metric,
#     but it saturates on trivial input, which makes it useless for comparing
#     small changes — the thing this repository mostly makes.
#   - Column 2 ("ln-ct") is the procedure's line count and tracks the source
#     mechanically.
#   - Nesting depth is what actually moves a procedure up the score range: a
#     36-line procedure with two nested if/else ladders, a switch and two loops
#     scores 3, while the three-line `if`-in-`if` scores 1.
#
# So this script reports the three inputs separately -- branches, nesting depth,
# line count -- and a composite. The composite is 3 * depth + branches, which is
# the shape `complexity` names in its own description ("a path-through-the-code
# count, amplifying line counts by logic level nesting"). It is NOT claimed to
# reproduce the tool's score numerically for Rust; nothing can, because the tool
# does not parse Rust.
#
# Usage:
#   scripts/rust-complexity.sh <file.rs> [file.rs...]
#   scripts/rust-complexity.sh --summary <file.rs> [file.rs...]
#
# Exit status 0 always: this is a measurement.

set -eu

SUMMARY=0
if [ "${1:-}" = "--summary" ]; then
    SUMMARY=1
    shift
fi

[ $# -gt 0 ] || { echo "usage: scripts/rust-complexity.sh [--summary] <file.rs>..." >&2; exit 2; }

python3 - "$SUMMARY" "$@" <<'PY'
import re
import sys

NESTING_WEIGHT = 3      # GNU Complexity's default --nesting-penalty

BRANCH_WORDS = ("if", "else", "match", "for", "while", "loop")

fn_start = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z0-9_]+)"
)

def strip_noise(line):
    """Drop comments and literals: a keyword in a string is text, not control flow."""
    line = re.sub(r"//.*$", "", line)
    line = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
    line = re.sub(r"'(?:[^'\\]|\\.)'", "''", line)
    return line

def measure(body_lines):
    """Return (branches, max_depth, statement_lines) for a procedure body."""
    branches = 0
    depth = 0
    max_depth = 0
    statement_lines = 0
    for raw in body_lines:
        line = strip_noise(raw)
        stripped = line.strip()
        if not stripped or stripped in ("{", "}", "};"):
            # Braces on their own line still open or close a level.
            depth = max(depth - stripped.count("}"), 0)
            depth += stripped.count("{")
            max_depth = max(max_depth, depth)
            continue
        closes = line.count("}")
        opens = line.count("{")
        # A leading close ends the previous block before this line nests.
        if stripped.startswith("}"):
            depth = max(depth - 1, 0)
        statement_lines += 1
        for word in BRANCH_WORDS:
            branches += len(re.findall(r"(?<![A-Za-z0-9_])" + word + r"(?![A-Za-z0-9_])", stripped))
        branches += len(re.findall(r"=>", stripped))      # match arms
        branches += stripped.count("&&") + stripped.count("||")
        net = opens - closes - (1 if stripped.startswith("}") and "{" in stripped else 0)
        if net > 0:
            depth += net
            max_depth = max(max_depth, depth)
        elif net < 0:
            depth = max(depth + net, 0)
    return branches, max_depth, statement_lines

results = []
summary_lines = 0
summary_only = sys.argv[1] == "1"
for path in sys.argv[2:]:
    try:
        lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    except OSError as error:
        sys.stderr.write(f"{path}: {error}\n")
        continue
    name = None
    start_line = 0
    body = []
    depth = 0
    opened = False
    for number, line in enumerate(lines, start=1):
        match = fn_start.match(line)
        if match and name is None:
            name = match.group(1)
            start_line = number
            body = []
            depth = 0
            opened = False
        if name is not None:
            body.append(line)
            depth += line.count("{") - line.count("}")
            if "{" in line:
                opened = True
            if opened and depth <= 0:
                branches, max_depth, statements = measure(body)
                composite = NESTING_WEIGHT * max_depth + branches
                results.append((composite, max_depth, branches, statements, start_line, name, path))
                summary_lines += len(body)
                name = None
                opened = False

if not results:
    print("no procedures scored")
    sys.exit(0)

results.sort(reverse=True)

if not summary_only:
    print(f"{'nest+branch':>11} {'depth':>5} {'branch':>6} {'stmts':>5}  name  (file:line)")
    for composite, max_depth, branches, statements, start_line, name, path in results:
        print(f"{composite:>11} {max_depth:>5} {branches:>6} {statements:>5}  {name}  ({path}:{start_line})")

composites = [r[0] for r in results]
depths = [r[1] for r in results]
count = len(results)

def percentile(values, fraction):
    values = sorted(values)
    if not values:
        return 0
    return values[min(int(len(values) * fraction), len(values) - 1)]

print()
print(f"procedures             {count}")
print(f"total lines            {summary_lines}")
print(f"mean depth             {sum(depths)/count:.1f}")
print(f"max depth              {max(depths)}")
print(f"mean composite         {sum(composites)/count:.1f}")
print(f"50%-ile composite      {percentile(composites, 0.5)}")
print(f"75%-ile composite      {percentile(composites, 0.75)}")
print(f"highest composite      {max(composites)}")
PY
