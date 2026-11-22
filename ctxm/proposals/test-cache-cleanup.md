# test.sh clears stale test reports and scratch copies
Proposed by: problem-solver, task REQ-012-2E-budget-tests fix round 1 (2026-11-22)

Proposed: at its start, scripts/test.sh removes .cache/test/ reports and .cache/script-tests/ copies older than the longest budget, because a stop of test.sh in the middle of the scripts' tests leaves them behind (probed with TERM and KILL).
