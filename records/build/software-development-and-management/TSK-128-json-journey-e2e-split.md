---
id: TSK-128
title: "E2e tests: tests/e2e/tests/cli_json_journey.rs is over the 200-line limit"
status: submitted
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-128-json-journey-split
depends_on: [TSK-125]
scope: [tests/e2e/tests/cli_json_journey.rs, tests/e2e/tests/cli_json_*.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-124 worker
approved_by: standing approval (correction: behaviour unchanged, one worker session, serves the release)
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

## Constraints
- The tests keep checking the same outcomes; no test is dropped.

## Out of scope
- What the CLI does.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-10: from proposed/json-journey-e2e-file-size.md (TSK-124 worker), triaged as a correction with standing approval. Wave 3, after TSK-125 (same file).
