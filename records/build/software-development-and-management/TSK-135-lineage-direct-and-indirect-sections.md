---
id: TSK-135
title: "Web UI: inherits directly from (open) and inherits indirectly from (closed) as collapsible sections"
status: completed
requirement: REQ-006
release: 0.6
milestone: 4
branch: task/TSK-135-lineage-direct-and-indirect-sections
depends_on: []
scope: [web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/lib/lineage/**, web/src/lib/ui/**, web/tests/lineage*.test.ts, web/tests/compose.test.ts, web/tests/library-look.test.ts, web/tests/helpers.ts, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look/wrapping.md   # where names wrap; long lists must not hide the description
  - wiki/pages/web-ui/screens/screens-0-2/library-gotchas.md   # Library card pitfalls
  - wiki/pages/web-ui/screens/look/gotchas.md   # fonts and colour pitfalls
  - wiki/pages/web-ui/screens/shortcuts.md   # keyboard use; the filter keeps matching names only
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom tests of components
  - wiki/pages/web-ui/checks/browser-check.md   # checking light and dark themes and phone width in a browser
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # the 0.6 drivers and their pitfalls
  - wiki/pages/web-ui/README.md   # rules of the web UI
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-16 — REQ-006 amendment 1, choices as offered)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage.md   # the inherits-from list as built in TSK-132/133: kinds, labels, cards and page
- wiki/pages/web-ui/screens/screens-0-2/README.md   # the Library cards and Template page as built
- wiki/pages/web-ui/screens/look/README.md   # tokens, badge colours, contrast rules

## Goal
After trying v0.6.0-rc.1, the owner wants the inherits-from list split into two sections that can be opened and
closed: "Inherits directly from", open by default, and "Inherits indirectly from", closed by default, on Library
cards and on a template's page (REQ-006 amendment 1).

## Acceptance criteria
```gherkin
Scenario: two sections, direct open and indirect closed
  Given game-code links agents-metawork, and agents-metawork links agents-base
  When the owner opens the Library
  Then the game-code card shows "Inherits directly from" open, listing agents-metawork
  And "Inherits indirectly from" closed, so agents-base is not shown

Scenario: opening and closing
  Given the game-code card as above
  When the owner clicks "Inherits indirectly from"
  Then agents-base via agents-metawork is shown, and clicking it again hides it
  And clicking "Inherits directly from" hides and shows its list the same way, also by keyboard

Scenario: forked sources are in the direct section
  Given a template made by joining two templates by copy
  When the owner opens its card and its page
  Then both sources are listed under "Inherits directly from" and still marked as forked

Scenario: the template page, and no empty sections
  Given a template with only direct links, and a template with no links and no forked-from sources
  When the owner opens their pages and cards
  Then the first shows the same two-section behaviour without an empty indirect section
  And the second shows neither section

Scenario: reset on reload
  Given the owner opened an indirect section and closed a direct one
  When the page is reloaded
  Then direct sections are open and indirect sections closed again
```

## Constraints
- REQ-006 §2a still holds: kind never by colour alone, "via" shown, a template reached both ways listed once as
  direct, names on the template page open templates, the filter matches names only.
- Each card opens and closes on its own; nothing is remembered across reloads.
- Readable in light and dark themes and at phone width, as in TSK-132.

## Out of scope
- API changes; filtering by lineage; the colour of the older "copy" badge.

## Testing notes
- On the Library and template pages for a chain, a diamond, a fork with a deleted source and a template with nothing
  to list: check the default open/closed state, click and use the keyboard to toggle, reload, switch themes and
  narrow to phone width.

## Release notes
- The inherits-from list is split into "Inherits directly from" (open) and "Inherits indirectly from" (closed until
  clicked), on Library cards and template pages.

## Log
- 2026-11-16: from the owner's change request on v0.6.0-rc.1 (REQ-006 amendment 1). References adapted from TSK-132
  by the Leader. Dispatched to worker.
- 2026-11-16: submission 03ded68. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage.md — the UI never works out a lineage itself and keeps the answer's order, so the split only groups the answer's lines by kind (a template reached both ways stays one direct line).
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — the Library card shows its name as a link Button with the lineage under the description; the template page has the lineage card after Description.
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — components use only var(--...) colours and the contrast pairs are AA in both themes, so the toggle uses --color-text-muted / --color-text and the global focus ring.
  Wiki: also used wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers-0-6.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/guidelines.md (600-word limit, splitting into a folder)
  Wiki: created wiki/pages/web-ui/lineage/sections.md, wiki/pages/web-ui/lineage/tests.md
  Wiki: updated wiki/pages/web-ui/lineage/README.md (moved from lineage.md), wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/screens-0-2/README.md, wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/screens/structure.md
  Wiki: saved ~15 min (agents/tester/m1-lib.mjs + r06m1-setup.sh via browser-drivers pages: a ready Chrome driver and lineage library) | cost ~5 min (whether happy-dom presses a button on Enter: not written down; now in lineage/sections.md)
- 2026-11-16: review round 1: PASS (suggestion: a problem-only lineage card on the template page has no visible title; note: page order now direct, forked, indirect). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage.md (now wiki/pages/web-ui/lineage/README.md) — the UI never works out a lineage itself and keeps the answer's order; I checked that `sectionsOf` only filters by `kind`, so a template reached both ways stays one direct line
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — the Library card shows its name as a link Button, with the lineage under the description; I checked that the card's "inherits from" aria-label and the page Card's label are kept
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — components use only var(--...) colours from AA-checked pairs; the toggle uses --color-text-muted/--color-text and the global focus ring
  Wiki: also used wiki/pages/core/library/lineage.md (when a problem comes with no ancestors), wiki/pages/web-ui/screens/screens-0-2/library-gotchas.md ("reviewing a restyle: compare aria-labels and texts"), wiki/pages/web-ui/screens/shortcuts.md, wiki/guidelines.md (600-word limit)
  Wiki: saved ~5 min (core/library/lineage.md: which problems leave a link out of the list)
