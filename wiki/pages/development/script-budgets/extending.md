---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, scripts/*.sh, flake.nix]
reviewed: 2026-11-22
---
# Giving a script its budget

How a new script, a new step of `check.sh` or a script with parts gets its time budget, and what a change to the budget code must keep; how the budget works is in `how-it-works.md`, its limits in `limits.md`.

## Adding a script
- A new script starts with the three entry lines in the header of `scripts/lib/common.sh`. That gives it the default
  budget and the override; add its row to `docs/scripts.md`.
- A new step of `check.sh` is such a script, with its name added to `STEPS`, a line the tests read (`tests.md`).
- A script that needs one of the flake's other shells (`audit`, `browser`) has `ensure_named_shell <name> "$@"` in
  place of `ensure_devshell "$@"`, before `ensure_budget "$@"`: the shell is entered first, outside the budget, and
  never from inside another budget. Only `CTXM_SHELL` (the shell's name) says the script is in it, never a value the
  shell exports. A new shell sets `CTXM_SHELL` to its name (`../../architecture/toolchain/shells.md`).
- A script that budgets its own parts copies `check.sh`: no `ensure_budget`, `refuse_budget_inside_budget` after
  `ensure_devshell`, one `run_within_budget` per part as a plain command, its answer read from `RUN_STATUS`, the
  part's variable read with `budget_seconds`, the stop printed with `stop_message`. Its own traps for INT, TERM, HUP, QUIT and TSTP are back after each part.
- No script has a default of its own. One that cannot fit in 300 s is a question for the owner.
- The refresh builds the audit shell inside its own budget, directly (`../../security/audit/refresh.md`).

## What must not change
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
- Every signal to the run goes through `signal_run`, which waits for the run's group to exist.
- The watch: `watch.md`, What must not change.
- A change to the budget's code comes with its saved test, shown to fail without the change (`tests.md`).
- A script still stops by PID what it started and leaves in the background (`.claude/rules/ctxm-project.md` rule 4);
  the budget kills leftovers only at a stop.
