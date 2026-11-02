---
id: TSK-093
title: "API: check a template draft and mark its code without saving"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-093-api-check-draft-marks
depends_on: [TSK-084]
scope: [crates/server/src/api/**, crates/server/tests/**, docs/api/**, web/src/lib/api/**, web/stub/**, web/tests/client.test.ts, wiki/pages/server/**, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-084 worker
  - TSK-084 reviewer
approved_by: adam koc (chat, 2026-11-02 — "API check, no save (Recommended)")
---
## Goal
The template editor can show each file's code marks, and any refusal, for a draft that is not saved yet, so a file
that can run code is marked before the save (REQ-004 §4; ADR-019 §4). Nothing is written.

## Acceptance criteria
```gherkin
Scenario: a draft is marked without saving
  Given a draft of a new or edited template with a hook, a script and a plain file
  When the page asks the server to check it
  Then the answer marks each entry as a save would, and the library's HEAD and status are unchanged

Scenario: a bad draft is refused as a save would be
  Given a draft a save would refuse
  When it is checked
  Then the same refusal word comes back and nothing is written

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the contract, the stub and the guards cover the new operation
```

## Constraints
- The guards of every other operation (token, Host, Origin). One marking rule, the core's.

## Out of scope
- The editor screen (TSK-085).

## Testing notes
- Contract tests; the stub; one e2e guard test.

## Release notes
- None (used by the template editor).

## Log
- 2026-11-02: written by the Leader from the owner's answer ("API check, no save (Recommended)") to the TSK-084 gap. Milestone 2, after TSK-084, before TSK-085. Librarian references before dispatch.
