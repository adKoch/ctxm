---
id: TSK-057
title: "Web UI: sidebar and breadcrumb"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-057-app-shell
depends_on: [TSK-054, TSK-055]
scope: [web/src/App.svelte, web/src/lib/shell/**, web/tests/shell*.test.ts, web/tests/helpers.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and its hostile project and template names
  - wiki/pages/web-ui/checks/browser-check.md   # narrow-window and CSP checks in a real browser
  - wiki/pages/web-ui/checks/browser-drivers.md   # the tester's Chrome scripts and what they taught
  - wiki/pages/development/web-toolchain.md   # vitest and dev-server commands
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/structure.md   # screens, App.svelte and conventions (tokens, no literal colours)
- wiki/pages/web-ui/screens/look.md   # tokens, themes and the building blocks the frame is made of
- wiki/pages/web-ui/screens/addresses.md   # the addresses and history the sidebar and breadcrumb link to
- wiki/pages/web-ui/contract.md   # escaped and marked names, CSP

- New wiki content goes in: wiki/pages/web-ui/screens/shell.md (new, with one row in screens/README.md); structure.md gets only a table row.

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
- 2026-10-31: librarian recheck and web-ui restructure 7bd658a updated `wiki:` and Must read and named where new
  content goes. Dispatched to worker (worktree), milestone 1 wave 2.
- 2026-10-31: submission 1e3d9cb (lib/shell/ Frame, Sidebar, Breadcrumb, CrumbText, ScreenLink, trail.ts; links
  `<a href="#/…">`; `view` as $state.raw after a DataCloneError found in Chrome; UI Back button kept next to the
  breadcrumb because tests outside scope click it; check.sh ok; Chrome at 1280 and 400 px). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — structure.md gets only a table row; colours come from tokens and no component sets a literal colour (the shell uses var(--…) only)
  Wiki: must-read wiki/pages/web-ui/screens/look.md — the only h1 is the shell's app name and each screen's title is its h2; Button is the building block used for Back
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — addressOf gives each screen's `#/…` address, used as the links' href; a Label's shown is never taken from an address
  Wiki: must-read wiki/pages/web-ui/contract.md — show a Label's `shown` only, as text, never raw; no inline style (CSP)
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/development/web-toolchain.md, docs/web-ui.md (dev server)
  Wiki: created wiki/pages/web-ui/screens/shell.md
  Wiki: updated wiki/pages/web-ui/screens/README.md (row; "room for two more"), wiki/pages/web-ui/screens/structure.md (table row), wiki/pages/web-ui/checks/stub-and-tests.md (click finds buttons or links)
  Wiki: saved ~10 min (checks/browser-check.md: the CDP driver without npm) | cost ~10 min (why a link did nothing in Chrome but worked in happy-dom: pushState cannot clone a $state proxy, now in shell.md)
  Proposed: records/build/software-development-and-management/proposed/stale-shell-header-css.md
- 2026-10-31: dispatched to reviewer, review round 1. Open for the Leader: REQ-002 §2.1 (owner's choice) says the
  "Back" button goes; still on screen after TSK-054 and TSK-057 (tests outside both scopes click it).
- 2026-10-31: review round 1 PASS on 1e3d9cb. Non-blocking: (1) Back button stays, REQ-002 §2.1 says it goes →
  TSK-061 (wave 5); (2) trail.ts `lastPart` splits only on `/` (a Windows path shows whole, still wraps); (3) stale
  app.css shell rules → proposed correction, folded into TSK-061. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — a component sets no literal colour; checked that the shell's styles use `var(--…)` only, and that structure.md got only the one table row
  Wiki: must-read wiki/pages/web-ui/screens/look.md — the only h1 is the shell's app name; each screen's title is its h2 (the Sidebar's h1, App's no-token h1)
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — a Label's `shown` is never taken from an address; confirmed that missing and looking-up crumbs show only fixed words
  Wiki: must-read wiki/pages/web-ui/contract.md — display a Label's `shown` only, as text, never `raw`; checked CrumbText and the project crumb's `title`
  Wiki: read records/build/software-development-and-management/proposed/README.md, wiki/pages/web-ui/checks/stub-and-tests.md (diff), wiki/pages/web-ui/screens/shell.md (new)
  Wiki: also used records/discover/business-analysis/REQ-002-web-ui-navigation-and-look.md (Back button wording), TSK-054 constraints
  Wiki: saved ~5 min (screens/addresses.md: history entries and the rule that names never come from an address)
- 2026-10-31: merged into main.
