# Proposal: a saved check for script budgets, and a place for script tests
From: foundation-worker, task REQ-012-1A-script-budgets (2026-11-20).

Proposed: a saved check for the budget with a place for script tests and the scratch-copy helper (`make-copy.sh` in the probes is a draft) — the breaks are named: a stop leaves a process running; the stop line or exit code changes; a budgeted run starts with INT ignored.
Also proposed by: reviewer, task REQ-012-1A-script-budgets round 1 (2026-11-20).

Also proposed by: problem-solver, task REQ-012-1A-script-budgets round 2 (2026-11-20) — a saved test layer for `scripts/` (the scratch-copy helper `make-copy.sh` plus k1, w1 and j1 as tests). Why: the breaks are named and plausible — a holder kill leaves the run going, a stop leaves a process, Ctrl-Z or QUIT does not reach the run, and a nested budget is not refused.

Also (problem-solver, 1G round 1): a missing helper inside `run_within_budget` does not stop the run. It is called in a `||` context, where bash turns off exit-on-error, so a "command not found" there let a run continue without its signal traps (seen while I split the file). A saved test layer for `scripts/` (already proposed) or explicit checks would catch it.
