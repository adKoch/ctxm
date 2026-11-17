---
id: TSK-139
title: "Docs: docs/web-ui.md describes the inherits sections, the sort and the graph"
status: completed
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-139-user-docs-lineage-sort-graph
depends_on: [TSK-137, TSK-138]
scope: [docs/web-ui.md]
wiki:
  - wiki/pages/web-ui/lineage/README.md   # the lineage in the UI as a whole: pill, "via", order, what each place shows
  - wiki/pages/web-ui/compose/README.md   # Compose's template list, where the sort also appears
  - wiki/pages/web-ui/screens/README.md   # the screens the guide walks through (Library, a template's page)
  - wiki/pages/development/wiki-pages.md   # form of the wiki pages, if a page needs a link to the docs
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-137 worker
  - TSK-138 worker and reviewer
approved_by: standing approval for corrections (Leader triage 2026-11-17; docs only, behaviour unchanged)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/sorting.md   # the three choices, the default, what the count includes, not remembered
- wiki/pages/web-ui/lineage/sections.md   # direct and indirect sections, their defaults, forked pill, "via"
- wiki/pages/web-ui/lineage/graph.md   # List / Graph switch: links, forks, bases on top, problems, missing templates, filter

## Goal
Since TSK-137 the Library (beside its filter) and Compose's template list have a *Sort templates* choice: name A–Z
(the default, not remembered across reloads), fewest inherited first, most inherited first. `docs/web-ui.md`, the
user's page, describes the Library's filter box (about line 24) but not the sort, which was outside TSK-137's scope.
A user reading the docs does not learn the sort exists or what its count includes (direct links, forked sources and
indirect links, each template once; an unreadable template counts 0 and sorts after the other 0s).

## Acceptance criteria
```gherkin
Scenario: the user docs describe the sort
  When the user reads docs/web-ui.md on the Library and Compose
  Then it names the three sort choices, the default, what the count includes and that the choice is not remembered
```

## Constraints
- Docs only; no behaviour change.

## Out of scope (replaced)
- The graph (TSK-138).

## Leader triage, 2026-11-17
Widened to the whole of 0.6's web UI change, since `docs/web-ui.md` describes none of it: the "Inherits directly
from" / "Inherits indirectly from" sections (open/closed by default, forked pill, "via"; TSK-132–136) and the
Library's List / Graph switch (TSK-138: links solid, forks dashed, bases on top, problems and missing templates
marked, filter dims). Added acceptance:

```gherkin
Scenario: the user docs describe the inherits sections and the graph
  When the user reads docs/web-ui.md on the Library and a template's page
  Then it describes the two sections and their defaults, the forked pill and "via",
  And the List / Graph switch and how to read the graph (links, forks, problems, missing templates, filter)
```
The "Out of scope" above no longer applies.

## Testing notes
- Read docs/web-ui.md against the running UI.

## Release notes
- The web UI guide covers the inherits sections, the sort and the graph.

## Log
- 2026-11-17: from proposed/user-docs-template-sort.md (TSK-137 worker); reviewer of TSK-138 noted the same gap. Triaged as a correction.
- 2026-11-17: references set by the librarian (8adf9c9). Dispatched to worker.
- 2026-11-17: submission 4be748f. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — an unreadable template (lineage null) counts 0 and sorts after the other 0s in both directions; each screen has its own choice, not remembered
  Wiki: must-read wiki/pages/web-ui/lineage/sections.md — direct section open at first, indirect closed at first, empty section left out, open state per card and not kept across reload
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — a missing template sits one row above the highest template naming it; the filter dims non-matching boxes and curves
  Wiki: also used wiki/pages/web-ui/lineage/README.md (where the sections appear on card vs page, "via", "(not in the library)", filter matches names only)
  Wiki: read wiki/pages/web-ui/compose/README.md (sort at head of the Templates card)
  Wiki: saved ~15 min (wiki/pages/web-ui/lineage/graph.md, sorting.md)
- 2026-11-17: review round 1: PASS (no findings). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — `lineage: null` counts 0 and sorts after the other 0s in both directions; Compose keeps its own choice, not carried over from the Library
  Wiki: must-read wiki/pages/web-ui/lineage/sections.md — direct section open at first, indirect closed at first; a section with nothing in it is left out; open state per card, not kept across a reload
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — a missing template (`inLibrary: false`) sits one row above the highest template naming it and is a non-focusable dashed div; the filter dims boxes and curves whose ends do not match
  Wiki: also used wiki/pages/web-ui/lineage/README.md (card vs page placement, broken link/loop shown on the page, filter matches names only)
  Wiki: saved ~10 min (wiki/pages/web-ui/lineage/graph.md, sorting.md)
