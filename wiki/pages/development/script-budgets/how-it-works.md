---
covers: [scripts/lib/budget.sh, scripts/lib/budget-run.sh, scripts/check.sh]
reviewed: 2026-11-20
---
# How a budget works

How the shell that holds a budget runs, times and stops a script's processes, and how a watch inside the run backs it up; the variables and messages are in `docs/scripts.md`.

- `ensure_budget "$@"`, the line after `ensure_devshell "$@"`, runs the script again through `run_within_budget` and
  ends with its result. The second run sees `CTXM_WITHIN_BUDGET` and goes on to its body, as does a script called by
  a budgeted script: one budget holds it, the caller's.
- `run_within_budget <seconds> <command>` runs in the shell that holds the budget (the holder). It starts a clock
  (`timeout <seconds> tail --pid=<holder>`, which also ends when the holder is gone) and the run, under `timeout 0`:
  no time, only a process group of its own. It waits for whichever ends first. When the clock does, `stop_run` sends
  the run's group TERM, then KILL to what is left after `STOP_GRACE_SECONDS`, and it returns `OVER_BUDGET`. The
  holder is the only one that starts a stop while it lives. A clock that ends early by itself (killed, or `tail`
  failed) also stops the run, which then fails (1) with a line saying so, never a budget stop line.
- The run's first process is `budget-run.sh`. It leaves a watch in the run's group, then becomes the command. The
  watch looks once a second whether the holder still runs; if the holder was killed (KILL, or a kill of its process
  group, which does not reach the run), the watch stops the group in the same way. When the group gets TERM, the
  watch stays until it is the last member and kills what is left after the grace, so a holder that dies during a
  stop (a second Ctrl-C, a KILL) leaves nothing. It ignores HUP, which the kernel sends a suspended run whose holder
  was killed.
- Signals reach only the holder. Its traps stop the run on INT, TERM, HUP and QUIT, then end the holder by the same
  signal; on TSTP (Ctrl-Z) they suspend the run with the holder and continue it with the holder.
- The run starts with INT and QUIT at their defaults (`env`, whose command is `bash`, never a path that may hold
  `=`) and TTOU and TTIN ignored (a trap in `budget-run.sh`), so it is not stopped by the terminal it writes to.
- `check.sh` has no `ensure_budget`. It gives each step a group with `run_within_budget` and `seconds_allowed`: the
  step's budget or what is left of the run's. So there is one group at a time; `refuse_budget_inside_budget` keeps
  it so.
- `timeout`, `tail`, `env` and `sleep` come from the dev shell (coreutils), nothing from the host.
- The time counts from inside the dev shell: entering it (a first download of the toolchain) is not budgeted.
