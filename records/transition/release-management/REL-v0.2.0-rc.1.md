---
release: v0.2.0-rc.1
plan: records/transition/release-management/v0.2-plan.md
requirement: REQ-002
commit: 61601b7
status: accepted
approved_by: adam koc (chat, 2026-10-31 — "0.2.0 is approved")
---

# Release candidate v0.2.0-rc.1 — web UI navigation and look

What it is: the web UI of 0.1 (`ctxm serve`) with real navigation, a consistent look and quick finding (REQ-002).
Every screen has its own address, so the browser's back/forward, reload and bookmarks work. A sidebar (Library,
Projects, Compose) and a breadcrumb sit on every screen. Cards, coloured status badges and proper buttons are used
throughout, and light and dark follow the system. Library and Projects have a filter box, and keyboard shortcuts
are one key away. The page fills the window, and long lines wrap in the file viewer. The CLI is unchanged.

Scope: 14 tasks (TSK-054..067) in two milestones, all merged after review PASS. Milestone 1 (TSK-054..063) passed
its test. Final testing ran twice:
- 5a92806: one minor defect (DEF-003).
- 089ebd4: passed with no defects. That covered the DEF-003 fix (TSK-064), your full-width and wrapping choice
  (TSK-065) and a clean-up (TSK-066).

Results:
- `scripts/check.sh` passes all six steps in about 1 m 20 s (Vitest 234).
- The headless Chrome drivers (`agents/tester/run-r02.sh`, about 1 min) pass at 1900, 1280 and 400 px, light and
  dark, with CSP violations `[]`.
- The 0.1 browser check, `journey.sh` and `scenarios.sh` on the packaged binary still pass.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok`, under 5 min |
| 2 | The release binary | `nix build .#ctxm`, then `result/bin/ctxm --version` | prints `ctxm 0.2.0` |
| 3 | The CLI is unchanged | `tests/e2e/release/journey.sh result/bin/ctxm`, then `tests/e2e/release/scenarios.sh result/bin/ctxm` | each line `ok`, exit 0 |
| 4 | Addresses | `result/bin/ctxm serve` and open the printed URL. Open a template, a project and a file, then use the browser's back and forward, reload, and copy an address into a new tab | the address changes per screen and no longer holds the token. Back/forward/reload keep you on the screen. A copied address opens the same screen while that server runs |
| 5 | Sidebar and breadcrumb | Move around with the sidebar and breadcrumb only | the current page is highlighted. The breadcrumb reads e.g. Projects › game › CLAUDE.md. There is no Back button of the UI's own |
| 6 | Look, light and dark | Switch the system theme. Open a project with modified, unchanged and conflicted files, a local diff and the merge view | cards, badges with their word and colour, and readable diffs in both themes |
| 7 | Find quickly | Type in the filter on Library and on Projects. Press `l`, `p`, `c`, `f` and `?` outside a text field, then type those keys in the filter and an editor | the list narrows as you type. The keys jump to Library/Projects/Compose/filter/shortcut list, and do nothing special while you type |
| 8 | Width (your report "weirdly big margins") | On a wide window, open any screen and then a fragment with long lines | the content fills the window from the sidebar to the right edge. Long lines wrap, one line number per real line |
| 9 | Narrow window | Make the window about 400 px wide | sidebar and breadcrumb visible, no sideways scroll |

## Important decisions and trade-offs
- **Fragment addresses** (`#/…`, TSK-054):
  - The server still serves the page only at `/`, so its routes and security did not change.
  - Names in an address are looked up again from the server, never trusted from the address.
  - The token leaves the address once the page has read it. An address from an earlier server start therefore
    needs that start's new URL, as REQ-002 §3 says.
- **No Back button of the UI's own** (your choice, REQ-002 §2.1). The ways back are the browser, the sidebar and
  the breadcrumb (TSK-061).
- **Hand-written CSS, no new dependency** (REQ-002 §2.2):
  - Colours are tokens in one stylesheet, with light and dark from the system setting.
  - A contrast test checks every colour pair.
  - Each style is set once (TSK-062, TSK-064, TSK-066), for example name wrapping only in `Shown`.
- **Shortcuts are plain keys only** (TSK-060). They never fire in fields or editors, with Ctrl/Alt/Cmd, on key
  repeat or while composing text. `/` stays with the browser. The filter is not part of the address.
- **Full width; only the file viewer wraps** (your choice, REQ-002 §2.4, TSK-065). The merge view and diffs keep
  lines unwrapped, as in 0.1, so their columns line up.
- **The CSP did not change.** The "Applying inline style violates CSP" line Chrome logs during the browser check is
  a deliberate control that proves the policy blocks inline styles. It is not a violation (wiki
  `web-ui/checks/browser-check.md`).

## Not covered / known limits
- Browsers: tested in Chrome only (not Firefox or Safari).
- Themes: light and dark were tested by emulation in Chrome, not by switching a real OS theme (checklist item 6).
- Contrast was checked with our own computed-style scan of text nodes. Pseudo-elements, such as the labels on
  narrow tables, and external tools were not used.
- aarch64 and the clean-system container run were not repeated for 0.2. The binary build is unchanged from 0.1
  apart from the embedded UI.
- Proposed for later (yours to plan): rendering resource limits, reserved-paths research
  (`records/build/software-development-and-management/proposed/`). Not chosen for 0.2: an overview start page.

## Owner decision
Approve → tag `v0.2.0`. Changes → fix tasks → `v0.2.0-rc.2`.

## Acceptance log
- 2026-10-31: approved by the owner ("0.2.0 is approved"); tagged `v0.2.0` on the rc.1 commit.
