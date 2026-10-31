---
id: TSK-054
title: "Web UI: every screen has its own address"
status: working
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-054-screen-addresses
depends_on: []
scope: [web/src/lib/navigation.ts, web/src/lib/session.ts, web/src/App.svelte, web/src/lib/routes*.ts, web/tests/navigation*.test.ts, web/tests/session.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/README.md   # token and CSP rules the addresses must keep
  - wiki/pages/web-ui/testing.md   # the stub and its hostile names, for the tests
  - wiki/pages/web-ui/browser-check.md   # checking reload and CSP in a real browser
  - wiki/pages/server/local-security.md   # why the token never stays in an address
  - wiki/pages/development/web-toolchain.md   # vitest and dev-server commands
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/structure.md   # the trail-of-screens navigation this task replaces (closest model)
- wiki/pages/web-ui/README.md   # token handling and CSP the change must keep

[worker, reviewer]
- wiki/pages/web-ui/testing.md   # the contract stub with hostile names, used by the tests

## Goal
Each screen of the web UI has its own address, so the browser's back and forward buttons, reload and bookmarks keep
you where you were (REQ-002 §2.1), while the start token never appears in an address (REQ-002 §3).

## Acceptance criteria
```gherkin
Scenario: back and forward move between screens
  Given the UI opened from the address ctxm serve printed
  When I open Projects, then a project, then its local diff, and press the browser's Back twice and Forward once
  Then I see the project, then Projects, then the project again

Scenario: reload keeps the screen
  Given I am on a template, a project, a local diff, incoming changes or a conflict of the same server
  When I reload the page
  Then the same screen shows again

Scenario: names that are hard to put in an address
  Given a template or project whose name holds spaces, slashes, non-ASCII, RLO/ZWSP characters or markup
  When I open it, copy the address and open that address in the same tab
  Then the same template or project shows, its name still shown escaped and marked as in 0.1

Scenario: the token stays out of addresses
  Given the UI opened from the address with #token=
  When I move between screens and look at the address bar and the history entries
  Then no address holds the token

Scenario: an address that names nothing
  Given an address for a screen that does not exist or a template or project that is gone
  When I open it
  Then the UI says what was not found and offers the way to Library or Projects, with nothing written
```

## Constraints
- REQ-002 §3 holds: CSP unchanged, no new runtime dependency, the server (`crates/server`) unchanged.
- The UI's "Back" button may go; every screen of 0.1 stays reachable.
- The token handling of 0.1 stays as safe as it is (read once, removed from the address).

## Out of scope
- The look, sidebar and breadcrumb (TSK-055, TSK-057). Filter and shortcuts (TSK-060).

## Testing notes
- Vitest on the API stub; the Vite dev server with the stub (`docs/web-ui.md`); `ctxm serve` with a real project.
- Watch the address bar and `history.length` while moving and reloading.

## Release notes
- Every web UI screen has its own address: back, forward, reload and bookmarks work.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 1.
- 2026-10-31: librarian batch 99ed939 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 1 wave 1.
