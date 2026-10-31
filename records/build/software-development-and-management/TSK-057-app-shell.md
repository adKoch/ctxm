---
id: TSK-057
title: "Web UI: sidebar and breadcrumb"
status: submitted
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-057-app-shell
depends_on: [TSK-054, TSK-055]
scope: [web/src/App.svelte, web/src/lib/shell/**, web/tests/shell*.test.ts, web/tests/helpers.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/README.md   # text, token and CSP rules
  - wiki/pages/web-ui/testing.md   # the stub and its hostile project and template names
  - wiki/pages/web-ui/browser-check.md   # narrow-window and CSP checks in a real browser
  - wiki/pages/development/web-toolchain.md   # vitest and dev-server commands
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/structure.md   # screens, App.svelte and conventions (after TSK-054 and TSK-055)
- wiki/pages/web-ui/README.md   # escaped and marked names, CSP

## Goal
Every screen sits in one frame: a sidebar with Library, Projects and Compose that highlights where you are, and a
breadcrumb showing the way to the current screen (REQ-002 §2.1), in the look of TSK-055.

## Acceptance criteria
```gherkin
Scenario: the sidebar shows where I am
  Given any screen of the UI
  When I look at the sidebar
  Then Library, Projects and Compose are there and the one the screen belongs to is highlighted

Scenario: the breadcrumb shows the way
  Given the conflict screen of CLAUDE.md in project /home/me/game
  When I look at the breadcrumb
  Then it reads Projects › game › CLAUDE.md, and each earlier part opens its screen

Scenario: hostile names in the frame
  Given a project or template whose name holds an RLO, a ZWSP or markup
  When it shows in the breadcrumb
  Then it is escaped and marked as on the screens of 0.1, and long names do not break the layout

Scenario: narrow window
  Given a window about 400 px wide
  When I open any screen
  Then the sidebar and breadcrumb stay usable and the page does not scroll sideways

Scenario: keyboard only
  Given the keyboard only
  When I move through the sidebar and breadcrumb
  Then every part can be reached and opened, and the focus is visible
```

## Constraints
- REQ-002 §3. Uses the addresses of TSK-054 and the building blocks of TSK-055.

## Out of scope
- Restyling the screens' own content (TSK-058, TSK-059); filter and shortcuts (TSK-060).

## Testing notes
- Vitest on the stub (its hostile project and template names); the Vite dev server at desktop and 400 px widths.

## Release notes
- A sidebar and a breadcrumb on every web UI screen.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 2.
