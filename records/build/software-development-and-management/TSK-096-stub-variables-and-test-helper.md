---
id: TSK-096
title: "Corrections: the stub refuses invalid variable names as the server does; one recording client helper in the web tests"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-096-stub-variables-and-test-helper
depends_on: [TSK-086]
scope: [web/stub/author-checks.ts, web/stub/author-request.ts, web/tests/helpers.ts, web/tests/client.test.ts, web/tests/client-authoring.test.ts, wiki/pages/server/template-editor-api.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/template-editor/sending.md]
wiki:
  - wiki/pages/web-ui/template-editor/sending.md   # the client copy of the name rule and why the stub is the gap; its Variables note changes with this task
  - wiki/pages/core/library/template-toml.md   # the name rule (not `project`, not a Jinja literal) the stub must repeat
  - wiki/pages/web-ui/checks/ui-testing.md   # how the web tests are laid out and run
  - wiki/pages/development/web-gotchas.md   # Svelte and Biome traps
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-086 worker
  - TSK-086 reviewer
  - TSK-095 worker
approved_by: standing approval (corrections)
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/checks/stub-and-tests.md   # closest model: the stub's save/check refusals and the client test files this task edits
- wiki/pages/server/template-editor-api.md   # the answers the stub must give: `bad-request` for a name twice, `library-error` (422) for an invalid one

## Goal
The contract stub answers a template save or check with an invalid variable name (`1st`, `a-b`, `project`, `true`)
as the server does, so tests and the Vite dev server see the server's refusal. Today `saveTemplate`,
`createTemplate` and `checkTemplate` on the stub refuse only a name given twice (`bad-request`) and store any other
name, while the server's core refuses it (`422 library-error`, `crates/core/src/library/variables.rs`).

Since TSK-095 split the client tests, `web/tests/client.test.ts` and `web/tests/client-authoring.test.ts` each hold
the same `recordingClient` helper (clean-code rule 17), the second with an exception comment; shared test setup lives
in `web/tests/helpers.ts`. The page's behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the stub refuses an invalid variable name as the server does
  Given a template save, create or check on the stub with a variable named 1st, a-b, project or true
  When it is answered
  Then the answer has the server's status and word, and nothing is stored

Scenario: one recording client helper
  When the web tests are read
  Then the recording client is written once, no test file carries an exception for it, and every client test passes

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- The server and the page do not change. API contract 0.3.0.

## Out of scope
- The template editor's own files (TSK-087 is in flight there).

## Testing notes
- Stub tests through the client; `scripts/check.sh`.

## Release notes
- None (internal).

## Log
- 2026-11-02: triaged by the Leader from proposed/stub-invalid-variable-names.md (TSK-086 worker, reviewer) and
  proposed/client-test-recording-helper.md (TSK-095 worker): corrections, one worker session, serve 0.4. Standing
  approval. Milestone 2, wave 7 beside TSK-087 (no shared code). Librarian references before dispatch.
- 2026-11-02: librarian batch set wiki: and Must read.
- 2026-11-02: librarian batch 1409b3c set wiki: and Must read. Scope extended by the Leader with wiki/pages/web-ui/template-editor/sending.md (its Variables bullet becomes untrue; text shared with TSK-087). Dispatched to worker (worktree), milestone 2 wave 7.
- 2026-11-03: resumed after a session end. Submitted a392392 (build, lint, test, check-wiki ok; Vitest 312). The stub now imports the page's `problemOf` from web/src/lib/template-editor/variables.ts (no second copy of the rule).
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — checkTemplate on the stub refuses as the save named by `save` does, so one refusal path covers all three operations
- Wiki: must-read wiki/pages/server/template-editor-api.md — invalid variable names come from the core's plan (`422 library-error`), after body, name, denylist and staleness
- Wiki: also used crates/core/src/library/variables.rs, crates/core/src/library/author/mod.rs (check_names runs first in `check`), crates/core/src/library/error.rs (InvalidVariable wording)
- Wiki: updated wiki/pages/web-ui/template-editor/sending.md (the Variables note no longer says the stub skips invalid names; the stub shares `problemOf`)
- Wiki: updated wiki/pages/server/template-editor-api.md (The stub: invalid variable name)
- Wiki: updated wiki/pages/web-ui/checks/stub-and-tests.md (stub variable refusal; `recordingClient` in helpers.ts)
- Wiki: saved ~5 min (template-editor-api.md) | cost ~3 min (where the clean-code rules live: .claude/rules/clean-code.md, found through rust-workspace.md)
- 2026-11-04: to reviewer, review round 1/3.
- 2026-11-04: review round 1/3: PASS on a392392 (non-blocking: the stub builds a placeholder DraftVariable to reach the name rule; splitting the rule out of `problemOf` belongs with TSK-097's variables.ts; the stub's refusal text now follows `problemOf`; JS vs byte sort order only for non-BMP names).
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — checkTemplate on the stub refuses as the save named by `save` does, so one refusal path (`saveRefusal`) covers save, create and check
- Wiki: must-read wiki/pages/server/template-editor-api.md — server order: body (`bad-request`), name, denylist, staleness, then the core's plan, where an invalid variable is `422 library-error`
- Wiki: also used .claude/rules/clean-code.md (rules 11, 15, 17), crates/core/src/library/variables.rs, crates/core/src/library/error.rs, crates/core/src/library/author/mod.rs
- Wiki: saved ~5 min (template-editor-api.md, order of refusals) | cost ~0 min
