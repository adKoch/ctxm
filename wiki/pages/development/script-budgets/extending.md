---
covers: [scripts/lib/budget.sh, scripts/lib/common.sh, scripts/check.sh, scripts/*.sh]
reviewed: 2026-11-20
---
# Giving a script its budget

How a new script, a new step of `check.sh` or a script with parts gets its time budget, and what a change to the budget code must keep; how the budget works is in `README.md`.

## Adding a script
- A new script starts with the three entry lines in the header of `scripts/lib/common.sh`. That gives it the default
  budget and the override; add its row to `docs/scripts.md`.
- A new step of `check.sh` is such a script, with its name added to `STEPS`.
- A script that budgets its own parts copies `check.sh`: no `ensure_budget`, one `run_within_budget` per part, the
  part's variable read with `budget_seconds`, the stop printed with `stop_message`.
- No script has a default of its own. One that cannot fit in 300 s is a question for the owner.

## What must not change
- Nothing in a budgeted run leaves its process group: no `setsid`, no `set -m`, and `timeout` only with
  `--foreground`. What leaves the group is not stopped.
- One group at a time: a script with `ensure_budget` never calls `run_within_budget`, and no budgeted script calls
  `check.sh`. When an outer budget has to kill, a group inside it is left running.
- The stop line comes from `stop_message` and the exit code stays 1.
- A script reads no input: a budgeted run's standard input is `/dev/null`, so a tool that asks a question gets the
  end of input instead of waiting.
- `env --default-signal` stays in `run_within_budget`: bash starts a background command with INT and QUIT ignored
  and every child inherits that; `env` gives a budgeted run the same signals as an unbudgeted one.
- A script still stops by PID what it started and leaves in the background (`.claude/rules/ctxm-project.md` rule 4);
  the budget kills leftovers only at a stop.

## Limits
- `install.sh` has no budget: outside the dev shell, `timeout` would come from the host.
- A stopped step's time includes ending what it had started, so it can be up to 5 s above the time allowed.
- KILL of the shell that holds the budget cannot be passed on: the run goes on until it ends or `timeout` stops it
  at its budget, and then nothing kills what ignores TERM. End a script with Ctrl-C, TERM or HUP.
- A stop is not a rollback: a script stopped while writing (`format.sh`, a build) leaves what it had written.
- The scripts have no saved tests. A change to `budget.sh` is probed with a scratch copy of `scripts/` whose steps
  are replaced by fakes, run as `nix develop <worktree> --command bash <copy>/scripts/check.sh` (`../wiki-pages.md`,
  Checking a copy of the wiki, is the same recipe).
