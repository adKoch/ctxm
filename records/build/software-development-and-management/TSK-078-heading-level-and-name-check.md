---
id: TSK-078
title: "Corrections: description headings nest under their card; every template operation refuses a .git name alike"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-078-heading-level-and-name-check
depends_on: [TSK-074, TSK-077]
scope: [web/src/views/TemplateScreen.svelte, web/src/lib/markdown/**, web/tests/description*.test.ts, web/tests/markdown*.test.ts, crates/server/src/api/template.rs, crates/server/tests/contract/**, tests/e2e/tests/server*.rs, docs/api/openapi.yaml, docs/api/README.md, web/stub/library.ts, wiki/pages/server/**, wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/description.md]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub must answer as the server (invalid-name on template reads); Vitest layout
  - wiki/pages/core/library/editing-descriptions.md   # the description save's name check, which the reads must match
  - wiki/pages/testing/e2e.md   # the e2e server tests the second scenario extends
  - wiki/pages/web-ui/screens/operations.md   # how the template screen calls the operations
  - wiki/pages/development/web-gotchas.md   # web toolchain traps
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-074 reviewer
  - TSK-077 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/markdown.md   # the renderer, its heading handling and safety rules (ADR-018); the heading fix lives here
- wiki/pages/server/api-contract.md   # the name check per operation (TSK-077): the model for the other reads
- wiki/pages/web-ui/description.md   # how the screen shows a description; file previews must stay as before

## Goal
Two loose ends of 0.3 are tied: on the template screen a description's own headings sit one level under the card's
"Description" heading, so the heading outline reads right for screen readers (proposed `description-heading-level`);
and reading or previewing a template whose name has a `.git` segment answers `400 invalid-name`, as compose and the
description save already do (proposed `template-name-git-segment-get`).

## Acceptance criteria
```gherkin
Scenario: description headings nest under the card heading
  Given a template whose description has #, ## and ### headings
  When I open it
  Then each description heading is one level below the card's "Description" heading, and a file preview's headings are as before

Scenario: a name the library cannot store is invalid on every template operation
  Given a template name with a `.git` segment, such as a/.git or .GIT/x
  When the page reads, previews, composes or describes it
  Then each answers 400 invalid-name, and nothing is written

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including check-api, and the stub answers as the server does
```

## Constraints
- Wiki: server/api-contract.md is at 600 words: add to it only by trimming or splitting it, keeping it under the limit.
- The renderer's safety rules (ADR-018) unchanged. Fragment paths keep `check_relative` (`getFragment`).
- Behaviour unchanged otherwise.

## Out of scope
- Compose (TSK-073).

## Testing notes
- Vitest on the stub (heading levels); the contract tests and the e2e server tests.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-01: written by the Leader from proposed `description-heading-level` (TSK-074 reviewer) and
  `template-name-git-segment-get` (TSK-077 reviewer). Correction, standing approval. Milestone 2, wave 4, in parallel
  with TSK-073 (code scopes do not overlap: TSK-073 owns ComposeScreen and lib/compose). Librarian references before
  dispatch.
- 2026-11-01: librarian batch c4ad3eb set `wiki:` and Must read. Flag: api-contract.md at 600 words (Leader: a Constraints line). Dispatched to worker (worktree), milestone 2 wave 4.
