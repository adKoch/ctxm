---
id: TSK-039
title: "`ctxm resolve`; `ctxm status` shows conflicted files"
status: submitted
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-039-resolve
depends_on: [TSK-015, TSK-030]
scope: [crates/core/src/resolve/** (new), crates/core/src/lib.rs (one line `pub mod resolve;`, shared with TSK-034), crates/core/src/status/**, crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `resolve` lines only; shared with TSK-035), crates/cli/src/commands/resolve.rs, crates/cli/src/commands/status.rs, crates/cli/src/porcelain.rs (new record kinds or values only; shared with TSK-035), tests/e2e/src/** (new fixtures only; shared with TSK-035), tests/e2e/tests/cli_resolve.rs, tests/e2e/tests/cli_status.rs, docs/cli.md (text shared with TSK-035), wiki/pages/cli/** (text shared with TSK-035), wiki/pages/core/history/status-and-diff.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-014; split out of TSK-035 by the Leader)
---
## Must read

## Goal
After an update leaves a conflict, the user sees which files are conflicted in `ctxm status`, fixes them, and marks
each done with `ctxm resolve <file>`; ctxm never treats a conflict as resolved on its own (ADR-004, ADR-014).

## Acceptance criteria
```gherkin
Scenario: status shows conflicted files
  Given a project whose history records a file as conflicted
  When `ctxm status` runs
  Then the file is listed as conflicted (in porcelain too), and the exit code is 2 while any conflict is left

Scenario: resolve marks a fixed conflict done
  Given a conflicted file from which the user removed the conflict markers ctxm wrote
  When `ctxm resolve <file>` runs
  Then the history no longer records it as conflicted, `ctxm status` lists it as modified, and no other file or copy
    changes

Scenario: resolve refuses while the markers are still there
  Given a conflicted file that still holds the conflict markers ctxm wrote
  When `ctxm resolve <file>` runs
  Then it is refused with a message naming the file and the marker line, nothing is written, and the exit code is 1

Scenario: refusals
  Given a project with no history, a file that is not conflicted, or a path the history does not list
  When `ctxm resolve` runs
  Then a named error says why, nothing is written, and the exit code is 1
```

## Constraints
- What counts as conflicted and resolved is decided in the core (pure, ADR-002); the write goes through
  `crates/project-fs`; `resolve` records its change through the history's existing save functions (TSK-034 owns
  changes to `crates/core/src/history/**`).
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built.
- Dependencies per ADR-012.

## Out of scope
- `ctxm update` and `diff --incoming` (TSK-035); `unapply` (TSK-034, TSK-036).

## Testing notes
Build conflicted histories in temporary projects with the e2e fixtures (no `update` command needed); edit files by
hand; check that nothing is written on every refusal.

## Release notes
`ctxm status` shows conflicted files; `ctxm resolve` marks a conflict done once you've fixed it.

## Log
- 2026-10-11: created by the Leader, split out of TSK-035 (librarian flag: wide). Wave 6, in parallel with TSK-034 and
  TSK-035.
