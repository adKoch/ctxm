---
covers: [scripts/lib/budget-group.sh, scripts/lib/budget.sh, scripts/lib/tests/budget-reused-number.test.mjs, scripts/browser/lib/focus.mjs]
reviewed: 2026-11-29
---
# The stop in detail, and what no saved test holds

How `stop_run` ends a run and signals a first process that has no group yet, and the two cases of the scripts that no saved test covers (`how-it-works.md`, `tests.md`).

## The stop
- `stop_run` (`budget-group.sh`) sends TERM, waits up to `STOP_GRACE_SECONDS` while the run has members
  (`run_has_members`, looked at every tenth of a second), then sends KILL and waits up to `STOP_KILL_WAIT_SECONDS`
  (1 s). A KILL cannot be refused, so a run still there after that wait is one the kernel is still ending.
- A signal that finds no group goes to the first process's number (`signal_run`), but only when that process is a
  child of the holder, is stopped and is outside the group its number names (`is_first_process_without_group`). A
  number the holder has collected and the system gave to another process is never signalled
  (`budget-reused-number.test.mjs`).

## Not saved as tests
- The wait after KILL: there is no way to make it fail reliably. Probed.
- `tabStops`' closed round in `scripts/browser/lib/focus.mjs` (the Tab loop stops when the focus comes round): the
  browser check has no page double to run it against, so only the real run in `scripts/browser-check.sh` shows it.
