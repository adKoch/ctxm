---
covers: [scripts/lib/budget.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/check.sh]
reviewed: 2026-11-22
---
# How a budget works

How the shell that holds a budget runs, times and stops a script's processes, and how a watch inside the run backs it up; the variables and messages are in `docs/scripts.md`.

- `ensure_budget "$@"`, the line after `ensure_devshell "$@"`, runs the script again through `run_within_budget` and
  ends with its result. The second run sees `CTXM_WITHIN_BUDGET` and goes on to its body, as does a script called by
  a budgeted script: one budget holds it, the caller's.
- `run_within_budget <seconds> <command>` runs in the shell that holds the budget (the holder). It starts a clock
  (`timeout <seconds> tail --pid=<holder>`, which also ends when the holder is gone) and the run, under `timeout 0`:
  no time, only a process group of its own. It waits for whichever ends first (`finish_run`). When the clock does,
  `stop_run` sends the run's group TERM, then KILL to what is left after `STOP_GRACE_SECONDS`, and it returns
  `OVER_BUDGET`. The holder is the only one that starts a stop while it lives. A clock that ends early by itself
  (killed, or `tail` failed), or a wait that ends with neither, also stops the run, which then fails (1) with a line
  saying so on the holder's stderr, never a budget stop line; a run is never left without its clock.
- The run's first process is `budget-run.sh`. It leaves a watch in the run's group, then becomes the command. The
  watch looks once a second whether the holder still runs; if the holder was killed (KILL, or a kill of its process
  group, which does not reach the run), the watch stops the group in the same way. When the group gets TERM, the
  watch stays a little past the holder's grace; if the holder is gone when the grace is over, it kills what is left,
  so a holder that dies during a stop (a second Ctrl-C, a KILL) leaves nothing. While the holder lives, a TERM it did
  not send (a `kill 0` inside the run, one to the watch alone) ends nothing more. The watch ignores TERM from before
  it is forked until its trap is set, and ignores HUP, which the kernel sends a suspended run whose holder was killed.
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
