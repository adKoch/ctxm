---
id: TSK-098
title: "Fix: shortcuts rest while the leave question is shown; App.svelte back under the file limit"
status: submitted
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
rounds: { review: 0/3, defect: 0/3 }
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
