---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, docs/scripts.md]
reviewed: 2026-11-29
---
# Script time budgets

Every script except `install.sh` runs within a time budget and is stopped, with everything it started, when it runs
over; the variables, messages and the summary of `check.sh` are in `docs/scripts.md` (Time budgets).

| Item | What it covers |
|---|---|
| `how-it-works.md` | How the holder runs, times and stops a run |
| `watch.md` | The watch inside the run, which stops it when the holder is gone |
| `extending.md` | How a new script, step or part gets its budget |
| `must-not-change.md` | The rules a change to the budget's code must keep |
| `tests.md` | The saved tests of the budget, what each catches, and what stays a probe |
| `limits.md` | What the budgets do not cover |
| `stop-details.md` | The stop's two waits, the first process without a group, and what no saved test holds |

- **Rule (REQ-012 §2, `.claude/rules/nix.md` rule 7):** a script runs within a time budget, 5 minutes by default; over
  it, it stops what it started and says which budget it hit. `scripts/check.sh` reports how long each step took.
- **Rule (owner, 2026-11-20; plan v0.8, D2):** a budget stop exits 1 with one line
  `error: <script or step> stopped: over its budget of <n>s`, naming the variable that sets the budget. There is no
  exit code of its own.
- In short: 300 s by default; `CTXM_BUDGET_SECONDS=<n>` for one run, `CTXM_STEP_BUDGET_SECONDS=<n>` for each step of
  `check.sh`; logs in `.cache/check/<step>.log`, also for a stopped step.

## Reading the code
1. `scripts/build.sh`, its first lines: the entry every script has.
2. `scripts/lib/budget.sh`, top to bottom: `ensure_budget`, `run_within_budget`, `start_run`, `finish_run`.
3. `scripts/lib/budget-group.sh`: `stop_run`, `signal_run`; `scripts/lib/budget-signals.sh`: the traps.
4. `scripts/lib/budget-run.sh`: the watch.
5. `scripts/check.sh`: `run_step` and `seconds_allowed`, the second use of `run_within_budget`.
6. `scripts/lib/tests/budget-stop.test.mjs`: the first of the saved tests (`tests.md`).
