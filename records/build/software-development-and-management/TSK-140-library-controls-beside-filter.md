---
id: TSK-140
title: "Fix DEF-006: the Library's sort and List/Graph switch sit beside the filter in a wide window"
status: completed
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-140-library-controls-beside-filter
depends_on: []
scope: [web/src/lib/shell/FilterBox.svelte, web/src/lib/sorting/SortChoice.svelte, web/src/views/LibraryScreen.svelte, web/src/views/ProjectsScreen.svelte, web/src/views/ProjectScreen.svelte, web/tests/sort-screens.test.ts, web/tests/library-look.test.ts, agents/tester/r06rc4-wide.mjs, wiki/pages/web-ui/lineage/sorting.md, wiki/pages/web-ui/screens/**]
wiki:
  - wiki/pages/web-ui/screens/look/README.md   # tokens, controls, both themes
  - wiki/pages/web-ui/screens/look/wrapping.md   # phone width without sideways scroll
  - wiki/pages/web-ui/checks/browser-check.md   # checking the layout in Chrome
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # the 0.6 drivers; r06rc4-wide.mjs measures the gap
rounds: { review: 1/3, defect: 1/3 }
found_by:
  - final testing 0.6 rc.4 (tester)
approved_by: adam koc (chat, 2026-11-17 — REQ-007 "Approve"; defect fix)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/sorting.md   # the sort as built: a child of FilterBox in its role="search" row
- wiki/pages/web-ui/lineage/graph.md   # the List/Graph switch in the same row

## Goal
The Library's sort control and List/Graph switch sit right next to the filter box at every window width, as
REQ-007 asks ("a sort option by the filter textbox"), instead of being pushed to the far right (DEF-006).

## Acceptance criteria
```gherkin
Scenario: controls beside the filter in a wide window
  Given the Library in a window 1280, 1600, 1920 or 2560 px wide, in List and in Graph view
  Then the List/Graph switch and the sort (list only) follow the filter box with a small, constant gap

Scenario: phone width and other screens unchanged
  When the window is 390 px wide, or the owner opens Projects or a project (FilterBox without extra controls)
  Then the controls wrap under the filter as before, and those screens look as before

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Readable in both themes; no sideways page scroll.

## Out of scope
- The graph drawing (TSK-141); Compose's sort.

## Testing notes
- agents/tester/r06rc4-wide.mjs measures the gap between the filter box and the sort at the four widths.

## Release notes
- The Library's sort and List/Graph switch sit beside the filter in wide windows.

## Log
- 2026-11-17: from DEF-006 (rc.4 final testing). Defect round 1/3. Dispatched to worker.
- 2026-11-17: submission 60e133c. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — the sort is a child of FilterBox inside its role="search" row and wraps under the field at phone width (the layout I had to keep)
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — ViewSwitch (List/Graph, aria-pressed) sits in the same FilterBox row, and the sort shows with the list only (the driver measures both views)
  Wiki: also used wiki/pages/web-ui/checks/browser-check.md (stop Chrome by its --user-data-dir), wiki/pages/web-ui/checks/browser-drivers-0-6.md (the long --user-data-dir hang; nix develop -c node)
  Wiki: updated wiki/pages/web-ui/lineage/sorting.md (why the label doesn't grow, DEF-006, the driver), wiki/pages/web-ui/screens/shortcuts.md (FilterBox row: constant gap, wraps when narrow), wiki/pages/web-ui/checks/browser-drivers-0-6.md (rc.4 setup and wide driver, the expected numbers, how to set a short TMPDIR inside nix develop; covers now lists r06rc4-*)
  Wiki: cost ~10 min (I didn't read browser-drivers-0-6.md before my first run. Chrome hung on a profile under the worktree's tmp-task, which that page already warns about.)
- 2026-11-17: review round 1: PASS (suggestion: browser-drivers-0-6.md:28 hard-codes this host's sandbox folder; for the librarian). Merged into main; DEF-006 retest at the next final testing.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — SortChoice is a child of FilterBox inside its role="search" row and wraps under the field at phone width; I checked the fix keeps that.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — ViewSwitch (List/Graph, aria-pressed) is in the same FilterBox row and the sort shows with the list only; this is why the driver must measure both views.
  Wiki: also used wiki/pages/web-ui/checks/browser-drivers-0-6.md, wiki/guidelines.md, .claude/agents/worker.md (whether workers may add wiki descriptions outside scope)
  Wiki: saved ~5 min (lineage/graph.md: which selector belongs to the switch)
