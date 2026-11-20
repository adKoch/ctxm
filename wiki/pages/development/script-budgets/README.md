---
covers: [scripts/lib/budget.sh, scripts/lib/common.sh, scripts/check.sh, docs/scripts.md]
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
- `run_within_budget <seconds> <command>` starts the command under coreutils `timeout`, which makes a process group of
  its own. Over the budget, `stop_group` sends the group TERM, then KILL to what is left after `STOP_GRACE_SECONDS`.
  It returns the command's status, or `OVER_BUDGET`.
- Ctrl-C reaches only the shell that holds the budget (the run is another group); its trap calls `stop_group`, then
  ends by the same signal.
- `check.sh` has no `ensure_budget`. It gives each step a group with `run_within_budget` and `seconds_allowed`: the
  step's budget or what is left of the run's. So there is one group at a time, never one inside another.
- `timeout`, `env` and `sleep` come from the dev shell (coreutils), nothing from the host.
- The time counts from inside the dev shell: entering it (a first download of the toolchain) is not budgeted.

## Reading the code
1. `scripts/build.sh`, its first lines: the entry every script has.
2. `scripts/lib/budget.sh`, top to bottom: `ensure_budget`, `run_within_budget`, `stop_group`.
3. `scripts/check.sh`: `run_step` and `seconds_allowed`, the second use of `run_within_budget`.
