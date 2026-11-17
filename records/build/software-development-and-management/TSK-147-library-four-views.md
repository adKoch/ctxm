---
id: TSK-147
title: "Web UI: the Library's switch offers List, Outline, Graph and Network"
status: submitted
requirement: REQ-008
release: 0.6
milestone: 8
branch: task/TSK-147-library-four-views
depends_on: [TSK-145, TSK-146]
scope: [web/src/lib/graph/ViewSwitch.svelte, web/src/views/LibraryScreen.svelte, web/tests/graph-screen.test.ts, web/tests/views*.test.ts, web/tests/library-look.test.ts, agents/tester/r06rc6-*, docs/web-ui.md, wiki/pages/web-ui/lineage/**, wiki/pages/web-ui/screens/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-008 "Approve")
---
## Must read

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

## Out of scope
- Changes inside the outline or network components.

## Testing notes
- Library in all four views, light and dark, 390 and 1280 px; filter and sort across switches.

## Release notes
- The Library offers four views: List, Outline, Graph and Network.

## Log
