---
id: TSK-099
title: "Fix (DEF-004): a long variable name and its default wrap in the Variables card at 400 px"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-099-variables-card-long-names
depends_on: [TSK-086]
scope: [web/src/app.css, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/tests/*variables*.test.ts, web/tests/*look*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/template-editor/checked.md   # how the Variables card was checked at 400 px (TSK-086), the model for the check
  - wiki/pages/web-ui/checks/browser-check.md   # how to check a style change in Chrome at 1280 and 400 px, light and dark
  - wiki/pages/web-ui/screens/shell.md   # the frame: one column under 40rem, no page max-width
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom has no layout: what Vitest can observe
rounds: { review: 1/3, defect: 1/3 }
found_by:
  - milestone 2 test 0.4 (tester)
approved_by: within REQ-004 §4 (owner, 2026-11-01: "approved"; 400 px with no sideways page scroll, readable), decided by the Leader 2026-11-05
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/wrapping.md   # the one wrapping rule for names (`Shown`), which the constraint requires
- wiki/pages/web-ui/screens/screens-0-2.md   # describes the template screen and preview with their Variables list; the page that should describe the `dl.variables` grid once it wraps (worker updates it)

## Goal
A template's variables stay readable at 400 px however long a name or default is: on the template screen and on the
flattened preview, the name and its default wrap inside the card, nothing is clipped, and the card is no taller than
its text needs (DEF-004; REQ-004 §4, REQ-002 §3).

## Acceptance criteria
```gherkin
Scenario: a long variable name and default wrap at 400 px
  Given a template with a variable named v1_ followed by 60 n and a default of 80 d
  When I open its template screen and its flattened preview at 400 px, in light and dark
  Then the name and default are fully readable and wrap inside the card, nothing is cut off, and the page does not scroll sideways

Scenario: short variables look as before
  Given a template with short variable names
  When I open the same screens at 1280 px
  Then the variables read as name and default side by side, as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- REQ-002 §3 and REQ-004 §4. One wrapping rule for names (wiki/pages/web-ui/screens/wrapping.md).

## Out of scope
- The editor's Variables card (TSK-086 already wraps its fields).

## Testing notes
- Vitest where layout can be observed; Chrome at 400 and 1280 px, light and dark (the tester's `m2-flow5.mjs`).

## Release notes
- None (inside the 0.4 editor).

## Log
- 2026-11-05: written by the Leader from DEF-004 (milestone 2 test, verbatim in the defect record), defect round 1/3. Librarian references before dispatch.
- 2026-11-05: librarian batch 1f98ae8 set wiki: and Must read. Dispatched to worker (worktree), milestone 2 wave 9.
- 2026-11-05: submitted 517d0f2 (build, lint, test, check-wiki ok; Vitest 331; Chrome on the stub at 400 and 1280 px, light and dark: no clipping, card 172 px tall at 400 px).
- Wiki: must-read wiki/pages/web-ui/screens/wrapping.md — names in a body wrap through Shown's `wrap` prop and nowhere else, so the fix goes on the grid, not on a per-screen wrap
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the template and preview Variables lists use Shown `wrap="anywhere"` inside a Card; I added a bullet there on the `dl.variables` grid
- Wiki: read wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/template-editor/checked.md
- Wiki: updated wiki/pages/web-ui/screens/screens-0-2.md (the `dl.variables` grid and why not max-content)
- Wiki: saved ~10 min (browser-check.md: driving Chrome over CDP with no npm packages; checked.md and template-editor-variables.test.ts: how to fill the editor's fields)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on 517d0f2 (one nitpick: at 1280 px one long name widens the name column for every row).
- Wiki: must-read wiki/pages/web-ui/screens/wrapping.md — a name in a body wraps only through `Shown`'s `wrap` prop. The fix leaves that alone and changes only the grid tracks.
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the template and preview Variables lists use `Shown wrap="anywhere"`. The new bullet correctly describes the `dl.variables` grid.
- Wiki: read wiki/pages/web-ui/checks/ui-testing.md (by its rule, through the task's `wiki:`), the DEF-004 record
- Wiki: saved ~5 min (wrapping.md)
