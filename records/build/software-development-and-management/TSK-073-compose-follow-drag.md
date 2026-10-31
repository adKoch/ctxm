---
id: TSK-073
title: "Compose: drag sources by a handle, follow per source, a description"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-073-compose-follow-drag
depends_on: [TSK-071, TSK-072, TSK-074]
scope: [web/src/views/ComposeScreen.svelte, web/src/lib/compose/**, web/tests/compose*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read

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
