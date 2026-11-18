---
id:
title: "Core: unapplying the last or every template keeps the project's own layer"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-167]
scope: [crates/core/src/unapply/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-167 worker]
approved_by:
---
## Goal
Since TSK-167 a project can have an own layer (`.ctxm/own.toml`, files marked `.` in the lock). Unapplying the last
template (`Unapplying::Last`) or every template (`UnapplyRequest::Everything`) still treats the project as one
with nothing left: the own layer's parts in shared files are given back to the original with the template's, files
only the own layer writes are given back too, and the lock goes while `.ctxm/own.toml` and `.ctxm/own/` stay behind,
no longer read by anything. REQ-009 §2a.8 says "unapplying every template leaves only them" (the own parts). This
may belong with the REQ-009 §6.2 task the Leader already plans.

## Acceptance criteria
```gherkin
Scenario: the own layer outlives the templates
  Given a project with [game-code] and an own fragment for CLAUDE.md and one for .claude/rules/project.md
  When every template is unapplied
  Then CLAUDE.md holds only the original and the own part, .claude/rules/project.md stays, and status reports both
    as managed
```

## Out of scope
- The CLI and web UI.

## Testing notes
- Core tests on an in-memory project with a draft applied (`draft/tests/applying_setup.rs`).
