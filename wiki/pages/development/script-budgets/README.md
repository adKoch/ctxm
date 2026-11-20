---
covers: [scripts/lib/budget.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, docs/scripts.md]
reviewed: 2026-11-20
---
# Script time budgets

Every script except `install.sh` runs within a time budget and is stopped, with everything it started, when it runs over; the variables, messages and the summary of `check.sh` are in `docs/scripts.md` (Time budgets).

| Item | What it covers |
|---|---|
| `extending.md` | How a new script, step or part gets its budget, what must not change, the limits |

- **Rule (REQ-012 §2, `.claude/rules/nix.md` rule 7):** a script runs within a time budget, 5 minutes by default; over
  it, it stops what it started and says which budget it hit. `scripts/check.sh` reports how long each step took.
- **Rule (owner, 2026-11-20; plan v0.8, D2):** a budget stop exits 1 with one line
  `error: <script or step> stopped: over its budget of <n>s`, naming the variable that sets the budget. There is no
  exit code of its own.
- In short: 300 s by default; `CTXM_BUDGET_SECONDS=<n>` for one run, `CTXM_STEP_BUDGET_SECONDS=<n>` for each step of
  `check.sh`; logs in `.cache/check/<step>.log`, also for a stopped step.

## How it works
- `ensure_budget "$@"`, the line after `ensure_devshell "$@"`, runs the script again through `run_within_budget` and
  ends with its result. The second run sees `CTXM_WITHIN_BUDGET` and goes on to its body, as does a script called by
  a budgeted script: one budget holds it, the caller's.
- `run_within_budget <seconds> <command>` runs in the shell that holds the budget (the holder). It starts a clock
  (`timeout <seconds> tail --pid=<holder>`, which also ends when the holder is gone) and the run, under `timeout 0`:
  no time, only a process group of its own. It waits for whichever ends first. When the clock does, `stop_run` sends
  the run's group TERM, then KILL to what is left after `STOP_GRACE_SECONDS`, and it returns `OVER_BUDGET`. The
  holder is the only one that stops the run while it lives.
- The run's first process is `budget-run.sh`. It leaves a watch in the run's group, then becomes the command. The
  watch looks once a second whether the holder still runs; if the holder was killed (KILL, or a kill of its process
  group, which does not reach the run), the watch stops the group in the same way.
- Signals reach only the holder. Its traps stop the run on INT, TERM, HUP and QUIT, then end the holder by the same
  signal; on TSTP (Ctrl-Z) they suspend the run with the holder and continue it with the holder.
- The run starts with INT and QUIT at their defaults and TTOU and TTIN ignored (`env`), so it is not stopped by the
  terminal it writes to.
- `check.sh` has no `ensure_budget`. It gives each step a group with `run_within_budget` and `seconds_allowed`: the
  step's budget or what is left of the run's. So there is one group at a time; `refuse_budget_inside_budget` keeps
  it so.
- `timeout`, `tail`, `env` and `sleep` come from the dev shell (coreutils), nothing from the host.
- The time counts from inside the dev shell: entering it (a first download of the toolchain) is not budgeted.

## Reading the code
1. `scripts/build.sh`, its first lines: the entry every script has.
2. `scripts/lib/budget.sh`, top to bottom: `ensure_budget`, `run_within_budget`, the traps, `start_run`,
   `wait_for_run`, `stop_run`.
3. `scripts/lib/budget-run.sh`: the watch.
4. `scripts/check.sh`: `run_step` and `seconds_allowed`, the second use of `run_within_budget`.
