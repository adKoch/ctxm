---
id: TSK-072
title: "API: compose with a follow flag per source and a description; save a template's description"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-072-api-follow-and-description
depends_on: [TSK-069, TSK-070]
scope: [crates/server/src/api/compose.rs, crates/server/tests/contract/library_writes.rs, crates/server/tests/contract/description_writes.rs, web/src/views/ComposeScreen.svelte, web/tests/compose.test.ts, crates/server/src/api/template.rs, crates/server/src/api/library.rs, crates/server/src/api/mod.rs, crates/server/src/api/refusal.rs, crates/server/src/api/request.rs, crates/server/src/api/description.rs, docs/api/openapi.yaml, web/src/lib/api/**, web/stub/contract.ts, web/stub/library.ts, web/stub/middleware.ts, web/tests/client.test.ts, tests/e2e/tests/server_*.rs, wiki/pages/server/**]
wiki:
  - wiki/pages/server/guard.md   # check order for every write
  - wiki/pages/server/local-security.md   # what the local server may write
  - wiki/pages/development/packaging.md   # Versions: info.version of the contract versions the API on its own
  - wiki/pages/core/library/joining.md   # compose_link and compose_copy behind the endpoint
  - wiki/pages/core/library/writing-copies.md   # refusals and the one commit
  - wiki/pages/web-ui/screens/operations.md   # API operations the UI calls
  - wiki/pages/testing/e2e.md   # server e2e tests
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/api-contract.md   # closest model: keeping contract, server and stub in step; check-api
- wiki/pages/server/local-server.md   # crates/server layout, conventions, tests
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub that must serve the same shapes

[reviewer, tester]
- wiki/pages/testing/probes/server-probes.md   # probes of the server's writes and guards

## Goal
The page can compose a template with a follow flag per source and an optional description, and save a local
template's description, through the local API with the same guards as today's writes (REQ-003 §2.3, §2.5;
ADR-017).

## Acceptance criteria
```gherkin
Scenario: compose with follow flags and a description
  Given the server and a valid token
  When the page composes t from sources each marked followed or not, with a description
  Then t is stored as the core composes it, and the answer says what was stored

Scenario: a clash comes back as a refusal
  Given a copied and a followed source that clash
  When the page composes
  Then the answer is a refusal naming the clash, and nothing is written

Scenario: save a description
  Given a local template read at commit C
  When the page saves a new description with C
  Then it is stored as one commit, and a save with an older commit, for a subscribed template or with an invalid text is refused with its reason

Scenario: the guards still hold
  Given requests without the token, from another origin or host, or of the wrong method
  When they reach the new and changed endpoints
  Then they are refused as every write is today

Scenario: contract and stub agree
  When scripts/check.sh runs
  Then every step passes, including check-api, and the stub serves the same shapes as the server
```

## Constraints
- REQ-002 §3 security; the writes stay the only ones besides resolve. The compose request's old single join choice
  is replaced (ADR-017 consequences); `info.version` of the contract is raised.

## Out of scope
- The screens (TSK-073, TSK-074).

## Testing notes
- Server e2e tests against a temporary library; check-api; the Vitest client tests on the stub.

## Release notes
- None (internal API, used by the page).

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: TSK-069 and TSK-070 merged. Notes for this task from them: the core's clash refusals are a new
  `ComposeError` the server must map (TSK-069); TSK-070 added `WriteError` Stale/UnknownTemplate/Unsaved/Template with
  refusal words 409 library-changed, 404 template-not-found, 409 unsaved-changes in refusal.rs, still to be documented
  in the API contract. Dispatched to worker (worktree), milestone 2 wave 2.
- 2026-10-31: worker Exception (input-required) on c22bcc4: replacing the old `join` breaks three files outside
  scope (server contract tests `library_writes.rs`, ComposeScreen.svelte, compose.test.ts). Leader: option A, the
  three files (plus a new contract test file next to library_writes.rs) added to scope; ComposeScreen only moves to
  the new request shape (TSK-073 replaces the screen later; no other running task touches these files). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the contract tests check the server's replies against the closed schemas, so a new field (Template `commit`) and the new error words had to go into openapi.yaml before the tests would pass.
  Wiki: must-read wiki/pages/server/local-server.md — core errors become contract words only in `api/refusal.rs`, and writes hold `AppState::writing`. I followed both for `refusal::compose` and the description handler.
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — `stub/examples.ts` serves the contract's examples, so changing the `getTemplate` example (adding `commit`) changed what the stub serves.
  Wiki: also used wiki/pages/core/library/editing-descriptions.md (the WriteError mapping and order: stale check first, then the name), wiki/pages/server/guard.md (one hostile construct per test), wiki/pages/development/packaging.md (info.version raised by this task)
  Wiki: updated wiki/pages/server/api-contract.md, wiki/pages/server/local-server.md, wiki/pages/server/local-security.md, wiki/pages/server/guard.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/screens/operations.md, wiki/pages/development/packaging.md
  Wiki: saved ~15 min (wiki/pages/core/library/editing-descriptions.md) | cost ~5 min (whether the contract schema checker supports allOf or $ref siblings: read crates/server/tests/contract/schema.rs)
  Proposed: records/build/software-development-and-management/proposed/api-readme-three-writes.md (docs/api/README.md and AppState's doc comment still describe two writes and the old join choice)
- 2026-10-31: submission eb157ef (on c22bcc4 and merge of main f7bfe22): contract 0.2.0; compose takes follow per
  source and an optional description, old `join` is 400; clashes 409 variable-clash/entry-clash; new
  `setTemplateDescription` (POST /templates/description, readAt from getTemplate's new `commit`); stub refuses as the
  core; ComposeScreen moved to the new request (radio kept); new e2e and contract tests; check.sh passes.
  `crates/server/tests/contract/main.rs` (registers the new contract test module) accepted by the Leader with the
  scoped new file. Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the contract tests check replies against closed schemas, so the Template `commit` field and the new error words had to be in openapi.yaml before the server's replies would pass.
  Wiki: must-read wiki/pages/server/local-server.md — core errors become contract words only in `api/refusal.rs` (`refusal::compose` added there), and writes hold `AppState::writing` (the description handler does).
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — `stub/examples.ts` serves the contract's examples, so adding `commit` to the getTemplate example changed what the stub serves.
  Wiki: also used wiki/pages/core/library/editing-descriptions.md (WriteError order and words), wiki/pages/server/guard.md (one hostile construct per test), wiki/pages/development/packaging.md (info.version raised by this task)
  Wiki: updated wiki/pages/server/api-contract.md, wiki/pages/server/local-server.md, wiki/pages/server/local-security.md, wiki/pages/server/guard.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/screens/operations.md, wiki/pages/development/packaging.md
  Wiki: saved ~15 min (wiki/pages/core/library/editing-descriptions.md) | cost ~5 min (whether the contract schema checker supports allOf or $ref siblings: read crates/server/tests/contract/schema.rs)
  Proposed: records/build/software-development-and-management/proposed/api-readme-three-writes.md
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on eb157ef (guards: token, Host, Origin, form body, methods, each with snapshots;
  path safety; stale/unknown/unsaved refusals; no new dependencies). Non-blocking: (1) a malformed name gets 404
  template-not-found on the description save but 400 invalid-name on compose/getTemplate → folded into TSK-077;
  (2) docs/api/README.md security prose out of date → TSK-077 (proposed `api-readme-three-writes`); (3)
  ComposeScreen header comment (TSK-073 replaces the screen). Reviewer's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — Labels' `shown` is `library::escaped` and a new word needs an `openapi.yaml` enum entry; the four new words are in the ErrorBody enum and have Conflict examples.
  Wiki: must-read wiki/pages/server/local-server.md — core errors become contract words only in `api/refusal.rs`, and the library is opened at HEAD on each request; this is why getTemplate's `commit` matches the manifest it read (pinned commit).
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — the stub must refuse in the server's order; checked against `refuse_if_stale` before `Describing::new`, and clash before store.
  Wiki: must-read wiki/pages/testing/probes/server-probes.md — one hostile header per refusal test, because the guard order hides later checks; `server_library_write_guards.rs` keeps to it.
  Wiki: also used wiki/guidelines.md (not opened; the worker role's allowance for wiki descriptions came from .claude/agents/worker.md)
  Wiki: saved ~10 min (wiki/pages/testing/probes/server-probes.md) | cost ~3 min (whether the worker may edit wiki pages outside scope: answered in .claude/agents/worker.md, not in the wiki)
- 2026-10-31: merged into main.
