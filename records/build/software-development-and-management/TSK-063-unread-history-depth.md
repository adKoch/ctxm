---
id: TSK-063
title: "Web UI: history entries keep only what the UI uses"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-063-unread-history-depth
depends_on: [TSK-061]
scope: [web/src/lib/routes-history.ts, web/src/App.svelte, web/tests/navigation*.test.ts, wiki/pages/web-ui/screens/addresses.md]
wiki:
  - wiki/pages/web-ui/screens/structure.md   # how navigation.ts, open/replace and the history trail fit the frame
  - wiki/pages/web-ui/checks/stub-and-tests.md   # mountApp/reloadApp, history and popstate in happy-dom, for the navigation tests
  - wiki/pages/web-ui/screens/shell.md   # a history entry must be plain data (structuredClone check)
  - wiki/pages/web-ui/README.md   # the web UI rules
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-061 worker
  - TSK-061 reviewer
approved_by: standing approval (corrections)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/web-ui/screens/addresses.md   # the page in scope: describes what an entry keeps (depth) and the TSK-061 note; closest model for the change

[worker, reviewer]
- wiki/pages/web-ui/screens/shell.md   # the state is plain data: do not break the structuredClone check

## Goal
Each history entry keeps only what the UI uses, and the code and its comments say why, now that the UI's own Back
button (the only reader of the entry's `depth`) is gone (proposed `unread-history-depth`, TSK-061 worker; TSK-061
review suggestion 2). Back, forward and reload behave as before.

## Acceptance criteria
```gherkin
Scenario: an entry keeps only what the UI uses
  Given the web UI's history entries
  When I read what an entry keeps and why
  Then nothing is kept for a Back button the UI no longer has, and back, forward and reload show the same screens

Scenario: the navigation checks still hold
  When scripts/check.sh runs
  Then every step passes, and the navigation tests of TSK-054 and TSK-061 still pass
```

## Constraints
- Behaviour unchanged: addresses, what back, forward and reload show, and the token handling. REQ-002 §3.

## Out of scope
- Any change to addresses, the frame or the screens.

## Testing notes
- Vitest on the stub; the Vite dev server, moving with the browser's buttons and reloading.

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from the proposed correction `unread-history-depth` (TSK-061 worker) and TSK-061
  review suggestion 2. Correction, behaviour unchanged, standing approval. Wave 6; its code scope does not overlap
  TSK-062's, so it may run while TSK-062 is in review. Librarian references before dispatch.
- 2026-10-31: librarian batch 641e1d4 set `wiki:` and Must read (no flags; wiki changes in screens/addresses.md only). Dispatched to worker (worktree), milestone 1 wave 6.
- 2026-10-31: submission c2a69b9 (Entry is `{ screen }`; App.svelte drops the depth; old `{screen, depth}` states
  still read; new navigation test; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — an entry kept its screen plus a depth that nothing has read since TSK-061, and a state is used only when its screen's address is the current address.
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — a history entry must be plain data (pushState structured-clones it, and happy-dom doesn't, so shell.test.ts checks structuredClone).
  Wiki: updated wiki/pages/web-ui/screens/addresses.md — the routes-history.ts bullet now says an entry keeps only its screen and that old entries with a depth are still read. In the "Not found"/failed-lookup bullet the depth guess is gone and the server-error-on-reload part stays. `reviewed:` was already 2026-10-31, so it is unchanged.
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md (mountApp/reloadApp, `calls`)
  Wiki: saved ~5 min (addresses.md) | cost ~3 min (how to run one Vitest file: `nix develop .. --command npx vitest run <file>` from web/, because the host has no npx)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on c2a69b9, no findings. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — a state is used only when its screen's address is the current address; before this change it said the depth was kept but read by nothing since TSK-061, and that is what this change removes.
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — a history entry must be plain data (pushState copies it with structuredClone, happy-dom doesn't, so shell.test.ts checks structuredClone).
  Wiki: read .claude/rules/clean-code.md (§14 comments say why), wiki/guidelines.md
  Wiki: saved ~5 min (addresses.md)
- 2026-10-31: merged into main.
