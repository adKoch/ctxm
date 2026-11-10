---
id:
title: "E2e tests: tests/e2e/tests/cli_json_journey.rs is over the 200-line limit"
status: became TSK-128
requirement: REQ-005
release: 0.5.1
milestone:
branch:
depends_on: [TSK-124]
scope: [tests/e2e/tests/cli_json_journey.rs, tests/e2e/tests/cli_json_*.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-124 worker
approved_by:
---
## Goal
`tests/e2e/tests/cli_json_journey.rs` has 285 lines since TSK-124 (181 before), over the 200 lines of
`.claude/rules/clean-code.md` rule 11. TSK-124's scope held only this e2e file, so its resolved-conflict journey
(the owner's v0.5.0 smoke test, with its step builders) went there with an exception comment. The file mixes the
apply/update/unapply demo with the resolve-then-unapply journey. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the JSON journey's e2e tests stay within the file limit
  Given the e2e files that test the JSON journey
  When their lines are counted
  Then each has at most 200 lines, no exception comment is left for it, and the same tests pass
```

## Out of scope
- What the CLI does.

## Release notes
- None (internal clean-up).
