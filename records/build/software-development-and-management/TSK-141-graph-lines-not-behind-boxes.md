---
id: TSK-141
title: "Fix DEF-007: in the Library graph, every line can be followed from its template to its source"
status: working
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-141-graph-lines-not-behind-boxes
depends_on: []
scope: [web/src/lib/graph/**, web/tests/graph*.test.ts, agents/tester/r06rc4-ui.mjs, agents/tester/r06rc4-setup.sh, wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/graph-gotchas.md]
wiki:
  - wiki/pages/web-ui/screens/look/README.md   # tokens and both themes
  - wiki/pages/core/library/lineage.md   # what the lineage answer lists (the edges)
  - wiki/pages/web-ui/checks/browser-check.md   # checking the drawing in Chrome
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # the 0.6 drivers; r06rc4-setup.sh builds the library that shows the defect
rounds: { review: 0/3, defect: 1/3 }
found_by:
  - final testing 0.6 rc.4 (tester)
approved_by: adam koc (chat, 2026-11-17 — REQ-007 "Approve"; defect fix)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # the graph as built: rows, columns, curves, boxes drawn over curves
- wiki/pages/web-ui/lineage/graph-gotchas.md   # the drawing's known pitfalls

## Goal
In the Library graph, no link or fork line passes behind a box it does not belong to, so each line can be followed
from its template to its source and is never read as another template's (DEF-007; REQ-007 §2.4, §2a.4).

## Acceptance criteria
```gherkin
Scenario: lines never pass behind an unrelated box
  Given the r06rc4-setup.sh library (forklink forked from src-a and plain, linking agents-metawork, dangling one row above)
  When the owner opens the Library as Graph at 1280 and 2560 px, light and dark
  Then no line's path crosses a box other than its two ends, and each fork line reaches its source visibly

Scenario: the graph otherwise unchanged
  Then each template is drawn once, bases are on top, links are solid and forks dashed and labelled,
    problems and missing templates are marked, the filter dims, and Tab/Enter/click open templates as before

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No new dependency; no API change; forks and links still differ by line style and a word, not colour alone.

## Out of scope
- The controls row (TSK-140); a graph on the template page.

## Testing notes
- r06rc4-setup.sh then r06rc4-ui.mjs; check the screenshots at 1280 and 2560 in both themes.

## Release notes
- Lines in the Library graph no longer run behind unrelated boxes.

## Log
- 2026-11-17: from DEF-007 (rc.4 final testing). Defect round 1/3. Dispatched to worker.
