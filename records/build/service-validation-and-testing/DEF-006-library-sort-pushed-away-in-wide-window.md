---
id: DEF-006
title: In a wide window the Library's sort and List/Graph switch are pushed far from the filter box
status: closed
task: TSK-140
found_by: final testing 0.6 rc.4 (tester), 2026-11-17
severity: minor
release: 0.6
---
## Incident (ISO/IEC/IEEE 29119-3)
Defect: TSK-137
Scenario violated: sort control next to the Library's filter (Goal: "Next to the Library's filter")
Steps: serve a library with 18 templates and open the Library in a wide window (1280, 1600, 1920 and 2560 px wide). Measure the gap between the filter box and the "Sort templates" label. Screenshots: lib-1280-light-list.png and lib-1920-list.png.
Expected: the sort sits right next to the filter box.
Actual: the filter box stays about 400 px wide and the List/Graph switch and the sort are pushed to the right edge. The gap is 252 px at 1280, 572 px at 1600, 892 px at 1920 and 1532 px at 2560. On the Graph view the List/Graph switch is pushed away the same way. At phone width (390 px) it wraps correctly under the filter.
Severity: minor
Evidence: /tmp/claude-1000/-home-adam-projects-context-manager/ea4ddd34-338b-4cec-bf62-e34c98968073/scratchpad/shots/lib-1920-list.png; output of agents/tester/r06rc4-wide.mjs

## Log
- 2026-11-17: filed by the Leader from the 0.6 rc.4 final testing report (tester, main 91cf771), verbatim. Fix task TSK-140, defect round 1/3.
- 2026-11-17: fixed by TSK-140 (merged after review PASS); retest at the next final testing.
- 2026-11-17: retest at 0.6 rc.4 final testing round 2 (895f318) passed. Closed.
