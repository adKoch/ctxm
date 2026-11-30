# Stale run folders and EXIT traps under the budget
Proposed by: problem-solver, task `REQ-010-7K-probe-tools` fix round 1.

- Move `remove_stale_runs` (and `LONGEST_RUN_MINUTES`) out of `scripts/lib/advisories.sh` into a shared helper and call it from `make_run_folder`, because folders that probe runs leave or keep (a budget stop, a difference) now stay in `.cache/` until someone deletes them by hand.
- Find out why bash skips its EXIT trap on a TERM under `timeout 0` and decide whether the budget should let the run's own EXIT traps run, because every script that cleans its cache folder through such a trap (`lint.sh`, `format.sh`, the probes) leaves it after a stop.
- Docs: `wiki/pages/development/script-budgets/limits.md` (at the word limit) does not say a budgeted script's EXIT trap does not run when the budget stops it.
