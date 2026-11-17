---
id: TSK-142
title: "Graph drawing: no hang on a same-row edge, real lanes beside the widest row, one record per route"
status: working
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-142-graph-drawing-safety
depends_on: []
scope: [web/src/lib/graph/drawing.ts, web/src/lib/graph/lanes.ts, web/src/lib/graph/labels.ts, web/src/lib/graph/geometry.ts, web/tests/graph-lines.test.ts, wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/graph-gotchas.md]
wiki:
  - wiki/pages/web-ui/screens/look/README.md   # tokens and both themes
  - wiki/pages/core/library/lineage.md   # what the lineage answer lists (the edges)
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # r06rc4-setup.sh and r06rc4-ui.mjs, which check that no line passes behind a box
  - .claude/rules/clean-code.md   # rule 12: data that belongs together travels in one type
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-141 reviewer
approved_by: standing approval for corrections (Leader triage 2026-11-17; no visible change for libraries drawn today)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # the graph as built, including the DEF-007 routing (lanes, labels)
- wiki/pages/web-ui/lineage/graph-gotchas.md   # the drawing's known pitfalls

## Goal
Three weaknesses the TSK-141 reviewer found in the new graph routing are removed, so a later change cannot hang the
page and lines beside the widest row never overlap:
1. An edge between two boxes in the same row makes the routing loop forever; today rows.ts prevents such edges.
2. Beside the widest row the free gap is 0 px wide, so several lines crossing there on the same side lie on top of
   each other.
3. Routes, passes, curves, crossings and labels travel as parallel arrays matched by index (clean-code rule 12),
   with a string key split back into numbers.

## Acceptance criteria
```gherkin
Scenario: a same-row edge does not hang
  Given a drawing asked to route an edge whose two ends are in the same row
  Then it returns a path between them without looping

Scenario: lines beside the widest row get their own lanes
  Given two or more lines that cross the widest row on the same side
  Then each lies in its own lane at least 8 px from the next and from the boxes

Scenario: the graph otherwise unchanged
  When the r06rc4 library is drawn at 1280 and 2560 px in both themes
  Then no line passes behind a box, labels do not overlap, and everything else is as after TSK-141

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No new dependency; no API, model, rows or component change.

## Out of scope
- The layout of rows and columns; the controls row.

## Testing notes
- Unit tests for the two cases; r06rc4-setup.sh then r06rc4-ui.mjs in Chrome.

## Release notes
- (internal) The library graph's line routing is sturdier.

## Log
- 2026-11-17: from the TSK-141 review's suggestions 1–3; triaged as a correction (standing approval). Dispatched to worker.
