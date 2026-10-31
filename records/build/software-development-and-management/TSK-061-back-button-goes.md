---
id: TSK-061
title: "Web UI: the UI's own Back button goes; no 0.1 shell styles left"
status: working
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-061-back-button-goes
depends_on: [TSK-057, TSK-058, TSK-059, TSK-060]
scope: [web/src/App.svelte, web/src/lib/shell/**, web/src/app.css, web/tests/browse.test.ts, web/tests/projects.test.ts, web/tests/resolve-refused.test.ts, web/tests/navigation*.test.ts, web/tests/shell*.test.ts, web/tests/helpers.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # tests helpers (click, button) and history.back()/settle() for tests that used the Back button
  - wiki/pages/web-ui/checks/browser-check.md   # moving with the browser buttons at 1280 and 400 px
  - wiki/pages/web-ui/checks/browser-drivers.md   # Chrome driver recipes for the width check
  - wiki/pages/web-ui/contract.md   # screens of 0.1 that must stay reachable
  - wiki/pages/web-ui/screens/shortcuts.md   # TSK-060 page (once merged): keys that must still work with the Back button gone
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-057 worker
approved_by: adam koc (chat, 2026-10-31 — REQ-002 §2.1 as chosen: "… the 'Back' button goes"; v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/shell.md   # the frame TSK-057 built (closest model): files, Back button line, history-state gotcha, test helpers
- wiki/pages/web-ui/screens/look.md   # the stylesheet and tokens: what app.css may keep, desktop and 400 px checks

[worker, reviewer]
- wiki/pages/web-ui/screens/addresses.md   # history state keeps a depth "for the Back button": say what stays true once it goes

- New wiki content goes in place: shell.md (its line "The UI.s Back button stays", the Back mentions in the intro and Tab order), addresses.md (the depth "for the Back button"), look.md (the `app.css` row, once the 0.1 header rules are gone), stub-and-tests.md (test helpers). TSK-062 edits other lines of look.md (component-colours row) and screens-0-2*.md: touch only your own lines.

## Goal
The web UI has no "Back" button of its own: the browser's back button, the sidebar and the breadcrumb are the ways
back, as the owner chose in REQ-002 §2.1. The stylesheet keeps no rules of the 0.1 header and no page-wide `nav`
rule (proposed `stale-shell-header-css`, TSK-057 worker).

## Acceptance criteria
```gherkin
Scenario: no Back button of the UI's own
  Given any screen of the UI
  When I look at the frame and the screen
  Then there is no "Back" button of the UI's own, and the browser's back button still returns to the screen before

Scenario: every screen of 0.1 stays reachable
  Given the UI opened from the address ctxm serve printed
  When I go to each screen of 0.1 and back again using only the sidebar, the breadcrumb and the browser's buttons
  Then each screen opens and I can get back to where I came from

Scenario: no stray shell rules
  Given the web UI's stylesheet
  When I look for rules of the 0.1 header and a page-wide nav rule
  Then there are none, and every screen looks as before at desktop and 400 px widths
```

## Constraints
- REQ-002 §3. The tests that used the Back button keep testing what they tested, by the browser's back or the
  breadcrumb.

## Out of scope
- Any other change to the frame's look or the screens.

## Testing notes
- Vitest on the stub; the Vite dev server at desktop and 400 px widths, moving with the browser's buttons only.

## Release notes
- The web UI's own Back button is gone; use the browser's back button, the sidebar or the breadcrumb.

## Log
- 2026-10-31: written by the Leader. TSK-054 allowed the Back button to stay ("may go") and TSK-057 kept it next to
  the breadcrumb because tests outside its scope click it; REQ-002 §2.1 (owner's choice) says it goes. Folds in the
  proposed correction `stale-shell-header-css` (TSK-057 worker), which touches the same frame. Wave 5, after
  TSK-060 (shares App.svelte and lib/shell/). Librarian references before dispatch.
- 2026-10-31: librarian batch aa4d392 set `wiki:` and Must read (no flags; recheck shell.md against main at dispatch). Waits for TSK-060.
- 2026-10-31: folds in the proposed correction `name-wrapping-rule-repeated` (TSK-058 reviewer): scope + views/*.svelte,
  scenario 4. Librarian to recheck references at dispatch.
- 2026-10-31: the name-wrapping correction moved out again to TSK-062 (style clean-ups), with the TSK-059 worker's
  `redundant-component-colours` and the TSK-059 reviewer's repeated long-title rule, so each task fits one session
  and the two code scopes do not overlap (app.css stays here; views and lib/ui go to TSK-062). Scope and scenario 4
  reverted.
- 2026-10-31: librarian batch 3c5ca84 set/rechecked `wiki:` and Must read (no flags; each item names its own wiki lines). Waits for TSK-060.
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 5.
