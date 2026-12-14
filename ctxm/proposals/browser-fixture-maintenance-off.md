# Browser-check fixtures: git's automatic maintenance off (F2)
Proposed by: problem-solver, task `v0.8.1-F2-fixture-flake` (diagnosis in `ctxm/tmp/v0.8.1-F2-fixture-flake/report.md`).

Proposed: the fix above (`root.mjs` plus the `fixtures.test.mjs` regression test) as a fix item, for rc.2 or 0.8.2 as the owner decides. Why: F2 hits any full browser check with some small chance per tour root, and 0.8.0 has the same exposure.

Docs: missing in `wiki/pages/web-ui/checks/browser-drivers/fixtures.md`: the fixture library must keep its objects loose (git's automatic maintenance is off in `Root.environment()`), and why `gc.auto=0` is not enough.
