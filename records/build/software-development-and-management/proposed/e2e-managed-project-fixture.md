---
id:
title: One shared e2e fixture for a project with a ctxm history
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-030]
scope: [tests/e2e/src/**, tests/e2e/tests/cli_status.rs, tests/e2e/tests/cli_diff.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-030 worker]
approved_by:
---
## Goal
`tests/e2e/tests/cli_status.rs` and `cli_diff.rs` each build a temporary project with a history (lock, `rendered`
copies, managed files written from `compose_save`) with their own copy of the same ~40 lines, because TSK-030's scope
did not include the shared e2e crate (`tests/e2e/src/`). The apply, update and resolve tests will need the same
fixture; one shared builder keeps them from drifting (clean-code rule 17).

## Acceptance criteria
```gherkin
Scenario: one fixture builds a managed project for every CLI e2e test
  Given the e2e tests of status and diff
  When they need a project with a ctxm history
  Then they use one shared builder, and their assertions are unchanged
```

## Constraints
- Correction: no behaviour change; every existing test passes unchanged in what it asserts.
