---
id: TSK-162
title: "API: a project's templates and own layer, its incoming update, and its draft's preview"
status: working
requirement: REQ-009
release: 0.7
milestone: 3
branch: task/TSK-162-api-draft
depends_on: [TSK-166, TSK-170, TSK-171]
scope: [crates/server/src/api/mod.rs, crates/server/src/api/status.rs, crates/server/src/api/projects.rs, crates/server/src/api/incoming.rs, crates/server/src/api/incoming/**, crates/server/src/api/draft.rs, crates/server/src/api/draft/**, crates/server/src/api/refusal.rs, crates/server/tests/**, docs/api/openapi.yaml, wiki/pages/server/api-contract.md, wiki/pages/server/README.md, wiki/pages/server/draft-api.md]
wiki:
  - wiki/pages/core/history/plans/attribution.md   # line marks (template, own, already in the file) the preview returns
  - wiki/pages/core/history/ctxm-folder/draft.md   # the draft's shape, and what a missing draft is
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # the own layer and how plans name it
  - wiki/pages/core/history/status-and-diff/README.md   # status of managed files, which template writes each file
  - wiki/pages/server/local-security.md   # token, local address and CSP hold for the new routes
  - wiki/pages/server/api-writes.md   # core pieces the server calls, and how routes join the contract
  - wiki/pages/cli/draft-command/README.md   # the CLI's preview, the same planning path to match
  - wiki/pages/core/history/plans/update-plan.md   # plan identifier and refusals of the incoming update
  - wiki/pages/web-ui/contract.md   # how the UI reads the answers (TSK-163 consumes them)
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/api-contract.md   # closest model: how a new answer joins openapi.yaml, its minor version and checks
- wiki/pages/core/history/ctxm-folder/draft-preview.md   # `preview_draft`: the files, marks and differences the route returns
- wiki/pages/core/history/plans/update-whole.md   # `plan_update` over the whole: several templates, no refusal

[worker, reviewer]
- wiki/pages/server/local-server.md   # where routes live in crates/server and how they call the blocking core

[tester]
- wiki/pages/server/server-tests.md   # how the contract tests are built and what they check

## Goal
The local server answers what the web UI needs for projects with several templates and drafts: a project's templates
in their order and which of them (or the project's own layer) writes each file, the incoming update of a project with
several templates, and the preview of a project's draft — every resulting file with its content, each line's mark
and its difference to the file on disk. Reading only; the web UI does not write drafts (REQ-009 §2.4, §2a.4, §2a.7).

## Acceptance criteria
```gherkin
Scenario: a project with several templates
  Given a project with templates game-code and nix and an own part in CLAUDE.md
  When the UI asks for the project's status
  Then the answer lists game-code and nix in order, and CLAUDE.md names both and the project's own layer as such

Scenario: its incoming update
  Given newer versions of both templates
  When the UI asks for the project's incoming update
  Then it is planned for both templates together (no refusal for several templates), with the plan identifier

Scenario: a draft's preview
  Given a project with a draft adding nix and an own fragment
  When the UI asks for the draft's preview
  Then the answer lists every resulting file with its content, each line marked by template, the project's own or
    already in the file, its difference to the file on disk, and whether the library moved since the draft

Scenario: no draft, and a project the registry does not know
  When the UI asks for the draft preview of a project with no draft, or of an unregistered folder
  Then it gets the documented refusal, and nothing is written

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and the contract (docs/api/openapi.yaml) and its contract tests cover the new answers
```

## Constraints
- The API contract changes by a minor version (new fields and routes only); existing fields keep their meaning.
- The own layer has its own marker in answers, never a template name; the UI words it.
- Same planning path as the CLI (`preview_draft` / `plan_draft`, `plan_update` over the whole); read-only.
- The server's security rules hold (token, local address, CSP; wiki/pages/server/local-security.md).

## Out of scope
- Writing drafts, applying them or unapplying from the UI; the web UI itself (TSK-163).

## Testing notes
- Contract tests on a temporary project and library: status with several templates and the own layer, incoming
  update of two templates, a draft preview, the two refusals.

## Release notes
- (with TSK-163) The web UI shows a project's templates and its draft's preview.

## Log
- 2026-11-19: written by the Leader. Carries proposed/server-incoming-comment-says-update-refuses.md (TSK-166 review).
- 2026-11-19: references set by the librarian (dab09827); notes: draft-api.md is new; api-contract.md at the word limit. Dispatch after TSK-171 merges.
- 2026-11-19: dispatched to worker (milestone 3; the milestone-2 test runs in parallel on its own branch).
