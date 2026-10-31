---
id: TSK-060
title: "Web UI: filter and keyboard shortcuts"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-060-find-quickly
depends_on: [TSK-058, TSK-059]
scope: [web/src/views/LibraryScreen.svelte, web/src/views/ProjectsScreen.svelte, web/src/lib/shell/**, web/src/lib/shortcuts*.ts, web/src/App.svelte, web/tests/find*.test.ts, web/tests/shortcuts*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/contract.md   # text rules: what is shown is what is matched
  - wiki/pages/web-ui/screens/screens-0-2.md   # LibraryScreen as restyled (TSK-058): where a filter box goes, wrapping names
  - wiki/pages/web-ui/screens/screens-0-2-projects.md   # ProjectsScreen cards as restyled (TSK-059)
  - wiki/pages/web-ui/screens/shell.md   # the sidebar the shortcuts mirror; App.svelte and lib/shell/ are shared scope
  - wiki/pages/web-ui/editor/merge-view.md   # the editor where shortcuts must not fire
  - wiki/pages/web-ui/screens/look.md   # styling the filter field and the shortcut list
  - wiki/pages/web-ui/checks/browser-check.md   # checking keys in a real browser
  - wiki/pages/development/web-toolchain.md   # vitest and dev-server commands
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/structure.md   # shell, screens and conventions (after TSK-057)
- wiki/pages/web-ui/screens/addresses.md   # the addresses a shortcut opens
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub's hostile names (RLO, ZWSP, NBSP, markup)

- New wiki content goes in: wiki/pages/web-ui/screens/shortcuts.md (new, with one row in screens/README.md). It is a sibling page, room
  for it is noted in screens/README.md (screens/ has 8 files, limit 10). Edit screens-0-2*.md only for a changed gotcha, and
  shell.md only for a sidebar line; TSK-061 and TSK-062 also edit web-ui pages, so keep your edits to those lines.

## Goal
Templates and projects are found quickly: a filter box on Library and Projects, and keyboard shortcuts to reach each
sidebar page and the filter, with their list one key away (REQ-002 §2.3).

## Acceptance criteria
```gherkin
Scenario: filter as I type
  Given a library with many templates, or many projects
  When I type part of a name in the filter box
  Then the list narrows as I type, and clearing the box shows all again

Scenario: nothing matches
  Given a filter that matches nothing
  When I look at the list
  Then it says nothing matches and how to clear the filter

Scenario: shortcuts reach the pages
  Given any screen with no text field or editor focused
  When I press the shortcut for Library, Projects, Compose or the filter
  Then that page opens or the filter is focused, and one key shows the list of shortcuts

Scenario: shortcuts never fire while typing
  Given the focus in the filter box, a compose field or the merge view editor
  When I type the shortcut keys
  Then they are typed as text and nothing else happens

Scenario: hostile names in the filter
  Given the stub's names with RLO, ZWSP, NBSP and markup
  When I filter by part of such a name
  Then matching follows what is shown, and names stay escaped and marked
```

## Constraints
- REQ-002 §3. Shortcuts do not take over the browser's own keys.

## Out of scope
- Search inside file content; an overview start page (not chosen in REQ-002).

## Testing notes
- Vitest on the stub; the Vite dev server with the keyboard only.

## Release notes
- Filter templates and projects, and keyboard shortcuts in the web UI.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 4.
- 2026-10-31: librarian recheck and web-ui restructure 7bd658a updated `wiki:` and Must read and named where new content goes.
- 2026-10-31: librarian batch 3c5ca84 rechecked references (new content: screens/shortcuts.md). Dispatched to worker (worktree), milestone 1 wave 4.
- 2026-10-31: submission 2c3038f (filter on Library and Projects, keys l/p/c/f/?, list dialog from the sidebar;
  build, lint, test, check-wiki pass; Chrome with real key events at 1280 and 400 px). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — text a user typed is shown back through `typedText` (used for the filter in the no-match message)
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — sections open via `open(screen)` at their own fragment address; the filter is kept out of the address
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — stub hostile names (HOSTILE.rlo/zwsp/markup, HOSTILE_PROJECT) and asserting on `script, [onerror]` rather than `img`
  Wiki: read wiki/pages/web-ui/contract.md, screens/shell.md, screens/screens-0-2.md, screens/look.md, checks/browser-check.md, checks/browser-drivers.md
  Wiki: also used .claude/rules/clean-code.md (200-line file limit; App.svelte is at 199 lines, so the shortcut handling lives in lib/shell)
  Wiki: created wiki/pages/web-ui/screens/shortcuts.md
  Wiki: updated wiki/pages/web-ui/screens/README.md (row, room count), wiki/pages/web-ui/screens/shell.md (Shortcuts.svelte row)
  Wiki: saved ~10 min (checks/browser-check.md: CDP driver without npm) | cost ~5 min (CDP Escape key needs rawKeyDown and an empty unmodifiedText; now in shortcuts.md)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 2c3038f. Non-blocking: (1) keyed project cards refetch status when the filter
  hides and shows them again (reads only); (2) the filter box shows on an empty, loading or failed list; (3)
  screens/README.md still lists shortcuts.md as a target (librarian). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — text the user typed is shown back through `typedText`; `Shown` renders only `shown`. Used to check NoMatch and the cards.
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — sections open via `open(screen)` at their own address. Checked that Shortcuts.svelte opens sections through `SECTIONS` and `open`, and that the filter stays out of the address.
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — assert markup with `script, [onerror]`, not `img`; hostile stub names. Used to check find.test.ts.
  Wiki: read wiki/pages/web-ui/screens/shortcuts.md (new), screens/shell.md, screens/README.md, contract.md (grep)
  Wiki: saved ~5 min (stub-and-tests.md: knowing the assertion convention and the hostile names up front)
- 2026-10-31: merged into main.
