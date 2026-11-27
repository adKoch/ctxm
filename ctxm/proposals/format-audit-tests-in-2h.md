# 2H formats the existing audit tests first
Proposed by: foundation-worker, task REQ-012-2E-budget-tests (2026-11-22)

Proposed: 2H formats the existing `scripts/audit/tests/*.mjs` first — `biome check` from `web/` reports import order in `refresh-run.mjs` and `report.test.mjs` and a template-string finding in `report.test.mjs`, all from before this item.

Also proposed by the problem-solver on 2J fix round 1 (2026-11-27): add `scripts/browser/**/*.mjs` to `scripts/lint.sh` (Biome with `web/biome.json`); this is 2H's scope already.
