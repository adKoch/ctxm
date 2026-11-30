---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, scripts/*.sh, flake.nix]
reviewed: 2026-11-30
---
# Giving a script its budget

How a new script, a new step of `check.sh` or a script with parts gets its time budget; what a change to the budget code
must keep: `must-not-change.md`; how the budget works: `how-it-works.md`, its limits: `limits.md`.

## Adding a script
- A new script starts with the three entry lines in the header of `scripts/lib/common.sh`. That gives it the default
  budget and the override; add its row to `docs/scripts.md`.
- A new step of `check.sh` is such a script, with its name added to `STEPS` and to the tests' `CHECK_STEPS`
  (`tests.md`).
- A script that needs one of the flake's other shells (`audit`, `browser`) has `ensure_named_shell <name> "$@"` in place
  of `ensure_devshell "$@"`, before `ensure_budget "$@"`: the shell is entered first, outside the budget, and never from
  inside another budget. Only `CTXM_SHELL` (the shell's name) with a `CTXM_FLAKE_HASH` equal to the flake's files now
  says the script is in it, never a value the shell exports; a shell entered before the flake changed is entered again.
  A new shell sets `CTXM_SHELL` to its name (`../../architecture/toolchain/shells.md`).
- A script that budgets its own parts copies `check.sh`: no `ensure_budget`, `refuse_budget_inside_budget` after
  `ensure_devshell`, one `run_within_budget` per part as a plain command, its answer read from `RUN_STATUS`, the part's
  variable read with `budget_seconds`, the stop printed with `stop_message`. Its own traps for INT, TERM, HUP, QUIT and
  TSTP are back after each part.
- A script that needs a released `ctxm` built has `build_released_ctxm_before_budget <version>` between
  `ensure_devshell "$@"` and `ensure_budget "$@"` (`scripts/lib/released-ctxm.sh`), so a first build and its download
  come before the budget. Called inside another script's budget, it builds inside that budget.
- A program that starts its command in a session of its own (`script`, for a terminal) takes that command out of the
  run's group: a stop reaches it only through that program. The colour probe's `script` ends `ctxm` on a TERM, and
  a KILL of `script` ends it by the terminal's hangup (probed with a command that sleeps). Say so in the header.
- No script has a default of its own. One that cannot fit in 300 s is a question for the owner.
- The refresh builds the audit shell inside its own budget, directly (`../../security/audit/refresh.md`).

## What must not change
`must-not-change.md`.
