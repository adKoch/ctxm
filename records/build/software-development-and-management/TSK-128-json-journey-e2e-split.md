---
id: TSK-128
title: "E2e tests: tests/e2e/tests/cli_json_journey.rs is over the 200-line limit"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-128-json-journey-split
depends_on: [TSK-125]
scope: [tests/e2e/tests/cli_json_journey.rs, tests/e2e/tests/cli_json_*.rs, tests/e2e/src/json_sandbox.rs, tests/e2e/src/lib.rs, wiki/pages/testing/e2e.md]
wiki:
  - wiki/pages/testing/tiers.md   # e2e files share support through the library; none copies a fixture
  - wiki/pages/core/formats/json/restore.md   # the resolved-conflict journey the tests check (TSK-125 is editing it)
  - wiki/pages/cli/unapply-command.md   # `unapply_sandbox` and the unapply behaviour the journey uses
  - wiki/pages/cli/update-command.md   # `update_sandbox` and the update step of the demo
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-124 worker
approved_by: standing approval (correction: behaviour unchanged, one worker session, serves the release)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/testing/e2e.md   # closest model: how e2e files, sandboxes and builders are organised and shared
- wiki/pages/development/rust-workspace.md   # the clean-code rules (200-line file limit) for test code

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
- 2026-11-10: librarian references set (fd4df69). Gaps: testing/e2e.md does not mention cli_json_journey.rs (only cli_journey.rs); e2e.md is at 486 words. Leader: wiki/pages/testing/e2e.md added to scope.
- 2026-11-10: TSK-125 merged; dispatched to the worker.
- 2026-11-10: worker exception (input-required): the two halves need a shared fixture; the wiki rule (e2e.md, tiers.md) puts fixtures only in the ctxm-e2e library (tests/e2e/src/), outside scope. Options A (widen scope to tests/e2e/src/json_sandbox.rs and lib.rs), B (copied fixture; against the rule), C (won't fix). Leader: A, within the rules; no concurrent task touches tests/e2e/src/.
- 2026-11-10: submitted, commit 88f1788. Sent to the reviewer.
  Wiki: must-read wiki/pages/testing/e2e.md — fixtures and builders go in the `ctxm-e2e` library and a test file never copies one or loads one with `#[path]`; that is why the shared fixture is in `json_sandbox.rs`.
  Wiki: must-read wiki/pages/development/rust-workspace.md — the clean-code limits apply to test code as well, so all three files, the new library module included, stay under 200 lines.
  Wiki: read wiki/pages/testing/tiers.md
  Wiki: updated wiki/pages/testing/e2e.md
  Wiki: saved ~5 min (wiki/pages/testing/e2e.md) — it showed directly that the shared fixture belongs in the library, which led to the scope Exception early
- 2026-11-10: review round 1/3 PASS (1 suggestion: wiki/pages/core/formats/json/restore.md:43 still names cli_json_journey.rs for the resolved-conflict tests; filed as a proposal). Merged into main.
  Wiki: must-read wiki/pages/testing/e2e.md — fixtures and builders go in the `ctxm-e2e` library and a test file never copies one or loads one with `#[path]`; I checked that json_sandbox.rs is the only home of the shared fixture.
  Wiki: must-read wiki/pages/development/rust-workspace.md — the clean-code rules (200-line limit) apply to test code too; I counted all three files, the library module included.
  Wiki: also used wiki/pages/core/formats/json/restore.md (that is where I found the stale e2e reference)
  Wiki: saved ~3 min (wiki/pages/testing/e2e.md)
  Proposed: records/build/software-development-and-management/proposed/json-restore-page-e2e-file-name.md
