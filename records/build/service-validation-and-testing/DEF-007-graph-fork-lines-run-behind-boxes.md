---
id: DEF-007
title: In the Library graph, fork lines that span rows run behind other boxes and read as the wrong template's fork
status: closed
task: TSK-141
found_by: final testing 0.6 rc.4 (tester), 2026-11-17
severity: minor
release: 0.6
---
## Incident (ISO/IEC/IEEE 29119-3)
Defect: TSK-138
Scenario violated: "the graph", a different, labelled line for each fork; each template drawn once, readable
Steps: open the Library as Graph in a window wide enough to show everything (2560 px, light theme; dark is the same). The library has `forklink`, forked from `src-a` and `plain`, and linking `agents-metawork`, and a `dangling` template one row above it. Screenshot: graph-2560-light.png.
Expected: each fork line can be followed from its template to its source.
Actual: the two dashed fork lines from `forklink` to `plain` and `src-a` run behind the `dangling` and `forked` boxes. The one to `plain` comes out at the top of `dangling`, so it reads as `dangling` forked from `plain`. Boxes are drawn over lines, so the line cannot be followed. The wiki (graph.md) already notes that curves spanning several rows can pass behind a box.
Severity: minor
Evidence: shots/graph-2560-light.png and shots/graph-2560-dark.png in the same scratchpad folder (/tmp/claude-1000/-home-adam-projects-context-manager/ea4ddd34-338b-4cec-bf62-e34c98968073/scratchpad/shots/)

## Log
- 2026-11-17: filed by the Leader from the 0.6 rc.4 final testing report (tester, main 91cf771), verbatim. Fix task TSK-141, defect round 1/3.
- 2026-11-17: fixed by TSK-141 (merged after review PASS); retest at the next final testing.
- 2026-11-17: retest at 0.6 rc.4 final testing round 2 (895f318) passed. Closed.
