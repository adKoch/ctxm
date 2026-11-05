---
id: TSK-098
title: "Fix: shortcuts rest while the leave question is shown; App.svelte back under the file limit"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-098-leave-question-shortcuts-app-split
depends_on: [TSK-087]
scope: [web/src/App.svelte, web/src/lib/shell/**, web/src/lib/unsaved/**, web/tests/unsaved*.test.ts, web/tests/shell*.test.ts, docs/web-ui.md, wiki/pages/web-ui/screens/**, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/browser-check.md]
wiki:
  - wiki/pages/web-ui/screens/shell.md   # `App.svelte` and `Frame.svelte`: what to move out to get under 200 lines
  - wiki/pages/web-ui/screens/structure.md   # the folders under `src/lib/`, where split-out parts belong
  - wiki/pages/web-ui/checks/ui-testing.md   # `mountApp`, `goBack`, `settle`; keys as `keydown` events in happy-dom
  - wiki/pages/web-ui/template-editor/README.md   # the editor opened on an existing template (unchanged-draft case)
  - wiki/pages/web-ui/compose.md   # Compose after its template is stored (the "asks nothing" case)
  - wiki/pages/web-ui/checks/browser-check.md   # the browser check of keys with the question shown
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-087 reviewer
  - TSK-087 worker
approved_by: within REQ-004 (owner, 2026-11-01: "approved"; keyboard use, REQ-004 §4) and standing approval for the split (corrections), decided by the Leader 2026-11-04
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/screens/addresses.md   # closest model: the leave question, `LeaveGuard`, `holdUnsaved` (TSK-087)
- wiki/pages/web-ui/screens/shortcuts.md   # the window's `keydown`, `?`, `f`, Esc and the list's focus

## Goal
While the "leave without saving?" question (TSK-087) is shown, the window's keyboard shortcuts still act behind it:
`?` toggles the shortcut list behind the modal and it stays after *Stay*; Esc closes both the question and an open
shortcut list; `f` on a screen without a filter asks, then focuses the filter at once, so after *Leave without
saving* the Library's filter does not get the focus. The question should be the only thing a key acts on while it is
shown. Also, `web/src/App.svelte` is 213 lines with a size exception (clean-code rule 11, 200), and the tests do not
yet cover three cases the review probed by hand.

## Acceptance criteria
```gherkin
Scenario: keys act only on the question while it is shown
  Given unsaved changes and the leave question shown
  When I press ?, f or another shortcut, or Esc
  Then only the question reacts (Esc stays), and after Stay or Leave the page is as that choice leaves it

Scenario: the untested cases are covered
  When the web tests run
  Then they cover Forward followed by Stay, Compose asking nothing after the template is stored, and the editor opened on an existing template and left unchanged asking nothing

Scenario: App.svelte fits the file limit
  When the web source files are read
  Then App.svelte is at most 200 lines with no size exception, and the page behaves as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- REQ-002 §3 and REQ-004 §4 (keyboard use). No change to when the question is asked.

## Out of scope
- The template editor's variables (TSK-097).

## Testing notes
- Vitest; a browser check of the keys with the question shown.

## Release notes
- None (inside the 0.4 warning).

## Log
- 2026-11-04: triaged by the Leader from TSK-087 review suggestions 1 and 2 and proposed/app-svelte-file-size.md
  (TSK-087 worker). Milestone 2, wave 8 beside TSK-097 (no shared code). Librarian references before dispatch.
- 2026-11-04: librarian batch 73cfe8d set wiki: and Must read. Scope extended by the Leader (librarian gap): wiki/pages/web-ui/checks/ui-testing.md, checks/browser-check.md. Dispatched to worker (worktree), milestone 2 wave 8, beside TSK-097.
- 2026-11-05: resumed after a session end. Submitted 420d21f (build, lint, test, check-wiki ok; 35 files, 327 tests; headless Chrome on the stub). App.svelte 193 lines, no exception.
- Wiki: must-read wiki/pages/web-ui/screens/addresses.md — `open` goes through `LeaveGuard.leave` and `replace` never asks; the fix keeps that and adds the `then` after the move
- Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — Svelte 5 delegated `onkeydown` runs below the window's bubble listener and a capturing window listener runs before both, which is what the fix relies on
- Wiki: read wiki/pages/web-ui/screens/shell.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md
- Wiki: updated wiki/pages/web-ui/screens/addresses.md (only the question reacts to keys; `open`'s `then`)
- Wiki: updated wiki/pages/web-ui/screens/shortcuts.md (`f` focuses the filter only once the user leaves)
- Wiki: updated wiki/pages/web-ui/screens/shell.md (NotFound.svelte)
- Wiki: updated wiki/pages/web-ui/checks/ui-testing.md (Forward with no helper; send keys to document.activeElement)
- Wiki: updated wiki/pages/web-ui/checks/browser-check.md (Chrome children found by user-data-dir; `beforeunload` makes Page.navigate hang)
- Wiki: saved ~10 min (shortcuts.md, the order of capture, window and delegated listeners) | cost ~5 min (a CDP Page.navigate hung on the beforeunload dialog; now in browser-check.md)
- Proposed: records/build/software-development-and-management/proposed/web-test-key-and-name-helpers.md
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on 420d21f (non-blocking: two prose lines not rewrapped to 120 columns; the unchanged-editor test does not check the editor was shown before leaving).
- Wiki: must-read wiki/pages/web-ui/screens/addresses.md — App's `open` waits for the answer through `LeaveGuard.leave` and `replace` never asks; I checked the new `then` runs only inside that go-callback, so only after Leave
- Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — a capturing window listener runs before the window's bubble listener and Svelte's delegated handlers; the fix's `stopPropagation` at capture relies on that order
- Wiki: read wiki/pages/web-ui/screens/shell.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/browser-check.md
- Wiki: saved ~5 min (shortcuts.md, the listener order)
