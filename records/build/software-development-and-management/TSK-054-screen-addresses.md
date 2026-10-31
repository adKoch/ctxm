---
id: TSK-054
title: "Web UI: every screen has its own address"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-054-screen-addresses
depends_on: []
scope: [web/src/lib/navigation.ts, web/src/lib/session.ts, web/src/App.svelte, web/src/lib/routes*.ts, web/tests/navigation*.test.ts, web/tests/session.test.ts, web/tests/helpers.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/README.md   # token and CSP rules the addresses must keep
  - wiki/pages/web-ui/testing.md   # the stub and its hostile names, for the tests
  - wiki/pages/web-ui/browser-check.md   # checking reload and CSP in a real browser
  - wiki/pages/server/local-security.md   # why the token never stays in an address
  - wiki/pages/development/web-toolchain.md   # vitest and dev-server commands
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-31: worker exception (input-required) on 8684920: 9 existing tests fail because happy-dom keeps the
  address between tests; the fix is in web/tests/helpers.ts (outside scope). Leader decided option 1: helpers.ts
  added to the scope (within REQ-002; no concurrent task touches it; TSK-057 in wave 2 also has it). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the "trail of screens with Back" and `replace`, which this replaces (`replace` now swaps the history entry).
  Wiki: must-read wiki/pages/web-ui/README.md — the token is read from `#token=` once and kept in sessionStorage; Labels show `shown` and send `raw`. So addresses carry raw names only and Labels are looked up again, never taken from the address.
  Wiki: must-read wiki/pages/web-ui/testing.md — the stub's hostile names (RLO, ZWSP, markup, the hostile project) and "name buttons apart". So the "Not found" buttons are "Go to the Library" and "Go to Projects", not "Library" and "Projects".
  Wiki: updated wiki/pages/web-ui/structure.md (new Addresses section), wiki/pages/web-ui/testing.md (history in happy-dom, mountApp/reloadApp), wiki/pages/web-ui/README.md (the token is never in a screen address)
  Wiki: missing — that the server serves the page only at `/` and `/index.html`, which decides fragment over path addresses. I found it in crates/server/src/web_ui.rs and added it to structure.md.
  Wiki: cost ~5 min (finding how the server serves the page, and whether happy-dom fires popstate on history.back)
- 2026-10-31: re-dispatched to the same worker on the same branch with the widened scope.
- 2026-10-31: submission 3e48277 on 8684920 (routes.ts, routes-history.ts, App follows the address and history,
  "Not found" view, helpers mountApp/reloadApp; build, lint, test, check-wiki pass; no real-browser check). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the trail of screens with Back and `replace` (swaps the current screen), which the history replaces; `replace` now swaps the history entry.
  Wiki: must-read wiki/pages/web-ui/README.md — a Label's `shown` is displayed and its `raw` sent back; the token is read once from `#token=`. So addresses carry raw names only, and Labels are looked up again.
  Wiki: must-read wiki/pages/web-ui/testing.md — the stub's hostile names (RLO, ZWSP, markup, hostile project) and "name buttons apart". These shaped the hard-name tests and the "Go to …" button texts.
  Wiki: updated wiki/pages/web-ui/structure.md (Addresses section, new modules in the table)
  Wiki: updated wiki/pages/web-ui/testing.md (history in happy-dom, mountApp/reloadApp)
  Wiki: updated wiki/pages/web-ui/README.md (the token is never in a screen address)
  Wiki: missing — the wiki did not say the server serves the page only at `/` and `/index.html`; found in crates/server/src/web_ui.rs and added to structure.md
  Wiki: cost ~5 min (how the server serves the page; whether happy-dom fires popstate on history.back)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 3e48277. Non-blocking: (1) reload of a kept entry whose template/project was
  removed shows the server error, not "Not found"; (2) depth can be wrong on entries with no state (cosmetic);
  (3) 8684920 is "(work in progress)" and adds two worker notes that 3e48277 deletes; (4) structure.md 596 and
  README.md 595 words, TSK-055 edits both; (5) duplicate `heading()` test helper. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the old trail of screens with Back, where `replace` swaps the current screen. I checked that `replace` now swaps the history entry and that every screen of 0.1 can still be reached through `open`.
  Wiki: must-read wiki/pages/web-ui/README.md — the token is read once from `#token=` and kept in `sessionStorage`, and a Label's `shown` is displayed while its `raw` is sent back. I checked that addresses carry raw names only and that the token is in no address or state.
  Wiki: must-read wiki/pages/web-ui/testing.md — the stub's hostile names, and the rule that buttons get distinct names. I checked that the tests use HOSTILE and HOSTILE_PROJECT and that the "Go to …" texts differ from the nav buttons.
  Wiki: also used wiki/guidelines.md (the 600-word page limit), .claude/rules/clean-code.md
  Wiki: saved ~5 min (wiki/pages/web-ui/structure.md, the new Addresses section explained why addresses use the fragment)
  Wiki: cost ~3 min (whether `location.hash` returns exactly what `encodeURIComponent` wrote; written down in agents/reviewer/web-ui-hash-addresses.md)
  Reviewer note for the librarian: agents/reviewer/web-ui-hash-addresses.md (in the TSK-054 worktree).
- 2026-10-31: trial merge onto main 101f928 (after TSK-055) fails check-wiki: wiki/pages/web-ui/README.md 605 words,
  structure.md 648 (max 600). Merge held until TSK-056 (page splits) merges; then the worker brings main into the
  branch and gets both pages under the limit, and the reviewer checks that merge.
- 2026-10-31: TSK-056 merged (main 7d9447f). Sent back to the worker to bring main in, resolve, and get the web-ui
  pages within the limits; non-blocking findings 1, 2 and 5 passed verbatim as optional.
- 2026-10-31: resubmission 564f5da on merge 1712172 (main 7d9447f merged in without conflicts; Addresses section
  moved to new wiki/pages/web-ui/addresses.md; web-ui/ at 10 items; nit 5 done; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the trail of screens with Back and `replace`, which the history replaces; this round its Addresses section moved out to addresses.md.
  Wiki: must-read wiki/pages/web-ui/README.md — the token is read once from `#token=`; Labels show `shown` and send `raw`. It now lists addresses.md as an item.
  Wiki: must-read wiki/pages/web-ui/testing.md — the stub's hostile names and "name buttons apart", used in the navigation tests.
  Wiki: also used wiki/guidelines.md (at most 600 words per page and 10 items per folder; a folder's README has one line per item)
  Wiki: created wiki/pages/web-ui/addresses.md
  Wiki: updated wiki/pages/web-ui/structure.md, wiki/pages/web-ui/README.md
  Wiki: saved ~5 min (wiki/guidelines.md, the limits section)
- 2026-10-31: dispatched to reviewer, review round 2 (merge and wiki move).
- 2026-10-31: review round 2 PASS on 564f5da (merge 1712172), no findings. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — `open` pushes a history entry and `replace` swaps the current one; checked that it now points to addresses.md for the addresses and that nothing else in it changed.
  Wiki: must-read wiki/pages/web-ui/README.md — the token is read once from `#token=` and screen addresses never hold it; checked that this line now points to addresses.md and that the items table lists every page.
  Wiki: must-read wiki/pages/web-ui/testing.md — happy-dom keeps history for a whole test file, so `mountApp` starts a new tab and `reloadApp` reuses it; checked that moving `heading()` keeps that.
  Wiki: also used wiki/guidelines.md (600 words per page, 10 items per folder)
  Wiki: saved ~3 min (wiki/guidelines.md limits section)
- 2026-10-31: merged into main.
