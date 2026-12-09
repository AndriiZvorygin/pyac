# Run 004 — reasoning levels and loop behaviour

Date: 2026-12-09. Model: `strata/qwen4-35b-a3b-ud-iq4-xs`. Four reasoning levels
available: `off`, `low`, `high`, `xhigh`.

Hypothesis from the human: no thinking sometimes helps (less loopy), but some
thinking sometimes helps too.

## Method

One task, identical prompt, one agent at a time in the same tree: rename
`f32_quote` so every part is grounded, update call sites, build, commit.

The task was chosen because it invites a survey: the word `f32` has no obvious
grounded replacement, so an agent that cannot settle will keep checking candidates.

Two levels were dispatched at once by mistake. That does not invalidate the
result, because neither edited anything, but it is a defect in the run.

## Results

| level | tool calls | files edited | outcome |
|---|---|---|---|
| `off` | 31 | 0 | looped on grounding checks; steps 28–31 all checked the same candidate |
| `low` | 3 (then stopped by the teacher) | 0 | reconnaissance only, no edit |

`high` and `xhigh` were not run.

## What this does and does not show

**It does not show that `off` is worse.** `off` made 31 calls, but it was not
repeating one command: it checked a different candidate each time, then repeated
one at steps 28–31. That is a long search, not a tight loop, and the guard's
"exact repeat" rule fires on the tight kind only. The earlier 164-call and 218-call
loops were the same shape.

**It does show the task was too hard**, and that is the finding worth keeping.
Both levels concluded no grounded name exists: the dictionary has no concept for
"floating point" (`float`, `numeric`, `f32` are all ungrounded), and `f32_quote`
encodes f32 values, so any grounded name omits the thing the function is about.
`off` reported this explicitly and refused to rename. That is the correct answer
to an impossible task, reached slowly.

**A model refusing on principle is not a loop.** The report reads as failure and is
in fact the verification layer working: it found `encode_vector` grounded, and did
not use it, because it does not mean "encode floating-point values". That is
exactly the distinction added to the task file after `accounting-entry` and
`legal-execution`.

## Consequence for the method

Reasoning level cannot be compared on a task that has no answer. A level test
needs a task with a definite grounded target, so the only variable is how the
agent gets there. `f32_quote` was the wrong choice and the run should be repeated
on something like `entry_count` → `dictionaryEntry_amount`, which has one correct
answer and still requires a search.

## Cost

| session | tokens |
|---|---|
| `off` (`cc83e40a`) | 0.73M |
| `low` (`a2d4a2d1`) | 0.06M |

Cheap, which is why the retry is worth doing.


## Retest with full guidance

After writing the five-step rename procedure into the task (C7 in the rubric), the
same model was given a task that named the steps explicitly, including "one check
is enough" and "if you are checking the same word twice you are stuck".

| level | task | calls | edits | outcome |
|---|---|---|---|---|
| `off` | unguided | 59 | 0 | found `label`, re-checked it six times |
| `low` | unguided | 23 | 0 | found `label`, renamed the definition, missed both call sites |
| `off` | **guided** | 86 | 0 | checked `run` six times despite "one check is enough" |

**Guidance did not fix it.** More explicit instructions made the run longer (59 to
86 calls), not more productive. The instruction "if you are checking the same word
twice, you are stuck" was followed zero times.

## What this establishes

1. **`reasoning: off` loops on this task shape at every guidance level.** Three
   runs, 0 edits, 168 tool calls total. The loop is exact-repeat on a grounding
   check, which is the pattern the sequence-guard is meant to catch.
2. **The model does not act on an instruction about its own behaviour.** "One
   check is enough" is a meta-instruction; it had no effect. A concrete next action
   ("change the call site on line 863") does land — `agent-4` completed 59 commits
   when given names and steps rather than rules.
3. **`low` differs from `off` in kind, not just degree.** At 23 calls it got
   further: it renamed the definition and left the call sites. That is a partial
   execution, not a loop. It was stopped by the teacher before it could finish, so
   whether it would have recovered is not known.

## Not established

- `high` and `xhigh` were never run. The comparison is `off` vs `low` only.
- No level has completed this task unattended, so "which level completes more
  often" is unanswered.
- The teacher's stop messages are part of every run, so these are not clean
  autonomous runs.

## Consequence

For this model the useful lever is not reasoning effort and not behavioural rules.
It is a concrete next action at every step: a named target, a named file, a named
line. `agent-4` produced 59 commits under that regime. Every run that had to choose
its own target spent its budget choosing.
