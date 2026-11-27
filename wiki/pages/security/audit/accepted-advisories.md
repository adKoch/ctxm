---
covers: [scripts/audit/accepted-advisories.jsonl, scripts/audit/accepted.mjs, scripts/audit/check-accepted.mjs, scripts/audit/report.mjs, scripts/audit/answer.mjs]
reviewed: 2026-11-27
---
# Accepted advisories

How the dependency audit accepts a known advisory: the list's format, who may add to it, how an entry is judged and how to add one (output: `docs/scripts.md`, Accepted advisories).

- **Rule (owner, 2026-11-22, Q-O5b "Add a list"; `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the
  audit reads a reviewed list of accepted advisories, one entry per advisory with its reason; an accepted finding
  passes and is still printed as accepted, with its reason.
- **Rule (main, 2026-11-22, Q-M7 in `ctxm/plans/v0.8.md`):** an entry that matches no finding fails the audit, so
  the list never holds more than the audit finds.
- **Rule (`.claude/rules/network-security.md` rule 12; `CLAUDE.md` Security):** an entry is added or removed only by
  a reviewed change, on the owner's decision; no agent adds one inside an item.

## The list
`scripts/audit/accepted-advisories.jsonl`, in the repository beside the controls. One JSON object a line with exactly
`lock`, `package`, `version`, `advisory` and `reason`, each a text; empty lines and lines starting with `#` hold none.
The first four are spelled as the audit prints the finding (`Cargo.lock libz-sys 1.1.29 RUSTSEC-2026-0544`), plain
words only; the reason is at most 200 characters, so it is printed whole, escaped like every field.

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

## Adding an accepted advisory
1. The audit failed on a finding, and the owner chose to accept it over changing the dependency.
2. Copy the finding's fields from the audit's line: `Cargo.lock: vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 …`
   gives `{"lock": "Cargo.lock", "package": "libz-sys", "version": "1.1.29", "advisory": "RUSTSEC-2026-0544",
   "reason": "…"}`. The reason says why ctxm is not exposed, and cites the owner's words.
3. Run `scripts/audit.sh`: the finding is printed as `accepted` with the reason and the audit passes.
4. Commit the list in a change of its own, reviewed like code. When the dependency is upgraded, the entry no longer
   matches and the audit fails: take it out in the same change.

## What must not change
- The answer is agreed before the list is applied; `count_agreed_findings` counts accepted lines with the
  vulnerable ones, so an accepted finding never hides a disagreement.
- The list is read only through `accepted.mjs`, printed only through `escapeField`, and never by the controls.
- A new field is a change of the list's format: `FIELDS` in `accepted.mjs`, its header, this page and
  `docs/scripts.md` together, and an undeclared field stays refused.
- Tests: `scripts/audit/tests/accepted.test.mjs` (the module), `audit-accepted.test.mjs` (the audit, end to end).
