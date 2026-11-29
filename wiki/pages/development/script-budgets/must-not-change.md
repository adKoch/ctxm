---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh]
reviewed: 2026-11-27
---
# What a change to the budget must keep

The rules a change to the budget's code must not break; adding a script or a step: `extending.md`, how it works:
`how-it-works.md`.

- Nothing in a budgeted run leaves its process group: no `setsid`, no `set -m`, and `timeout` only with
  `--foreground`. What leaves the group is not stopped. Only the scripts' own tests do: each copy they start has
  its own budget (`tests.md`).
- One group at a time: `run_within_budget` refuses to start inside a budget (`CTXM_WITHIN_BUDGET` set), so a script
  with `ensure_budget` cannot call `check.sh`.
- The holder alone stops the run while it lives, and the clock is the holder's: `timeout 0` only makes the group.
  A second stopper (`timeout --kill-after`, a time on that `timeout`) would blur the grace and the result.
- The stop line is `stop_message`'s; the exit code stays 1.
- A script reads no input: a budgeted run's standard input is `/dev/null`, so a tool that asks a question gets the
  end of input instead of waiting.
- `env` in `start_run` stays, with `bash` as its command: bash starts a background command with INT and QUIT
  ignored, and every child inherits that. No path goes to `env` as its command: a path with `=` would be taken for an
  assignment, and `env` would print the environment and exit 0. Every child gets INT and QUIT back at their
  defaults; TTOU and TTIN are ignored, so the terminal does not stop it.
- `run_within_budget` is never called in an `if` or before `||`: a failure inside it must end the holder
  (`how-it-works.md`). Its helpers give their answers in variables (`RUN_STATUS`, `FIRST_STATUS`), not in a status.
- Every signal to the run goes through `signal_run`, which waits until the run's first process leads a group, has ended
  or is stopped (a stopped one makes no group and the holder's continue continues it).
- The watch: `watch.md`, What must not change.
- A change to the budget's code comes with its saved test, shown to fail without the change (`tests.md`).
- A script still stops by PID what it started and leaves in the background (`.claude/rules/ctxm-project.md` rule 4);
  the budget kills leftovers only at a stop.
