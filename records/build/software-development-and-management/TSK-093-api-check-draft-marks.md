---
id: TSK-093
title: "API: check a template draft and mark its code without saving"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-093-api-check-draft-marks
depends_on: [TSK-084]
scope: [crates/server/src/api/**, crates/server/tests/**, docs/api/**, web/src/lib/api/**, web/stub/**, web/tests/client.test.ts, wiki/pages/server/**, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/screens/operations.md]
wiki:
  - wiki/pages/core/authoring.md   # the plan whose marks and refusals the check must repeat (one marking rule)
  - wiki/pages/server/api-writes.md   # core pieces behind the server, code marks (`risks_of`), where a new operation joins the docs
  - wiki/pages/server/api-contract.md   # contract shape, refusal words, scripts/check-api.sh
  - wiki/pages/server/guard.md   # token, Host, Origin order; the e2e guard tests to extend
  - wiki/pages/server/local-server.md   # how the server and AppState are built
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and client tests that must cover the new operation
  - wiki/pages/testing/probes/server-probes.md   # snapshot around refusals: nothing written, HEAD and status unchanged
  - wiki/pages/server/local-security.md   # rules behind the guards
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-084 worker
  - TSK-084 reviewer
approved_by: adam koc (chat, 2026-11-02 — "API check, no save (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/template-editor-api.md   # the closest model: the author operations this one joins (on main once TSK-084 merges; read from that branch until then)
- wiki/pages/core/authoring.md   # the core plan whose marks and refusals the check repeats
- wiki/pages/server/api-writes.md   # core pieces behind the server and where a new operation is documented

[worker, reviewer]
- wiki/pages/server/server-tests.md   # contract tests and e2e guard tests to extend (from TSK-084, as above)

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
- 2026-11-02: librarian batch 7342b7d set wiki: and Must read (two pages arrive with TSK-084). Dispatch only after TSK-084 merges.
- 2026-11-02: TSK-084 merged; dispatched to worker (worktree), milestone 2 wave 4.
- 2026-11-02: submitted ccf57b1 (build, lint, format, test, check-api, check-wiki ok; Vitest 292). Known gap: `409 unsaved-changes` is found only by the save (library state, not the draft).
- 2026-11-02: scope extended by the Leader: wiki/pages/web-ui/screens/operations.md (its `covers` includes web/src/lib/api/**).
- Wiki: must-read wiki/pages/server/template-editor-api.md — the refusal order body, name, denylist, staleness, plan, store, with the lock taken after the checks that read no library; the check repeats it up to the plan
- Wiki: must-read wiki/pages/core/authoring.md — `AuthorPlan.entries` carry `risks` from `apply::risks_of` over the `PlannedStore`, so the plan's own marks are the one marking rule the check answers
- Wiki: must-read wiki/pages/server/api-writes.md — a new operation joins `docs/api/README.md` (operations table, Security "What it writes", denylist table), `local-security.md` and `AppState`'s doc
- Wiki: must-read wiki/pages/server/server-tests.md — contract tests check every reply against openapi.yaml with closed objects; `author_refusals.rs` holds the one table of save refusals, reused for the check
- Wiki: also used wiki/pages/server/guard.md, wiki/pages/server/local-server.md, wiki/pages/server/api-contract.md, wiki/pages/web-ui/checks/stub-and-tests.md
- Wiki: updated wiki/pages/server/template-editor-api.md, wiki/pages/server/api-writes.md, wiki/pages/server/server-tests.md, wiki/pages/server/local-server.md, wiki/pages/server/local-security.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/screens/operations.md
- Wiki: missing — no page says the contract test binary can send raw hostile requests (`Served::request` + `.without`/`.header`), so a guard test needs no `tests/e2e` file; added to server-tests.md
- Wiki: saved ~15 min (template-editor-api.md, server-tests.md) | cost ~3 min (whether `GitLibrary::open` pins one commit, to drop the lock on the check)
- Proposed: records/build/software-development-and-management/proposed/client-test-file-size.md
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on ccf57b1 (non-blocking: the check never answers the store's `409 unsaved-changes`; client.test.ts 230 lines with an exception comment; `CheckedTemplate` repeats `Authored`'s fields; guard.md lists only e2e guard files).
- Wiki: must-read wiki/pages/server/template-editor-api.md — order body, name, denylist, staleness, plan, store, with the lock after the checks that read no library; the check repeats it up to the plan.
- Wiki: must-read wiki/pages/core/authoring.md — `AuthorPlan.entries` carry `risks` from `apply::risks_of`, and `store_template` refuses stale or uncommitted work. That is why `unsaved-changes` is outside the plan.
- Wiki: must-read wiki/pages/server/api-writes.md — a new author operation joins the operations table in `docs/api/README.md`, the Security section and the denylist table; I checked all three.
- Wiki: must-read wiki/pages/server/server-tests.md — `author_refusals.rs` holds the one table of save refusals; the check reuses it through `refusals(head)`.
- Wiki: also used wiki/pages/server/guard.md, wiki/pages/server/local-server.md
- Wiki: missing — no page says the guard middleware's 415 comes before the axum extractors' 400 (the order the stub has to copy). Noted in agents/reviewer/server-dry-run-check-operations.md
- Wiki: saved ~10 min (template-editor-api.md) | cost ~3 min (where the 415 is raised relative to the query extractor)
- 2026-11-02: Leader's decisions on the review: (1) the `unsaved-changes` gap is accepted as documented — it depends on the user's uncommitted work in the library, the save still refuses it and the editor keeps the draft; it goes into the RC's trade-offs. (2, 3) the test file split and one `CheckedTemplate` shape become correction TSK-095.
