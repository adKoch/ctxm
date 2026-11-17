---
id: TSK-143
title: "Web UI: fewest inherited first is the default sort (Library and Compose)"
status: completed
requirement: REQ-007
release: 0.6
milestone: 7
branch: task/TSK-143-default-sort-fewest-inherited
depends_on: []
scope: [web/src/lib/sorting/**, web/src/views/LibraryScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/sort*.test.ts, web/tests/library-look.test.ts, web/tests/compose*.test.ts, web/tests/find.test.ts, web/tests/browse.test.ts, agents/tester/r06rc4-ui.mjs, docs/web-ui.md, wiki/pages/web-ui/lineage/sorting.md, wiki/pages/web-ui/compose/README.md, wiki/pages/web-ui/screens/screens-0-2/README.md]
wiki:
  - wiki/pages/web-ui/lineage/README.md   # the lineage answer the count comes from
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and helpers; tests that expect name order may need the new default
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-007 amendment 1: "Lets make fewest inherited default sorting")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/sorting.md   # the sort as built: options, count, ties, not remembered
- wiki/pages/web-ui/compose/README.md   # Compose's template list with its own sort
- wiki/pages/web-ui/checks/browser-drivers-0-6.md   # r06rc4-ui.mjs checks the default order today; short TMPDIR for Chrome

## Goal
The Library and Compose open with templates sorted by *Fewest inherited first*, bases first, instead of by name
(REQ-007 amendment 1.1). The other choices and the count are unchanged.

## Acceptance criteria
```gherkin
Scenario: the new default
  When the owner opens the Library, or Compose's template list
  Then "Fewest inherited first" is chosen and the templates are in that order, ties by name

Scenario: reload and filter
  Given the owner picked "Name A–Z" and typed a filter
  When the page is reloaded
  Then the sort is back to "Fewest inherited first"

Scenario: the other choices unchanged
  When the owner picks "Name A–Z" or "Most inherited first"
  Then the order is as in rc.4

Scenario: docs and checks
  Then docs/web-ui.md names the new default, and scripts/check.sh passes
```

## Constraints
- No API change. The option list keeps its three entries.

## Out of scope
- The graph (TSK-144); remembering the choice across reloads.

## Testing notes
- Open the Library and Compose fresh and after a reload; r06rc4-ui.mjs.

## Release notes
- Templates are now listed fewest-inherited first by default; bases come first.

## Log
- 2026-11-17: from REQ-007 amendment 1 (rc.4 change request). References set by the Leader (lesson: browser-drivers-0-6 for driver work). Dispatched to worker.
- 2026-11-17: submission f7b6ecb. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — the choice is not remembered: each screen starts at its own default, set in the screen's `order` state and in SortChoice's bindable default
  Wiki: must-read wiki/pages/web-ui/compose/README.md — Compose's template list has its own SortChoice at the head of its card, so its default changes separately from the Library's
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — r06rc4-ui.mjs checks the default order; run drivers with `nix develop -c node` and a short TMPDIR for Chrome (not run here)
  Wiki: updated wiki/pages/web-ui/lineage/sorting.md (DEFAULT_SORT; the default is not the first option)
  Wiki: updated wiki/pages/web-ui/compose/README.md, wiki/pages/web-ui/screens/screens-0-2/README.md (default named)
  Wiki: saved ~5 min (lineage/sorting.md: the happy-dom select gotcha told me how the tests pick a sort)
- 2026-11-17: review round 1: PASS (nitpick: docs/web-ui.md:29 and inherited.ts:4 run past 120 characters). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — the choice is not remembered; each screen starts at its own default (its `order` state plus SortChoice's bindable default), so all three places had to change
  Wiki: must-read wiki/pages/web-ui/compose/README.md — Compose has its own SortChoice at the head of its Templates card; picking a sort in the Library does not carry over, which the new Compose test checks
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — r06rc4-ui.mjs is an rc.4 driver covered by this page; it checks the sort default, so its assertions had to move to fewest
  Wiki: read wiki/pages/web-ui/screens/screens-0-2/README.md
  Wiki: saved ~3 min (lineage/sorting.md: the "Where it is" table pointed straight at the three places the default lives)
