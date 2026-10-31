---
id: TSK-065
title: "Web UI: content fills the window; long lines wrap in the file viewer"
status: completed
requirement: REQ-002
release: 0.2
milestone: 2
branch: task/TSK-065-full-width-and-wrapped-lines
depends_on: []
scope: [web/src/app.css, web/src/lib/shell/Frame.svelte, web/src/lib/CodeView.svelte, web/src/views/FragmentScreen.svelte, web/tests/shell*.test.ts, web/tests/browse.test.ts, docs/web-ui.md, wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/shell.md, wiki/pages/web-ui/screens/screens-0-2.md]
wiki:
  - wiki/pages/web-ui/screens/structure.md   # CodeView is the read-only viewer; screens and conventions
  - wiki/pages/web-ui/screens/screens-0-2.md   # FragmentScreen, the screen that shows CodeView
  - wiki/pages/web-ui/screens/screens-0-2-projects.md   # diffs and the merge view, which must not change; narrow-window notes
  - wiki/pages/web-ui/editor/merge-view.md   # the merge view that stays as it is
  - wiki/pages/web-ui/checks/browser-check.md   # checking at 1900, 1280 and 400 px in Chrome
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — "There is weirdly big margins"; chose "Full width (Recommended)" and "Wrap", REQ-002 §2.4)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/shell.md   # the frame (Frame.svelte): the column and sidebar this task widens
- wiki/pages/web-ui/screens/look.md   # app.css base styles and the 400 px rules

## Goal
On a wide window the UI uses the whole window instead of a centred column with empty bands at both sides, and a
file's long lines in the read-only viewer wrap instead of being cut off at its right edge (REQ-002 §2.4, owner's
choice: "Full width" and "Wrap").

## Acceptance criteria
```gherkin
Scenario: the content fills a wide window
  Given a desktop window about 1900 px wide
  When I open any screen
  Then the sidebar is at the left edge and the screen's content fills the rest of the window, with no wide empty bands

Scenario: long lines wrap in the file viewer
  Given a fragment or file with lines longer than the viewer is wide
  When I open it
  Then every line can be read in full without scrolling sideways, and each real line keeps one line number

Scenario: narrow windows still work
  Given a window about 400 px wide, light and dark
  When I open any screen, including hostile names and long lines
  Then the page has no sideways scroll and the sidebar and breadcrumb are visible, as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including the contrast test and the build's CSP check
```

## Constraints
- Wiki: look.md (587 words) and shell.md (577) are near the word limit, and TSK-064 and TSK-065 both edit look.md in parallel: keep wiki additions to a line or two. No page yet describes the page width or the viewer's line wrapping; the wiki says where each is set once this task is done.
- REQ-002 §3 (CSP, no new runtime dependency, keyboard use, 400 px without sideways page scroll).
- The viewer stays read-only; the text it shows is unchanged (wrapping is display only).

## Out of scope
- The merge view and the diff screens' line handling (only the read-only file viewer wraps). Name wrapping
  (TSK-064). Any colour change.

## Testing notes
- The Vite dev server with the stub at about 1900, 1280 and 400 px, light and dark: Library, a fragment with long
  lines, a project, a local diff, the merge view.

## Release notes
- The web UI fills wide windows, and long lines wrap in the file viewer.

## Log
- 2026-10-31: written by the Leader from the owner's feedback on the 0.2 build ("There is weirdly big margins",
  screenshot of a fragment at about 1880 px: centred 72rem column, long lines cut off) and the owner's choices
  "Full width (Recommended)" and "Wrap" (REQ-002 §2.4). Milestone 2, wave 7, with TSK-064 (code scopes do not
  overlap). Librarian references before dispatch.
- 2026-10-31: librarian batch ef41ecc set `wiki:` and Must read. Flags: look.md 587 and shell.md 577 words, over the
  librarian's 570 target (check-wiki limit 600); both tasks edit look.md; no split now (it would collide with the
  parallel edits), the next maintenance batch should split look.md. Gap: no page covers the page width/column rule
  or CodeView's line wrapping. Leader: settled within the rules: a Constraints line asks for wiki additions of a line
  or two (and, for TSK-065, that the wiki says where the width and wrapping are set); look.md split goes to the next
  maintenance batch. Dispatched to worker (worktree), milestone 2 wave 7.
- 2026-10-31: submission d4530fe (`body` loses `max-width: 72rem`/`margin: 0 auto`; CodeView adds line wrapping; new
  browse test; docs one sentence each; checks pass; headless Chrome at 1900/1280/400 px light and dark, no sideways
  scroll, no CSP violation). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — the frame's parts style themselves and app.css has no rule for them, so the width belongs on `body` in app.css, not in Frame.svelte
  Wiki: must-read wiki/pages/web-ui/screens/look.md — app.css holds the base styles of the elements every screen uses (the place for the `body` rule)
  Wiki: read wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md (CDP driver without packages, Vite with `--port --strictPort`, dark via setEmulatedMedia)
  Wiki: updated wiki/pages/web-ui/screens/shell.md (page width), wiki/pages/web-ui/screens/screens-0-2.md (viewer wraps long lines)
  Wiki: saved ~10 min (browser-drivers.md)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on d4530fe. Non-blocking: the unit test can only check the `cm-lineWrapping` class
  (happy-dom has no layout; the milestone browser test covers real wrapping); the sidebar at left 16 vs 96 px at
  400 px seen by the worker is not caused by this change (tester to watch). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — Frame.svelte is the grid (sidebar column + content, one column under 40rem); the width belongs to `body` in app.css, which the edited row now says
  Wiki: must-read wiki/pages/web-ui/screens/look.md — app.css holds the base styles every screen uses; the 400 px rules live there and in the components' 40rem media queries, untouched here
  Wiki: read wiki/pages/web-ui/screens/screens-0-2.md (the diff edits it)
  Wiki: saved ~5 min (shell.md)
- 2026-10-31: merged into main.
