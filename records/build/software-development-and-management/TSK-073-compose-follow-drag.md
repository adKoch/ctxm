---
id: TSK-073
title: "Compose: drag sources by a handle, follow per source, a description"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-073-compose-follow-drag
depends_on: [TSK-071, TSK-072, TSK-074]
scope: [web/src/views/ComposeScreen.svelte, web/src/lib/compose/**, web/tests/compose*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look.md   # tokens, building blocks
  - wiki/pages/web-ui/screens/wrapping.md   # long and hostile names wrap
  - wiki/pages/web-ui/screens/structure.md   # web/ layout and conventions
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome pointer drag, keyboard only, 400 px
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest tests
  - wiki/pages/web-ui/checks/browser-drivers.md   # driving the browser
  - wiki/pages/web-ui/markdown.md   # the Preview a description or Markdown file shows (TSK-071)
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps
  - wiki/pages/core/library/joining.md   # what link and copy store
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/screens-0-2.md   # closest model: ComposeScreen as built (near its 200-line limit)
- wiki/pages/web-ui/screens/shortcuts.md   # shortcuts never fire while typing or dragging
- wiki/pages/web-ui/screens/operations.md   # composeTemplate and the other calls
- wiki/pages/core/library/following-and-copying.md   # follow or copy per source, clashes, description at compose (TSK-069)

## Goal
In Compose, sources are ordered by dragging a handle on their left or by the keyboard, each has a "Follow source
template changes" toggle (off when added) in place of the link/copy choice, and a Markdown description can be given
(REQ-003 §2.3–2.5).

## Acceptance criteria
```gherkin
Scenario: drag to reorder
  Given three sources in Compose
  When I drag the third by its ⋮⋮ handle on the left above the first
  Then the order shown changes, and the order sent is the order shown

Scenario: reorder with the keyboard
  Given the focus on a source's handle
  When I press Space, an arrow key, then Space
  Then the source moves one place, the change is announced, and Escape while moving puts it back

Scenario: follow per source
  Given sources added to Compose
  When I look at them
  Then each has "Follow source template changes", off, there is no link/copy choice, and what is stored follows exactly the sources turned on

Scenario: description and refusals
  Given a Markdown description with Preview, and sources that clash
  When I compose
  Then the description is stored with the template, a clash is shown with its names, and hostile names stay shown as text

Scenario: narrow, dark, keyboard
  Given a 400 px window, light and dark
  When I use Compose with only the keyboard
  Then everything is reachable, readable and without sideways scroll, and scripts/check.sh passes
```

## Constraints
- Wiki: `wiki/pages/web-ui/screens/` is at its 10-item limit: add no file directly there; extend an existing page or
  put a new page in a sub-folder, keeping every page under the word limit.
- REQ-002 §3 (keyboard, shortcuts never fire while typing or dragging, 400 px, CSP). No drag-and-drop library
  without an ADR-012 weighing.

## Out of scope
- The template screen's description (TSK-074).

## Testing notes
- The Vite dev server with the stub; Chrome pointer drag and keyboard only; light and dark, 1280 and 400 px.

## Release notes
- Compose: drag sources to order them, choose per source whether to follow its changes, and add a description.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: after TSK-074 (wave 4): the description field reuses the description part TSK-074 builds
  (`web/src/lib/description/**`, read-only for this task), so the two screens do not build it twice.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: librarian batch 8ffb463 set/rechecked `wiki:` and Must read (no flags).
- 2026-11-01: TSK-071, TSK-072, TSK-074 merged. Dispatched to worker (worktree), milestone 2 wave 4, with the TSK-074
  reviewer's note on the reused description part (a draft is dropped silently when leaving the screen).
- 2026-11-01: submission 390b78a (link/copy radio gone; each source has a follow flag, off when added; hand-written
  pointer and keyboard reordering by a handle (no library), Escape restores, Tab drops; description draft with
  Preview; up/down buttons removed; checks pass; Chrome check light/dark 1280/400 px). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — ComposeScreen was near its 200-line limit and a Card header snippet costs three lines, so I moved the list and description into lib/compose/
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — a key press with defaultPrevented is never a shortcut, so the move preventDefaults keys instead of touching the shortcut code
  Wiki: must-read wiki/pages/web-ui/screens/operations.md — composeTemplate takes sources [{ template, follow }] and an optional description (contract 0.2.0)
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — a copied and a followed source that set one variable or one fragment+target are refused (variable-clash / entry-clash), naming both
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md (two made-up templates always entry-clash), wiki/pages/web-ui/description.md, wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md (agents/tester/m1-lib.mjs as a model for the CDP driver), wiki/pages/web-ui/screens/structure.md
  Wiki: created wiki/pages/web-ui/compose.md (the parts, behaviour, gotchas: keyed each loses focus/capture, happy-dom has no layout so a test sets getBoundingClientRect, svelte-check narrowing of $state(undefined) to never)
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/description.md, wiki/pages/web-ui/screens/operations.md (stop-gap note replaced), wiki/pages/web-ui/screens/screens-0-2.md, wiki/pages/web-ui/screens/shortcuts.md (never while dragging); docs/web-ui.md (Compose, how to use it)
  Wiki: saved ~10 min (stub-and-tests.md: which source pairs clash in the stub) | cost ~5 min (how to open #/compose in a CDP driver: the sidebar link was not found by text, so I set location.hash)
- 2026-11-01: dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 CHANGES REQUESTED on 390b78a: 1 blocking (`followDrag` in drag.ts is 22 lines with no
  exception comment, clean-code rule 1); suggestions: lift only on keydown (screen readers in browse mode send
  click); no drag cleanup on unmount; no announcement at the list's edge; nitpick: focus may land on body after a
  pointer drag. Order sent, follow flags, shortcuts while moving, description and scope verified; check.sh passes.
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — ComposeScreen was near its 200-line limit (a Card header snippet costs three lines), which is why the parts moved to lib/compose/; checked it is now 171 lines
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — a key some handler took (`defaultPrevented`) is never a shortcut; checked the move's preventDefault reaches the bubble-phase window listener
  Wiki: must-read wiki/pages/web-ui/screens/operations.md — composeTemplate takes `sources: [{ template, follow }]` and an optional `description` (contract 0.2.0); checked the request matches
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — a copied and a followed source setting one variable or one fragment+target are refused naming both (VariableClash/EntryClash); checked the UI shows entry-clash with both names
  Wiki: also used records/design/architecture-management/ADR-017-follow-per-source.md, .claude/rules/clean-code.md, wiki/guidelines.md (folder README, covers)
  Wiki: saved ~5 min (shortcuts.md: where the shortcut listener sits and what it skips) | cost ~3 min (whether Svelte 5 delegated `onkeydown` with stopPropagation runs before `<svelte:window>` listeners: not in the wiki; noted in /home/adam/projects/context-manager/agents/reviewer/web-drag-keyboard-review.md)
- 2026-11-01: findings sent back to the worker (review round 1/3).
- 2026-11-01: resubmission 52037d1 (main merged c0f9b88; followDrag split into listenersOf/listen, no function over
  20 lines; drag stopped on destroy; edges announced; focus back after a pointer drop; Announcement.svelte; lift by
  click for screen readers in browse mode not done, recorded in compose.md; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — ComposeScreen sat near its 200-line limit, so the parts live in lib/compose/
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — a key press with defaultPrevented is never a shortcut; the drag's capturing keydown relies on that
  Wiki: must-read wiki/pages/web-ui/screens/operations.md — composeTemplate takes sources [{ template, follow }] and an optional description
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — a copied and a followed source that set one variable or one fragment+target are refused, naming both
  Wiki: updated wiki/pages/web-ui/compose.md (Announcement.svelte, StopDrag on destroy, edge announcement, focus after a pointer drop, lifting only on keydown)
  Wiki: saved ~5 min (compose.md, which I wrote last round: the keyed-each focus gotcha told me straight away why the focus could land on body after a pointer drop) | cost ~0 min
- 2026-11-01: dispatched to reviewer, review round 2.
- 2026-11-01: review round 2 PASS on 52037d1 (all round-1 findings settled; lift by click for screen readers in
  browse mode not done, recorded in compose.md; not a behaviour-neutral correction, so a later task if wanted).
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — ComposeScreen sat near its 200-line limit; the round-2 split keeps SourceList (198) under it too, moving the status line to Announcement.svelte
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — a key with `defaultPrevented` is never a shortcut; the drag's capturing keydown still prevents every key after the split into `listenersOf`
  Wiki: must-read wiki/pages/web-ui/screens/operations.md — composeTemplate takes `sources: [{ template, follow }]` and an optional `description`; unchanged this round
  Wiki: must-read wiki/pages/core/library/following-and-copying.md — a copied and a followed source setting one variable or fragment+target are refused naming both; unchanged this round
  Wiki: also used .claude/rules/clean-code.md (function length, Exceptions), wiki/pages/web-ui/compose.md
  Wiki: saved ~3 min (compose.md: keyed-each focus gotcha explained the refocusing guard on the pointer drop) | cost ~0 min
- 2026-11-01: merged into main.
