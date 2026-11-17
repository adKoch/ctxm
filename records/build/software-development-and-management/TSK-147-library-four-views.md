---
id: TSK-147
title: "Web UI: the Library's switch offers List, Outline, Graph and Network"
status: completed
requirement: REQ-008
release: 0.6
milestone: 8
branch: task/TSK-147-library-four-views
depends_on: [TSK-145, TSK-146]
scope: [web/src/lib/graph/ViewSwitch.svelte, web/src/views/LibraryScreen.svelte, web/tests/graph-screen.test.ts, web/tests/views*.test.ts, web/tests/library-look.test.ts, agents/tester/r06rc6-*, docs/web-ui.md, wiki/pages/web-ui/lineage/**, wiki/pages/web-ui/screens/**]
wiki:
  - wiki/pages/web-ui/lineage/README.md   # lineage pages index; outline and network pages from TSK-145/146 to link
  - wiki/pages/web-ui/screens/shortcuts.md   # the Library filter and keyboard use
  - wiki/pages/web-ui/screens/look/wrapping.md   # the switch wraps at phone width
  - wiki/pages/web-ui/screens/look/README.md   # themes and tokens
  - wiki/pages/web-ui/lineage/graph-gotchas.md   # focus ring, Enter in tests
  - wiki/pages/web-ui/checks/browser-drivers.md   # Chrome drivers
  - wiki/pages/web-ui/checks/ui-testing.md   # component tests
  - wiki/pages/web-ui/screens/structure.md   # the web/ layout and screens
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-008 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # closest model: how the graph was added to the Library with its switch (ViewSwitch, filter, sort)
- wiki/pages/web-ui/lineage/sorting.md   # the sort shown only with List and Outline; sort and filter kept across views
[tester]
- wiki/pages/web-ui/checks/browser-drivers-0-6.md   # Chrome driver lessons of release 0.6 for the 390/1280 px, both-theme check

## Goal
The Library's switch beside the filter offers List, Outline, Graph and Network, placing the outline (TSK-145) and the
network (TSK-146) beside the existing list and layered graph, and the user guide describes them (REQ-008 §2.2).

## Acceptance criteria
```gherkin
Scenario: four views
  When the owner opens the Library
  Then the switch beside the filter offers List, Outline, Graph and Network, and List is chosen
  And the sort shows with List and Outline, and not with Graph and Network

Scenario: switching keeps filter and sort
  Given a filter and a sort choice
  When the owner moves between the four views
  Then the filter and the sort stay, and each view shows them as it should

Scenario: layout and docs
  Then the switch sits beside the filter at every width and wraps at phone width, readable in both themes
  And docs/web-ui.md describes the outline and the network, and scripts/check.sh passes
```

## Constraints
- REQ-006/007 behaviour of the list and the layered graph is unchanged.
- The switch is usable by keyboard and says which view is chosen (not by colour alone).
- wiki/pages/web-ui/lineage/graph.md is over the word limit: link the new pages from elsewhere rather than growing it, or split it first.

## Out of scope
- Changes inside the outline or network components.

## Testing notes
- Library in all four views, light and dark, 390 and 1280 px; filter and sort across switches.

## Release notes
- The Library offers four views: List, Outline, Graph and Network.

## Log
- 2026-11-17: librarian flag: graph.md over the word limit; constraint added. agents/tester/r06rc6-* in scope on purpose (the switch needs a browser driver).
- 2026-11-17: TSK-145 (b579365) and TSK-146 (e56bfbd) merged. Dispatched to worker (parallel with TSK-148).
- 2026-11-17: submission 6e3057a. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — ViewSwitch puts the List/Graph buttons (aria-pressed) in the FilterBox row, and the sort shows only with the list; I extended that to four views with the sort shown for List and Outline.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — SortChoice is a child of FilterBox, and a test picks a sort by setting the select's value and dispatching change (no bind:value); views.test.ts does the same.
  Wiki: read wiki/pages/web-ui/lineage/outline.md, wiki/pages/web-ui/lineage/network.md, wiki/pages/web-ui/lineage/README.md, wiki/pages/web-ui/screens/README.md, wiki/pages/web-ui/screens/look/wrapping.md, wiki/pages/web-ui/lineage/graph-gotchas.md, wiki/guidelines.md
  Wiki: created wiki/pages/web-ui/screens/library-views.md
  Wiki: updated wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/sorting.md, wiki/pages/web-ui/lineage/outline.md, wiki/pages/web-ui/lineage/network.md, wiki/pages/web-ui/screens/README.md, wiki/pages/web-ui/screens/screens-0-2/README.md
  Wiki: saved ~10 min (lineage/outline.md, lineage/network.md — the component props and the test setup for less motion) | cost ~5 min (running vitest alone: I ran npm ci, which created a web/node_modules that scripts/build.sh then rejected; docs/web-ui.md says scripts/test.sh links node_modules and npm never installs. I removed it and re-ran the checks.)
- 2026-11-17: main merged into the branch (6f991fb, graph.md conflict resolved keeping both rows; the worker's report of it did not arrive, checked by Leader and reviewer). Review round 1: PASS (nitpicks: outline.md at 599 words; two long lines in docs/web-ui.md). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the ViewSwitch row sat in graph.md's file table with `aria-pressed` in the FilterBox row; I checked that the merged page keeps both that row (now a link) and TSK-148's legend row, at 578 words.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — SortChoice is a child of FilterBox and tests pick a sort by setting the value and dispatching change; views.test.ts `sortBy` does exactly that.
  Wiki: read wiki/guidelines.md (600-word limit, split before trim), wiki/pages/web-ui/screens/README.md, wiki/pages/web-ui/lineage/outline.md, wiki/pages/web-ui/lineage/network.md, .claude/rules/clean-code.md, records/discover/business-analysis/REQ-008-outline-and-network-views.md
  Wiki: saved ~5 min (wiki/guidelines.md word-limit rule) | cost ~0 min
