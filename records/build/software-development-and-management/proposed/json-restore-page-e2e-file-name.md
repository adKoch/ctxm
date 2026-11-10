---
id:
title: "Wiki: json/restore.md names the wrong e2e file for the resolved-conflict tests"
status: for the librarian (Leader triage 2026-11-10: a wiki-only fix, next maintenance batch)
requirement: REQ-005
release:
milestone:
branch:
depends_on: [TSK-128]
scope: [wiki/pages/core/formats/json/restore.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-128 reviewer
approved_by:
---
## Goal
`wiki/pages/core/formats/json/restore.md` (the paragraph on unapply after a resolved conflict) says the e2e tests
`unapply_*_resolved_*` are in `cli_json_journey.rs`. TSK-128 moved them to `cli_json_resolved_journey.rs`, so the
page sends a reader to a file that no longer holds them. The page names the file that holds them.

## Acceptance criteria
```gherkin
Scenario: the restore page points at the resolved-conflict e2e tests
  Given wiki/pages/core/formats/json/restore.md
  When a reader follows its e2e reference for the resolved-conflict unapply
  Then the named file holds the `unapply_*_resolved_*` tests
```

## Constraints
- Only the reference changes; the page's rules stay as they are.

## Out of scope
- The tests themselves.

## Release notes
- None (internal clean-up).
