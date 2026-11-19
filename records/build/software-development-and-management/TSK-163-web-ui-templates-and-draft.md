---
id: TSK-163
title: "Web UI: a project's templates and own layer, and a draft screen with marked lines"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 3
branch: task/TSK-163-web-draft
depends_on: [TSK-162]
scope: [web/src/views/ProjectScreen.svelte, web/src/views/DraftScreen.svelte, web/src/views/IncomingScreen.svelte, web/src/lib/draft/**, web/src/lib/routes.ts, web/src/lib/api/client.ts, web/src/lib/api/project-types.ts, web/src/lib/api/draft-types.ts, web/src/lib/CodeMarks.svelte, web/src/lib/CodeView.svelte, web/src/App.svelte, web/tests/project*.test.ts, web/tests/draft*.test.ts, web/tests/helpers.ts, web/tests/navigation-routes.test.ts, docs/web-ui.md, wiki/pages/web-ui/screens/**, wiki/pages/web-ui/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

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
