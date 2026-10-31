---
id: TSK-055
title: "Web UI: a consistent look in light and dark"
status: working
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-055-look-and-theme
depends_on: []
scope: [web/src/app.css, web/src/lib/ui/**, web/tests/ui*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/browser-check.md   # CSP violations in a real browser
  - wiki/pages/web-ui/testing.md   # running the UI tests on the stub
  - wiki/pages/server/local-security.md   # the CSP the look must pass
  - wiki/pages/development/web-toolchain.md   # build and CSP check commands
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/structure.md   # web/ layout and conventions the new ui/ files join
- wiki/pages/web-ui/README.md   # CSP rules: nonce, no inline style, no transitions

## Goal
The web UI has one consistent look to build the screens on: spacing, a type scale, colours, buttons, cards and status
badges, in a light and a dark theme that follow the system setting (REQ-002 §2.2).

## Acceptance criteria
```gherkin
Scenario: light and dark follow the system
  Given the system set to light, then to dark
  When I open any screen of the UI
  Then it uses the matching theme, and text, links, buttons and code read well in both (WCAG AA contrast)

Scenario: status badges carry their word
  Given managed files that are conflicted, modified, unchanged, missing and unreadable
  When their states are shown with the new badges
  Then each badge has its own colour and also shows its state's word

Scenario: building blocks for the screens
  Given the building blocks this task adds (buttons, cards, badges, page header)
  When a later task uses them
  Then they need no inline style and pass the build's CSP check

Scenario: the security policy still holds
  Given the UI built with the new look
  When scripts/build.sh runs and the page is opened from ctxm serve
  Then the build's CSP check passes and the browser reports no CSP violation
```

## Constraints
- REQ-002 §3: hand-written CSS, no new runtime dependency, nothing loaded from outside the page (system fonts only),
  no inline style.
- The screens of 0.1 keep working and keep passing their tests; restyling each screen is TSK-058 and TSK-059.

## Out of scope
- Sidebar, breadcrumb (TSK-057); changing the screens' markup (TSK-058, TSK-059); addresses (TSK-054).

## Testing notes
- The Vite dev server with the stub in a browser with light and dark colour schemes; a contrast checker.

## Release notes
- A new look for the web UI with light and dark themes.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 1.
- 2026-10-31: librarian batch 99ed939 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 1 wave 1.
