---
id: TSK-163
title: "Web UI: a project's templates and own layer, and a draft screen with marked lines"
status: completed
requirement: REQ-009
release: 0.7
milestone: 3
branch: task/TSK-163-web-draft
depends_on: [TSK-162]
scope: [web/src/views/ProjectScreen.svelte, web/src/views/DraftScreen.svelte, web/src/views/IncomingScreen.svelte, web/src/lib/draft/**, web/src/lib/routes.ts, web/src/lib/navigation.ts, web/src/lib/routes-history.ts, web/stub/**, web/tests/client.test.ts, web/src/lib/api/client.ts, web/src/lib/api/project-types.ts, web/src/lib/api/draft-types.ts, web/src/lib/CodeMarks.svelte, web/src/lib/CodeView.svelte, web/src/App.svelte, web/src/lib/shell/trail.ts, web/tests/shell.test.ts, web/tests/project*.test.ts, web/tests/draft*.test.ts, web/tests/helpers.ts, web/tests/navigation-routes.test.ts, docs/web-ui.md, wiki/pages/web-ui/screens/**, wiki/pages/web-ui/README.md, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
  - wiki/pages/core/history/ctxm-folder/draft-preview.md   # what a mark, "managed" and "libraryChanged" mean in the core
  - wiki/pages/core/history/plans/attribution.md   # where a line comes from: template, own, already in the file
  - wiki/pages/core/history/plans/dropped-files.md   # which files are no longer managed and why
  - wiki/pages/cli/draft-command/README.md   # the words the CLI uses ("the project's own"), to match in the UI
  - wiki/pages/web-ui/screens/look/README.md   # tokens, badges, both themes; kind never by colour alone
  - wiki/pages/web-ui/screens/look/wrapping.md   # long paths and names at phone width
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub needs a draft route and examples; how tests use it
  - wiki/pages/web-ui/checks/ui-testing.md   # clicking through App in happy-dom, address and history helpers
  - wiki/pages/web-ui/screens/operations.md   # the operations list to extend with getDraftPreview
  - wiki/pages/web-ui/contract.md   # ADR-008: code-running changes marked prominently
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps
  - wiki/pages/glossary/project-terms.md   # draft, own layer, managed
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/draft-api.md   # what the three answers carry (new in TSK-162); tester: read section "Draft preview (`getDraftPreview`...)" and "Status"
- wiki/pages/web-ui/screens/screens-0-2/projects.md   # closest model: the project page and Incoming review, marks and diffs never by colour alone; tester: read the "Diffs" and "Project" bullets

[worker]
- wiki/pages/web-ui/screens/structure.md   # where a screen, its view and lib folder go; conventions
- wiki/pages/web-ui/screens/addresses/README.md   # the new draft screen needs an address in the fragment

[reviewer]
- wiki/pages/web-ui/screens/look/README.md   # theme tokens and contrast the new screen must keep

## Goal
In the web UI the owner sees a project's templates in their order and, for every file, which templates and whether
the project's own layer write it; and, when the project has a draft, a draft screen that shows each resulting file
with every line marked by where it comes from (a template, the project's own, or already in the file), its
difference to the file on disk, which files will no longer be managed, and whether the library moved since the
draft. Reading only (REQ-009 §2.4 "web UI", §2a.7; plan milestone 3).

## Acceptance criteria
```gherkin
Scenario: a project's templates
  Given a project with game-code and nix and an own part in CLAUDE.md
  When the owner opens the project page
  Then both templates are listed in order, and CLAUDE.md shows game-code, nix and "the project's own" in words

Scenario: a draft's files with their marks
  Given the project has a draft adding nix and an own fragment
  When the owner opens the draft screen from the project page
  Then every resulting file is listed, and opening one shows its lines each marked by template, the project's own
    or already in the file, never by colour alone

Scenario: what changes and what is no longer managed
  Given a draft that drops a template whose file the owner edited, and a library that moved since the draft
  When the owner reads the draft screen
  Then each file shows its difference to the file on disk, the edited file is marked as no longer managed, and the
    screen says the library moved

Scenario: no draft, and a project with one template
  Given a project without a draft, and a project with one template and no own layer
  When the owner opens their pages
  Then there is no draft screen link (or it says there is no draft), and the one-template page looks as in 0.6

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/web-ui.md describes the project's templates and the draft screen
```

## Constraints
- Read `templates` and `own` from the status answer; never display the field `template` (kept only for
  compatibility, TSK-162 Log).
- The own layer is named in words ("the project's own"), never shown as `.`.
- Kind is never shown by colour alone; both themes and phone width work (REQ-006 §2a.1 and the UI's look rules).
- The page's CSP is unchanged; no new dependency.

## Out of scope
- Making, editing, applying or dropping a draft from the UI (the CLI does it); unapplying from the UI.

## Testing notes
- Component and screen tests on the stub library: project page with several templates and the own layer, the draft
  screen (marks, diff, no longer managed, library moved), no draft, one template.

## Release notes
- The web UI shows a project's templates and its draft, with each line marked by where it comes from.

## Log
- 2026-11-19: written by the Leader; starts after TSK-162 merges.
- 2026-11-19: references set by the librarian (67636f9c). Leader widened scope on its flags: web/src/lib/navigation.ts, routes-history.ts, web/stub/**, web/tests/client.test.ts, wiki/pages/web-ui/checks/stub-and-tests.md. Dispatch after TSK-162 merges (draft-api.md exists only on its branch).
- 2026-11-19: dispatched to worker (TSK-162 merged 332ad442).
- 2026-11-19: exception (input-required): a new screen kind needs a case in web/src/lib/shell/trail.ts (outside scope); work committed ebb909ed. Leader decision (scoping slip): option 1, web/src/lib/shell/trail.ts and web/tests/shell.test.ts join `scope:`. Sent back to the worker.
  Wiki: must-read wiki/pages/server/draft-api.md — each previewed file has `managed`, `content`, `lineSources` (`template` / `own` / `existing`) and `diff`, and a line's template can be a linked one not in `templates`
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/projects.md — the incoming table's narrow-width layout and its danger bar for code-running rows, reused for the draft's file table
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — a screen loads with `{#await}` on a `$derived` client call, and errors go to `ErrorBox`
  Wiki: must-read wiki/pages/web-ui/screens/addresses/README.md — addresses hold raw names, one segment each, and Labels are looked up again (`screenOf`)
  Wiki: also used wiki/pages/cli/draft-command/README.md (the words "the project's own", "already in the file", "kept as it is; no longer managed"), wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/core/history/ctxm-folder/draft-preview.md
  Wiki: created wiki/pages/web-ui/screens/draft.md
  Wiki: updated wiki/pages/web-ui/screens/README.md, structure.md, operations.md, screens-0-2/projects.md, wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: missing — no page says that adding a screen kind also needs `web/src/lib/shell/trail.ts` (its `covers` is in `shell.md`, not in `addresses/README.md`), so the task's scope left it out
  Wiki: saved ~10 min (cli/draft-command/README.md) | cost ~5 min (whether a new screen kind needs other files beyond routes/navigation/App)
- 2026-11-19: submission 838fb7d9 (on ebb909ed). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/server/draft-api.md — each previewed file has `managed`, `content`, `lineSources` (`template` / `own` / `existing`) and `diff`, and a line's template can be a linked one not in `templates`
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/projects.md — the incoming table's narrow-window layout and its danger bar for rows that run code, reused for the draft's file table
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — a screen loads with `{#await}` on a `$derived` call of the client; errors go to `ErrorBox`
  Wiki: must-read wiki/pages/web-ui/screens/addresses/README.md — addresses hold raw names, one segment each, and Labels are looked up again (`screenOf`)
  Wiki: also used wiki/pages/cli/draft-command/README.md, wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/core/history/ctxm-folder/draft-preview.md
  Wiki: created wiki/pages/web-ui/screens/draft.md (includes: a new screen kind also needs cases in lib/shell/trail.ts)
  Wiki: updated wiki/pages/web-ui/screens/README.md, structure.md, operations.md, screens-0-2/projects.md, wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: saved ~10 min (cli/draft-command/README.md) | cost ~5 min (whether a new screen kind needs files beyond routes/navigation/App)
- 2026-11-19: review round 1 PASS (checked in headless Chrome at 375 px light/dark and 1280 px; non-blocking: no screen test of one file with templates and the own layer; `markedLines` drops a line without a source; a docs sentence now sits under the Draft bullet). Squash-merged 874bbed4 (ebb909ed alone failed lint); scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — components use `var(--...)` tokens only, and a new colour needs both themes plus a contrast-test pair. The change adds no colour: it reuses `--color-warning-border` and `--badge-warning-*`, and its Badge tones carry words, so colour is never the only sign.
  Wiki: must-read wiki/pages/server/draft-api.md — `lineSources` has one entry per content line, and a template line can name a linked template that is not in `templates`. I checked `markedLines` and the stub's `claude-base` line against it.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/projects.md — the incoming table's narrow-window block layout and its danger bar for rows that run code, which DraftFileTable reuses.
  Wiki: also used docs/api/openapi.yaml (addingNix example, Incoming.required), wiki/guidelines.md (folder limit of 10 items, for the screens/README change), wiki/pages/web-ui/screens/draft.md (new page; it matches the code)
  Wiki: missing — how to check phone width and dark mode in a real browser without Playwright. I wrote this down in agents/reviewer/web-look-check-headless-chrome.md for the librarian.
  Wiki: cost ~10 min (driving headless Chrome over CDP for the phone and dark screenshots)
