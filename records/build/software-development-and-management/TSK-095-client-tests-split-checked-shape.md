---
id: TSK-095
title: "Corrections: split client.test.ts; one shape for a checked and an authored template; authoring module comment names the moved page"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-095-client-tests-split-checked-shape
depends_on: [TSK-093]
scope: [web/tests/client.test.ts, web/tests/client-*.test.ts, crates/core/src/library/author/mod.rs, docs/api/openapi.yaml, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/server/template-editor-api.md]
wiki:
  - wiki/pages/web-ui/checks/ui-testing.md   # how the web tests are laid out and share helpers, for the split
  - wiki/pages/server/server-tests.md   # the contract tests check every reply against openapi.yaml, so a schema change is observed there
  - wiki/pages/server/api-contract.md   # how openapi.yaml, the version and check-api.sh relate
  - wiki/pages/development/scripts.md   # check-api.sh and check.sh
  - wiki/pages/development/web-gotchas.md   # Biome and test traps
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-093 worker
  - TSK-093 reviewer
  - librarian (0.4 milestone 1 maintenance)
approved_by: standing approval (corrections)
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/checks/stub-and-tests.md   # closest model: the stub and the client tests of the template editor, which carry the checked-template answer
- wiki/pages/server/template-editor-api.md   # the check and the save answer one shape (`authored`); what a checked template is

## Goal
`web/tests/client.test.ts` is 230 lines after TSK-093, over the 200-line limit of clean-code rule 11, and carries an
exception comment whose only reason was the task's scope; a separate test file reads better. In
`docs/api/openapi.yaml` the schema `CheckedTemplate` repeats all seven fields of `Authored`, changing only the
descriptions, so a later change to one can miss the other (the TypeScript side already has
`type CheckedTemplate = Authored`). The module comment of `crates/core/src/library/author/mod.rs` names
`wiki/pages/core/authoring.md`, which moved to `wiki/pages/core/library/writes/authoring.md`. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the client tests fit the file limit
  When the web test files are read
  Then none is over 200 lines, none carries a size exception, and every client test still runs and passes

Scenario: one shape for a checked and an authored template
  When openapi.yaml is read
  Then a checked template's answer is described by the same shape as an authored one, and the contract tests and scripts/check-api.sh pass

Scenario: the comment names an existing page
  When the authoring module comment's wiki path is looked up
  Then the file exists

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- Behaviour unchanged; API contract stays 0.3.0 (owner-approved).

## Out of scope
- Any change to what the API answers.

## Testing notes
- `scripts/check.sh`, `scripts/check-api.sh`.

## Release notes
- None (internal).

## Log
- 2026-11-02: triaged by the Leader from proposed/client-test-file-size.md and TSK-093 review finding 3: a
  correction (behaviour unchanged, one worker session, serves 0.4). Standing approval. Milestone 2, wave 5 beside
  TSK-085 (no shared code). Librarian references before dispatch.
- 2026-11-02: librarian batch 786b1fb set wiki: and Must read. Leader folded in proposed/doc-comment-authoring-page-moved.md (one comment line, behaviour unchanged) and narrowed the test files to client*.test.ts (TSK-085 adds its own). Dispatched to worker (worktree), milestone 2 wave 5.
- 2026-11-02: submitted c6a4123 (check.sh rc 0; Vitest 29 files, 292 tests).
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — `checkTemplate` (TSK-093) refuses as the save named by `save` does and answers what it would store; its client test was in client.test.ts. That told me which describe block to move, and the page now names both files.
- Wiki: must-read wiki/pages/server/template-editor-api.md — the check answers `authored` with the commit checked. That confirmed the two schemas describe one shape; I added a line that the contract uses the single schema `Authored`.
- Wiki: read wiki/pages/web-ui/checks/ui-testing.md, .claude/rules/clean-code.md (rules 11 and 17)
- Wiki: updated wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/server/template-editor-api.md
- Wiki: saved ~5 min (stub-and-tests.md) | cost ~3 min (where the clean-code rules live: .claude/rules/clean-code.md; the wiki only refers to it)
- Proposed: records/build/software-development-and-management/proposed/client-test-recording-helper.md
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on c6a4123 (the second `recordingClient` copy is a marked exception; moving it is proposed/client-test-recording-helper.md, triaged at milestone 2).
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — `checkTemplate` refuses as the named save does and answers what it would store. I used that to confirm the moved check test is the whole check coverage and that the page now names both test files correctly.
- Wiki: must-read wiki/pages/server/template-editor-api.md — the check answers `authored` with the commit checked. That is why removing `CheckedTemplate` changes no reply. The added line (one schema, `Authored`, matching the web type) is accurate.
- Wiki: read .claude/rules/clean-code.md rules 11 and 17 (via the task's Goal and the exception comment)
- Wiki: saved ~5 min (template-editor-api.md)
- Proposed: none filed by the reviewer. The worker filed records/build/software-development-and-management/proposed/client-test-recording-helper.md, and I checked it is well formed.
