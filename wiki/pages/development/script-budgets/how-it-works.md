---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/check.sh]
reviewed: 2026-11-22
---
# How a budget works

How the shell that holds a budget runs, times and stops a script's processes; the watch that backs it up is in `watch.md`, the variables and messages in `docs/scripts.md`.

- `ensure_budget "$@"`, the line after `ensure_devshell "$@"`, runs the script again through `run_within_budget` and
  ends with its result. The second run sees `CTXM_WITHIN_BUDGET` and goes on to its body, as does a script called by
  a budgeted script: one budget holds it, the caller's.
- `run_within_budget <seconds> <command>` runs in the shell that holds the budget (the holder). It starts a clock
  (`timeout <seconds> tail --pid=<holder>`, which also ends when the holder is gone) and the run, under `timeout 0`:
  no time, only a process group of its own. It waits for whichever ends first (`finish_run`) and leaves the answer in
  `RUN_STATUS`: the command's status (its own 124 as 1), or `OVER_BUDGET` when the clock ended first. Then `stop_run`
  (`budget-group.sh`) has sent the run's group TERM, and KILL to what was left after `STOP_GRACE_SECONDS`. The holder
  is the only one that starts a stop while it lives. A clock that ends early by itself (killed, or `tail` failed), or
  a wait that ends with neither, also stops the run, which then fails (1) with a line saying so on the holder's
  stderr, never a budget stop line; a run is never left without its clock.
- `run_within_budget` returns no status and is called as a plain command. Inside an `if` or before `||`, bash goes
  on after a failed command, so a missing helper would be passed over and the run
  would go on without its traps or its clock. Called plainly, the failure ends the holder (`set -e`; 127 for a
  missing helper): before the run starts, or in the middle of it, where the watch stops the run.
- `signal_run` signals the group only once it exists: until `timeout 0` has made it, the run's first process is in
  the holder's group and a signal to the run's group reaches nothing. So a stop or a Ctrl-Z that comes as the run
  starts waits (`wait_for_run_group`) instead of being lost.
- The run's first process is `budget-run.sh`: it leaves the watch in the run's group, then becomes the command.
- Signals reach only the holder. Its traps (`budget-signals.sh`) stop the run on INT, TERM, HUP and QUIT, then end
  the holder by the same signal; on TSTP (Ctrl-Z) they suspend the run with the holder and continue it with the
  holder. The clock is forgotten as soon as it is collected, so a signal during a stop never reaches its number.
- The run starts with INT and QUIT at their defaults (`env`, whose command is `bash`, never a path that may hold
  `=`) and TTOU and TTIN ignored (a trap in `budget-run.sh`), so it is not stopped by the terminal it writes to.
- `check.sh` has no `ensure_budget`. It gives each step a group with `run_within_budget` and `seconds_allowed`: the
  step's budget or what is left of the run's. So there is one group at a time; `refuse_budget_inside_budget` keeps
  it so. Only the step's output goes to its log (a `bash -c` around the step), so a line of the budget's own
  reaches `check.sh`'s stderr.
- `timeout`, `tail`, `env` and `sleep` come from the dev shell's `coreutils` (`../../architecture/toolchain/README.md`), nothing from the host.
- The time counts from inside the dev shell, or the flake shell a script needs (`ensure_named_shell`): entering it
  (a first download) is not budgeted, and is refused inside a budget.
