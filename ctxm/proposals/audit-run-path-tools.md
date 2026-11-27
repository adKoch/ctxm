# audit-run-path-tools
Proposed by: problem-solver, task `REQ-012-2G-audit-followups` (fix round 1, 2026-11-27).

Proposed: in `scripts/audit/tests/audit-run.mjs`, the audit's PATH could also drop the caller's PATH the same way (a
tool folder like `refresh-tools.mjs`), because a host tool found by name there is caught today only because the shell
check compares the paths; outside nit 4, which named the refresh tests. Changes no behaviour.
