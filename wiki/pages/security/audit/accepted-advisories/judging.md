---
covers: [scripts/audit/accepted.mjs, scripts/audit/check-accepted.mjs, scripts/audit/report.mjs, scripts/audit/answer.mjs]
reviewed: 2026-11-27
---
# Judging an accepted entry

How the audit checks the accepted list before it audits, which finding an entry accepts, and what a change of the list's reading must keep.

## How an entry is judged
1. Before anything is audited, `check-accepted.mjs` reads the whole list (`parseAcceptedList`,
   `requireScannedLocks`): a line that is not one object, a missing or empty field, an undeclared field, a naming
   field that is not a plain word, a reason over 200 characters, a repeat, or a lock the audit does not scan stops the
   audit with `<list>:<line>: <what is wrong>`.
2. While a project lock is read, `report.mjs` passes that lock's entries to `decideAnswer`, which first agrees the
   answer with the tool's exit code and only then sets the findings apart (`splitAccepted`): the answer is the
   tool's, never the list's.
3. An entry accepts the `vulnerable` line whose package, version and advisory are its own, byte for byte: not another
   package, version or lock, not a case variant of the id, never a warning. The accepted line is
   `accepted <package> <version> <advisory> <title> reason <reason>`.
4. An entry that accepted nothing becomes `unmatched <package> <version> <advisory> line <n>`, and the audit fails.
5. The controls are read without the list, and an entry naming a control's lock is refused, so no entry can stand in
   for data that lost a control's advisory.

## What must not change
- The answer is agreed before the list is applied; `count_agreed_findings` counts accepted lines with the
  vulnerable ones, so an accepted finding never hides a disagreement.
- The list is read only through `accepted.mjs`, printed only through `escapeField`, and never by the controls.
- A new field is a change of the list's format: `FIELDS` in `accepted.mjs`, its header, `README.md`, this page and
  `docs/scripts.md` together, and an undeclared field stays refused.
- Tests: `scripts/audit/tests/accepted.test.mjs` (the module), `audit-accepted.test.mjs` (the audit, end to end).
