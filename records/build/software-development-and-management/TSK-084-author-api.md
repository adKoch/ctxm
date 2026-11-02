---
id: TSK-084
title: "API: read a template for editing; create and save a template"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-084-author-api
depends_on: [TSK-081, TSK-082]
scope: [crates/server/src/api/**, crates/server/src/state.rs, crates/server/tests/**, tests/e2e/tests/server_author*.rs, tests/e2e/tests/server_security.rs, docs/api/**, web/src/lib/api/**, web/stub/**, web/tests/client.test.ts, wiki/pages/server/**, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
  - wiki/pages/server/guard.md   # token, Host, Origin and content-type checks the new endpoints must pass
  - wiki/pages/server/local-security.md   # what the local server may write
  - wiki/pages/core/authoring.md   # the plan the endpoints build and its refusals, to map in refusal.rs
  - wiki/pages/core/storing-authored-templates.md   # the store the endpoints call: Stale, refusals, one commit
  - wiki/pages/core/library/editing-descriptions.md   # the sibling write: refusals and readAt
  - wiki/pages/testing/probes/server-probes.md   # probes of the running server
  - wiki/pages/web-ui/contract.md   # what the contract asks of the UI (text kinds, withheld content)
  - wiki/pages/web-ui/screens/operations.md   # the operations the UI calls
  - wiki/pages/testing/e2e.md   # server e2e tests
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/server/api-writes.md   # closest model: how the description save and compose were joined to the contract
- wiki/pages/server/api-contract.md   # keeping openapi.yaml, the server and the stub in step
- wiki/pages/server/local-server.md   # handlers, AppState::writing, refusal.rs, the contract tests
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub must answer as the server does

## Goal
The page can read a local template in a form it can edit (each entry's target, merge type, `render`, fragment
content and code mark, and the variables), create a new template, and save an edited one. These writes have the
same guards and refusals as today's writes (REQ-004; ADR-019).

## Acceptance criteria
```gherkin
Scenario: read for editing
  Given a local template with entries and variables
  When the page reads it for editing
  Then it gets every entry with its content, target, merge type, render and code mark, the variables, the description and the commit it read at

Scenario: create and save
  Given a new template, or an edit read at commit C
  When the page sends it
  Then it is stored as one commit, and the answer says what was stored

Scenario: refusals
  Given a stale commit, unsaved user work, a taken or malformed name, a bad target or merge type, or a template that is not local
  When the page sends it
  Then the answer is a refusal word the contract lists, with its reason, and nothing is written

Scenario: the guards hold
  Given no token, a foreign Host or Origin, a wrong method or content type
  When they reach the new endpoints
  Then they are refused as every write is, with nothing written

Scenario: contract and stub agree
  When scripts/check.sh runs
  Then every step passes, including check-api, and the stub answers as the server does
```

## Constraints
- REQ-002 §3 security; the server maps core errors only in `api/refusal.rs`; writes hold `AppState::writing`.
  The contract's `info.version` is raised.

## Out of scope
- The screens (TSK-085..087). The CLI (TSK-083).

## Testing notes
- Contract and e2e server tests on a temporary library; Vitest client tests on the stub.

## Release notes
- None (internal API, used by the page).

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: dispatched to worker (worktree), milestone 1 wave 3 (TSK-081, TSK-082 merged).
- 2026-11-02: librarian batch 3a9a02e rechecked references (authoring.md and storing-authored-templates.md).
  Flag (librarian): Must read is at the limit of 4, so core/authoring.md went to `wiki:`. If the worker finds it essential, swap it for local-server.md.
- 2026-11-02: submitted 26d6c7c (build, lint, test, check-wiki, check-api ok). API contract 0.2.0 → 0.3.0 (three new operations). Worker's gap: no plan-only operation marks unsaved content before a save (ADR-019 §4); TSK-085 may need one.
- Wiki: must-read wiki/pages/server/api-writes.md — a new write must join the others in docs/api/README.md and AppState's doc (both updated: "Five operations write").
- Wiki: must-read wiki/pages/server/api-contract.md — the contract tests treat objects as closed and schema.rs knows only some keywords (hex-only pattern), so the new schemas use only $ref, oneOf, const, enum, type, minimum, required, properties and items.
- Wiki: must-read wiki/pages/server/local-server.md — core errors become contract words only in api/refusal.rs, and writes hold AppState::writing from planning to writing.
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — the stub refuses in the server's order and a save moves the commit (the description save works the same way), mirrored for authoring.
- Wiki: also used wiki/pages/core/authoring.md, wiki/pages/core/storing-authored-templates.md, wiki/pages/core/library/editing-descriptions.md, wiki/pages/server/guard.md, wiki/pages/server/local-security.md
- Wiki: created wiki/pages/server/template-editor-api.md, wiki/pages/server/server-tests.md
- Wiki: updated wiki/pages/server/README.md, api-contract.md, api-writes.md, local-security.md, local-server.md, wiki/pages/web-ui/checks/stub-and-tests.md
- Wiki: saved ~15 min (wiki/pages/server/local-server.md and api-writes.md: where the refusal mapping, write lock and contract-test oracle live)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: CHANGES REQUESTED (3 blocking, clean-code limits: two contract-test refusal tables over 30 lines; stub `#store` over 30 lines; flag arguments `created: boolean` in the stub). Non-blocking: a 135-character doc line; the reviewer agrees there is no plan-only marks operation (ADR-019 §4).
- Wiki: must-read wiki/pages/server/api-writes.md — a new write joins the others in docs/api/README.md (Security, What it writes), AppState's doc and local-security.md; I checked that all three were updated ("Five operations write").
- Wiki: must-read wiki/pages/server/api-contract.md — the contract tests check replies against openapi.yaml with closed objects; I checked that the new reply schemas stay within the keywords schema.rs knows (the request schema's `discriminator` never passes through it).
- Wiki: must-read wiki/pages/server/local-server.md — core errors become contract words only in api/refusal.rs and writes hold AppState::writing; I checked `refusal::authoring` and the lock order in author.rs.
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — the stub refuses in the server's order and a save moves the commit; I checked author-checks.ts's order against author.rs.
- Wiki: also used wiki/pages/core/authoring.md, wiki/pages/core/storing-authored-templates.md, wiki/pages/server/template-editor-api.md, wiki/pages/server/server-tests.md, .claude/rules/clean-code.md
- Wiki: saved ~10 min (wiki/pages/core/authoring.md: refusal list and plan fields to compare with refusal.rs and the answer)
- 2026-11-02: owner on API contract 0.3.0: "Hold until review" (decide after the reviewer's report). Owner on marks before saving: "API check, no save (Recommended)" → TSK-093. Back to the worker, review round 2/3.
- 2026-11-02: resubmitted 9299d24 (review round 2/3; build, lint, test ok; no wiki page changed). All three blocking findings and the nitpick fixed.
- Wiki: no page changed in this round. The stub's behaviour described in wiki/pages/server/template-editor-api.md is unchanged.
- Wiki: saved ~0 min | cost ~0 min (the findings named the rules directly)
- 2026-11-02: to reviewer, review round 2/3.
- 2026-11-02: review round 2/3: PASS on 9299d24 (one nitpick: stub `#editable` 29 lines, under the hard limit). Merge waits for the owner's word on API contract 0.3.0 ("Hold until review").
- Wiki: must-read wiki/pages/server/api-writes.md — a new write joins the others in docs/api/README.md, AppState's doc and local-security.md; this round touches none of them, so the round-1 check stands.
- Wiki: must-read wiki/pages/server/api-contract.md — replies are checked against openapi.yaml by the contract tests; the refactored refusal table still runs every reply through `contract().check`.
- Wiki: must-read wiki/pages/server/local-server.md — core errors are mapped only in api/refusal.rs; this round changes no server code apart from a doc comment.
- Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — the stub refuses in the server's order; I checked that `saveRefusal` keeps the order request, name, entries.
- Wiki: read .claude/rules/clean-code.md (rules 1, 2 and 5 for the round-1 findings)
- Wiki: saved ~0 min | cost ~0 min (only the round-2 diff checked)
- 2026-11-02: owner on API contract 0.3.0: "Approve 0.3.0 (Recommended)". Merged.
