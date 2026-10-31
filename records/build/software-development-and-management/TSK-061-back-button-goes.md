---
id: TSK-061
title: "Web UI: the UI's own Back button goes; no 0.1 shell styles left; one name-wrapping rule"
status: submitted
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-061-back-button-goes
depends_on: [TSK-057, TSK-058, TSK-059, TSK-060]
scope: [web/src/App.svelte, web/src/lib/shell/**, web/src/app.css, web/src/views/*.svelte, web/tests/browse.test.ts, web/tests/projects.test.ts, web/tests/resolve-refused.test.ts, web/tests/navigation*.test.ts, web/tests/shell*.test.ts, web/tests/helpers.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # tests helpers (click, button) and history.back()/settle() for tests that used the Back button
  - wiki/pages/web-ui/checks/browser-check.md   # moving with the browser buttons at 1280 and 400 px
  - wiki/pages/web-ui/checks/browser-drivers.md   # Chrome driver recipes for the width check
  - wiki/pages/web-ui/contract.md   # screens of 0.1 that must stay reachable
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-057 worker
  - TSK-058 reviewer
approved_by: adam koc (chat, 2026-10-31 — REQ-002 §2.1 as chosen: "… the 'Back' button goes"; v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/shell.md   # the frame TSK-057 built (closest model): files, Back button line, history-state gotcha, test helpers
- wiki/pages/web-ui/screens/look.md   # the stylesheet and tokens: what app.css may keep, desktop and 400 px checks

[worker, reviewer]
- wiki/pages/web-ui/screens/addresses.md   # history state keeps a depth "for the Back button": say what stays true once it goes

## Goal
The web UI has no "Back" button of its own: the browser's back button, the sidebar and the breadcrumb are the ways
back, as the owner chose in REQ-002 §2.1. The stylesheet keeps no rules of the 0.1 header and no page-wide `nav`
rule (proposed `stale-shell-header-css`, TSK-057 worker), and the rule that makes shown names wrap is set in one
place, not once per screen (proposed `name-wrapping-rule-repeated`, TSK-058 reviewer).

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

Scenario: one place says how names wrap
  Given the web UI's styles
  When I look for the rule that makes a shown name wrap on a screen
  Then it is set once, and every screen looks as before at 1280 and 400 px, light and dark
```

## Constraints
- Behaviour unchanged for the name wrapping: the preview table still keeps `pre` for its cells.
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
