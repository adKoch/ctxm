# stop_run waits until the group is empty after KILL
Proposed by: foundation-worker, task REQ-012-2E-budget-tests (2026-11-22)

Proposed: `stop_run` waits, with a limit, until the group is empty after its KILL — today the script can end a few milliseconds before the killed processes, so "ends after everything it started" holds strictly only on the TERM path.
