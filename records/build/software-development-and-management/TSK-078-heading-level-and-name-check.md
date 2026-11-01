---
id: TSK-078
title: "Corrections: description headings nest under their card; every template operation refuses a .git name alike"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-078-heading-level-and-name-check
depends_on: [TSK-074, TSK-077]
scope: [web/src/views/TemplateScreen.svelte, web/src/lib/markdown/**, web/tests/description*.test.ts, web/tests/markdown*.test.ts, crates/server/src/api/template.rs, crates/server/src/api/library.rs, web/stub/contract.ts, crates/server/tests/contract/**, tests/e2e/tests/server*.rs, docs/api/openapi.yaml, docs/api/README.md, web/stub/library.ts, wiki/pages/server/**, wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/description.md, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub must answer as the server (invalid-name on template reads); Vitest layout
  - wiki/pages/core/library/editing-descriptions.md   # the description save's name check, which the reads must match
  - wiki/pages/testing/e2e.md   # the e2e server tests the second scenario extends
  - wiki/pages/web-ui/screens/operations.md   # how the template screen calls the operations
  - wiki/pages/development/web-gotchas.md   # web toolchain traps
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-11-01: worker Exception (input-required) on c8f7584 (headings done via a Svelte context; getTemplate uses
  `check_storable`): previewTemplate is in `api/library.rs` (through core `flatten`) and the stub's read refusals are
  built in `web/stub/contract.ts`, both outside scope. Leader: option A — both files added to scope (TSK-073 touches
  neither). The stub's read check covers the `.git` rule only (the stub's hostile RLO/ZWSP template names stay
  readable, as the existing tests use them). "Composes it" means the composed name, not its sources. Headings stay
  on the context approach (option C not taken). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — the h2-title rule (`#` is an h3, class md-h1) lives in sanitize.ts's headingCopy; that is where I made the level configurable
  Wiki: must-read wiki/pages/server/api-contract.md — since TSK-077 the description save's malformed name (`a/.git`) is `invalid-name`, checked first; the model for the reads
  Wiki: must-read wiki/pages/web-ui/description.md — TemplateScreen shows the description in a card through MarkdownView; file previews use MarkdownFile on the fragment screen
  Wiki: updated wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/description.md
  Wiki: cost ~5 min (finding where previewTemplate is routed and checked: not covered on api-contract.md or local-server.md)
- 2026-11-01: submission c489201 on c8f7584 (headings via a Svelte context, description `#` → h4; getTemplate and
  previewTemplate check names with `check_storable` → 400 invalid-name; stub reads refuse `.git` names only;
  openapi/README/wiki updated; checks pass; stub library.ts about 252 lines). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — `#` became h3 (class md-h1) below the screen's h2 title in sanitize's headingCopy; I made that level configurable there
  Wiki: must-read wiki/pages/server/api-contract.md — since TSK-077 the description save answers `invalid-name` first for a malformed name (`a/.git`); the model I followed for the reads
  Wiki: must-read wiki/pages/web-ui/description.md — TemplateScreen shows the description in a card through MarkdownView; file previews use MarkdownFile on the fragment screen
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: updated wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/description.md, wiki/pages/server/api-contract.md, wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: missing where previewTemplate is routed and how it checks a name (no page says it goes through `library::flatten` in `api/library.rs`)
  Wiki: cost ~5 min (finding the previewTemplate route and its name check)
  Proposed: records/build/software-development-and-management/proposed/server-template-name-check-twice.md
- 2026-11-01: dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 CHANGES REQUESTED on c489201: 1 blocking (stub-and-tests.md edited outside scope; the
  edit is right and needed because the stub's reads changed). Leader: the page is added to the scope (no worker
  change needed); sent back to the reviewer to confirm, round 2. Non-blocking: description.md:19 long line;
  api-contract.md trims dropped "invalid-name first" order and the contract-first note, stub-and-tests.md dropped
  "name them apart" (→ next librarian batch); stub library.ts 252 lines (proposed `stub-library-file-size`).
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — headings moved down two levels (`#` = h3, class md-h1) below the screen's h2; the change makes `top` configurable and keeps the class at the written level
  Wiki: must-read wiki/pages/server/api-contract.md — a malformed name (`../x`, `a/.git`) is `invalid-name` on the description save since TSK-077; the model the reads now follow
  Wiki: must-read wiki/pages/web-ui/description.md — TemplateScreen shows the description in a card via MarkdownView; file previews (MarkdownFile on the fragment screen) must stay h3
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md, wiki/guidelines.md (600-word limit), .claude/rules/clean-code.md (rules 11, 16, 17, Exceptions)
  Wiki: missing where previewTemplate is routed and which name check each server operation uses (my note in agents/reviewer/server-template-name-checks.md, updated now)
  Wiki: saved ~5 min (agents/reviewer/server-template-name-checks.md, from the TSK-077 review)
  Proposed: records/build/software-development-and-management/proposed/stub-library-file-size.md
- 2026-11-01: review round 2 PASS on c489201 (scope settled; round-1 non-blocking items stay for the librarian).
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — headings moved down two levels (`#` = h3, class md-h1) below the screen's h2; the change makes `top` configurable and keeps the class at the written level
  Wiki: must-read wiki/pages/server/api-contract.md — a malformed name (`../x`, `a/.git`) is `invalid-name` on the description save since TSK-077; the model the reads now follow
  Wiki: must-read wiki/pages/web-ui/description.md — TemplateScreen shows the description in a card via MarkdownView; file previews (MarkdownFile on the fragment screen) must stay h3
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md, wiki/guidelines.md (600-word limit), .claude/rules/clean-code.md (rules 11, 16, 17, Exceptions)
  Wiki: missing where previewTemplate is routed and which name check each server operation uses (written up in /home/adam/projects/context-manager/agents/reviewer/server-template-name-checks.md)
  Wiki: saved ~5 min (agents/reviewer/server-template-name-checks.md, from the TSK-077 review)
  Proposed: records/build/software-development-and-management/proposed/stub-library-file-size.md
- 2026-11-01: merged into main.
