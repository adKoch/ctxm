---
id: TSK-077
title: "Docs and stub: the API README lists three writes; the stub serves Markdown samples; one word for a bad name"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-077-api-docs-and-stub-samples
depends_on: [TSK-071, TSK-072]
scope: [docs/api/README.md, docs/api/openapi.yaml, crates/server/src/api/description.rs, crates/server/tests/contract/description_writes.rs, tests/e2e/tests/server_description.rs, crates/server/src/state.rs, web/stub/library.ts, web/stub/examples.ts, docs/web-ui.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/server/**]
wiki:
  - wiki/pages/web-ui/contract.md   # how the UI meets the contract
  - wiki/pages/server/local-server.md   # AppState and what the server holds
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps
  - wiki/pages/web-ui/checks/browser-check.md   # checking Preview on the dev server
  - wiki/pages/core/library/following-and-copying.md   # the follow flag per source
  - wiki/pages/core/library/editing-descriptions.md   # the description save
rounds: { review: 2/3, defect: 0/3 }
found_by:
  - TSK-071 worker
  - TSK-072 worker
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/checks/stub-and-tests.md   # closest model: the stub, its samples (MARKDOWN_FILE, HOSTILE_MARKDOWN) and tests
- wiki/pages/server/api-contract.md   # the contract and its operations (TSK-072 is changing it)
- wiki/pages/web-ui/markdown.md   # what Preview must show for the samples (TSK-071)

## Goal
The API README and the server's state docs describe the three writes and the per-source follow flag that TSK-072
introduced, not two writes and the old join choice (proposed `api-readme-three-writes`); and the Vite stub serves the
Markdown samples as fragments, so the Markdown preview can be checked on the dev server as TSK-071's testing notes
say (proposed `stub-markdown-fragments`).

## Acceptance criteria
```gherkin
Scenario: the API docs match the contract
  When I read docs/api/README.md and AppState's doc comment
  Then they list compose, resolve and the description save, the follow flag per source, and every error word in openapi.yaml

Scenario: the dev server shows Markdown fragments
  Given the Vite dev server with the stub
  When I open the library's Markdown fragment and its hostile Markdown fragment
  Then they hold the Markdown samples, and Preview shows them as TSK-071 describes

Scenario: a malformed name is refused alike
  Given a malformed template name such as ../x or a/.git
  When the page saves its description
  Then the answer is 400 invalid-name, as compose and getTemplate answer, and nothing is written

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including check-api and the Vitest tests on the stub
```

## Constraints
- Behaviour unchanged except the one refusal word above; the stub keeps matching the contract.

## Out of scope
- Library and core code (TSK-076). The screens.

## Testing notes
- The Vite dev server with the stub; check-api; Vitest.

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from proposed `api-readme-three-writes` (TSK-072 worker) and
  `stub-markdown-fragments` (TSK-071 worker). Correction, standing approval. Milestone 2, wave 3, after TSK-072
  merges. Librarian references before dispatch.
- 2026-10-31: librarian batch 8ffb463 set/rechecked `wiki:` and Must read (no flags).
- 2026-10-31: TSK-072 merged. Folded in the TSK-072 reviewer's suggestion 1 (a malformed name on the description
  save answers 404 template-not-found, compose/getTemplate answer 400 invalid-name): scope adds description.rs,
  openapi.yaml and their tests. Librarian note: server/api-contract.md and local-server.md to recheck for the three
  writes (wiki/pages/server/** in scope); stub-and-tests.md lines 16-18 to update. Dispatched to worker (worktree),
  milestone 2 wave 3.
- 2026-10-31: submission 7d3781f (description save runs `check_storable` first → 400 invalid-name for malformed
  names; README lists three writes and the new error words; AppState docs; stub serves a `markdown` template with
  RULES.md and HOSTILE.md; checks pass). Not yet sent to review (owner paused the session). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — before this task the stub's routes did not serve MARKDOWN_FILE/HOSTILE_MARKDOWN and tests wrapped stub.answer (stubServing) instead; that is the gap closed here
  Wiki: must-read wiki/pages/server/api-contract.md — composeTemplate calls library::compose with sources [{ template, follow }] since 0.2.0; I used it for the README's operations row and bullets
  Wiki: must-read wiki/pages/web-ui/markdown.md — isMarkdownPath picks `.md`, so the stub's new `markdown/*.md` fragments get the Original/Preview switch
  Wiki: also used wiki/pages/server/local-server.md (the three writes hold AppState::writing)
  Wiki: updated wiki/pages/server/api-contract.md, wiki/pages/server/local-server.md, wiki/pages/web-ui/checks/stub-and-tests.md (invalid-name on the description save, the stub's markdown template, the stub's refusal order)
  Wiki: saved ~5 min (stub-and-tests.md, where the samples live and how tests reach them) | cost ~3 min (which name check compose uses: check_storable in core copy/mod.rs; no wiki page says getTemplate uses check_relative and compose check_storable, so I added one line to local-server.md)
- 2026-11-01: owner: "continue". Dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 CHANGES REQUESTED on 7d3781f: 1 blocking (local-server.md:38 says a malformed name is
  never 404, but getTemplate uses `check_relative`, so `a/.git` is 404 there; the line the submission mentions is not
  in the commit); suggestions: stub `isStorableName` misses Zl/Zp; stub-and-tests.md dropped the `stubServing` note;
  note: getTemplate parity needs template.rs (proposed `template-name-git-segment-get`). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — before this change the stub's routes did not serve MARKDOWN_FILE or HOSTILE_MARKDOWN and tests wrapped `stub.answer`; I checked the new `markdown` template closes that gap without changing the other fragments
  Wiki: must-read wiki/pages/server/api-contract.md — since 0.2.0 `composeTemplate` calls `library::compose` with `sources: [{ template, follow }]`; I checked the README's operations row and Compose bullet against it
  Wiki: must-read wiki/pages/web-ui/markdown.md — `isMarkdownPath` picks `.md`, so `markdown/RULES.md` and `markdown/HOSTILE.md` get the Original/Preview switch
  Wiki: also used wiki/pages/server/local-server.md (the three writes hold AppState::writing)
  Wiki: missing which name check each server operation uses (`check_relative` for getTemplate and getFragment, `check_storable` for compose and the description save); noted in /home/adam/projects/context-manager/agents/reviewer/server-template-name-checks.md for the librarian
  Wiki: cost ~4 min (which check getTemplate uses versus compose and the description save; found in crates/core/src/library/paths.rs and crates/server/src/api/template.rs)
  Proposed: records/build/software-development-and-management/proposed/template-name-git-segment-get.md
- 2026-11-01: findings sent back to the worker (review round 1/3).
- 2026-11-01: resubmission 8c67127 (main merged 915588e; local-server.md says which check each operation uses;
  stub refuses Zl/Zp; stubServing note back; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — tests reach the Markdown samples through stubServing; that note is now back on the page
  Wiki: must-read wiki/pages/server/api-contract.md — composeTemplate calls library::compose with sources [{ template, follow }] since 0.2.0
  Wiki: must-read wiki/pages/web-ui/markdown.md — isMarkdownPath picks `.md`, so the stub's `markdown/*.md` fragments get Preview
  Wiki: updated wiki/pages/server/local-server.md (which name check each operation uses), wiki/pages/web-ui/checks/stub-and-tests.md (stubServing)
  Wiki: cost ~2 min (the full list of characters in core is_hidden in paths.rs, to compare with the stub's class)
- 2026-11-01: dispatched to reviewer, review round 2.
- 2026-11-01: review round 2 PASS on 8c67127 (all round-1 findings resolved; getTemplate's 404 for `a/.git` left to
  proposed `template-name-git-segment-get`). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — tests reach the Markdown samples through `stubServing`, and the stub's `markdown` template now serves them too; I checked that the restored line matches web/tests/markdown-preview.test.ts:17
  Wiki: must-read wiki/pages/server/api-contract.md — composeTemplate calls `library::compose` with `sources: [{ template, follow }]` since 0.2.0; still true after the merge
  Wiki: must-read wiki/pages/web-ui/markdown.md — `isMarkdownPath` picks `.md`, so the stub's `markdown/*.md` fragments get Preview
  Wiki: also used wiki/pages/server/local-server.md (the name-check line, against template.rs and description.rs)
  Wiki: saved ~3 min (/home/adam/projects/context-manager/agents/reviewer/server-template-name-checks.md, my round-1 note on which check each operation uses)
  Proposed: records/build/software-development-and-management/proposed/template-name-git-segment-get.md (filed in round 1; unchanged)
- 2026-11-01: merged into main.
