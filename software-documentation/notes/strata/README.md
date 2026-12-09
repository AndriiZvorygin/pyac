# Prompting a small model

Everything needed to reproduce, score, and cost a delegation to
`strata/qwen4-35b-a3b-ud-iq4-xs`.

| file | what it is |
|---|---|
| `directions.md` | every instruction the human gave, with status. The authority for scope |
| `task-template.md` | the prompt. Give the model this file and nothing else |
| `rubric.md` | the six criteria a run is scored against |
| `records/` | one file per run, scored, with the numbers that scored it |
| `cost-and-complexity.md` | how cost relates to task size, and the student:teacher split |

Scripts, in `scripts/`:

| script | what it does |
|---|---|
| `measure-session.sh` | turns, calls, tokens for one session |
| `check-run.sh` | score a run against the rubric |
| `cost-curve.sh` | cost vs complexity, student:teacher split |

## Running one

1. Warm the model through the Housekeeper, never by starting strata by hand:

   ```sh
   python3 ~/pyac/pyash/command/strata_prepare_gpu.py 20000
   curl -s -X POST http://127.0.0.1:18886/submit -H 'Content-Type: application/json' -d '{
     "runtimeName":"strata","profileName":"qwen4-35b-a3b-ud-iq4-xs",
     "handleId":"warm-1","targetHostId":"mriczo",
     "jobSpec":{"kind":"strata-chat","model":"qwen4-35b-a3b-ud-iq4-xs",
                "payload":{"messages":[{"role":"user","content":"ready"}],"max_tokens":8}}}'
   ```

   Confirm `loaded: true` and `contextLength: 262144` from
   `http://127.0.0.1:18886/runtime/strata/models` before dispatching.

2. Start from a **clean tree**. A dirty tree makes the model spend a dozen calls
   deciding whether the changes are its own — run 001 lost 11 calls to this.

3. Dispatch with only the template:

   > Read software-documentation/notes/strata/task-template.md and complete the task it describes.
   > Follow its rules. Do not read any other notes file.

4. Score it:

   ```sh
   scripts/check-run.sh <session-dir>
   scripts/cost-curve.sh --apprentice <session-dir> --teacher this \
     --task software-documentation/notes/strata/task-template.md --label run-NNN
   ```

5. Write `records/NNN-<task>.md` with the score and the raw numbers.

## The one thing learned the hard way

The first templates told the model which `sed` to run. That makes the token
count look good and measures nothing: the algorithm was the teacher's, the model
typed it, and the commit was credited to the student. It also meant every error
in the recipe was the student's to discover by breaking the build.

State the goal, the accept predicate, and the constraints the domain imposes.
Let the model enumerate the sites and write the program. Run 001 is what that
looks like when it works.
