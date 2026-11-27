---
covers: [scripts/audit/accepted.mjs, scripts/audit/answer.mjs, scripts/audit/tests/accepted.test.mjs, scripts/audit/tests/audit-accepted.test.mjs]
reviewed: 2026-11-27
---
# What must not change in the accepted list

What a change of the accepted list's reading must keep, and the tests that hold it.

- The answer is agreed before the list is applied; `count_agreed_findings` counts accepted lines with the
  vulnerable ones, so an accepted finding never hides a disagreement.
- The list is read only through `accepted.mjs`, printed only through `escapeField`, and never by the controls.
- A new field is a change of the list's format: `FIELDS` in `accepted.mjs`, its header, `README.md`, `adding.md`'s
  example entry, `judging.md`, this page and `docs/scripts.md` together, and an undeclared field stays refused.
- Tests: `scripts/audit/tests/accepted.test.mjs` (the module), `audit-accepted.test.mjs` (the audit, end to end).
