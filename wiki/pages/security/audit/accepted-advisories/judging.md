---
covers: [scripts/audit/accepted.mjs, scripts/audit/check-accepted.mjs, scripts/audit/report.mjs, scripts/audit/answer.mjs]
reviewed: 2026-11-29
---
# Judging an accepted entry

How the audit checks the accepted list before it audits and which finding an entry accepts; what a change must keep is in `must-not-change.md`.

## How an entry is judged
1. Before anything is audited, `check-accepted.mjs` reads the whole list (`parseAcceptedList`,
   `requireScannedLocks`): a line that is not one object, a missing or empty field, an undeclared field, a naming
   field that is not a plain word, a reason over 200 characters, a repeat, or a lock the audit does not scan stops the
   audit with `<list>:<line>: <what is wrong>`.
   A list that is missing or cannot be read (no read permission) stops it the same way, with no line (`<list>: cannot be
   read`). CRLF line ends are no fault: the list is split at the line feed and the carriage return left at a line's end
   is white space to the JSON reader and to the empty-line test (`docs/audit.md`).
2. While a project lock is read, `report.mjs` passes that lock's entries to `decideAnswer`, which first agrees the
   answer with the tool's exit code and only then sets the findings apart (`splitAccepted`): the answer is the
   tool's, never the list's.
3. An entry accepts the `vulnerable` line whose package, version and advisory are its own, byte for byte: not another
   package, version or lock, not a case variant of the id, never a warning. The accepted line is
   `accepted <package> <version> <advisory> <title> reason <reason>`.
4. An entry that accepted nothing becomes `unmatched <package> <version> <advisory> line <n>`, and the audit fails.
5. The controls are read without the list, and an entry naming a control's lock is refused, so no entry can stand in
   for data that lost a control's advisory.
