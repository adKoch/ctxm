# Budget start-window nits from 2E r2
Proposed by: inspector, task REQ-012-2E-budget-tests round 2 (2026-11-22)

See ctxm/plans/v0.8.md "Notes from 2E's inspection r2": (1) budget-group.sh:38 — a holder continued alone (kill -CONT <holder pid>) after a start-window Ctrl-Z hangs past its budget with no stop line (the base hung too); (3) budget-start.test.mjs:57-58 reads $MARKS/late possibly empty; Docs: extending.md:40 wrong, limits.md missing the case. A fix inside REQ-012 with no behaviour change: for planner at the group's end.
