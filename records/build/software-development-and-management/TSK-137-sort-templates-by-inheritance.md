---
id: TSK-137
title: "Web UI: sort templates by name or by how much they inherit (Library and Compose)"
status: completed
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-137-sort-templates-by-inheritance
depends_on: []
scope: [web/src/lib/lineage/**, web/src/lib/sorting/**, web/src/lib/shell/FilterBox.svelte, web/src/views/LibraryScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/sort*.test.ts, web/tests/library-look.test.ts, web/tests/compose.test.ts, web/tests/find.test.ts, web/tests/helpers.ts, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look/README.md   # tokens, themes, Button/Badge: the sort control must be readable in both themes
  - wiki/pages/web-ui/screens/shortcuts.md   # keyboard use of controls next to the filter
  - wiki/pages/web-ui/screens/look/wrapping.md   # names wrap anywhere; phone width without sideways scroll
  - wiki/pages/core/library/lineage.md   # what the lineage answer lists and in what order (the count's source)
  - wiki/pages/web-ui/checks/stub-and-tests.md   # stub and test helpers for the sort tests
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # how the 0.6 library is set up and driven in Chrome (tester)
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-007 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/README.md   # closest model: the lineage answer in the UI, its kinds, and the Library filter (names only)
- wiki/pages/web-ui/screens/screens-0-2/README.md   # the Library screen's cards and header, where the sort goes
- wiki/pages/web-ui/compose/README.md   # Compose's template list, which gets the same sort

## Goal
Next to the Library's filter, and on Compose's template list, the owner can sort templates by name (A–Z, the
default), by fewest inherited first, or by most inherited first, where a template's count is everything it inherits
from: direct links, forked sources and indirect links (REQ-007 §2.2–2.3, §2a.1–2a.3, §5).

## Acceptance criteria
```gherkin
Scenario: sort by how much a template inherits
  Given agents-base inherits from nothing, agents-metawork links agents-base,
    and coding links agents-metawork (so it inherits from 2)
  When the owner picks "fewest inherited first" next to the Library's filter
  Then agents-base (0) comes before agents-metawork (1), which comes before coding (2)
  And "most inherited first" gives the reverse, ties sorted by name

Scenario: forked sources count
  Given a template forked from two templates that links one more, which links one other
  Then its count is 4

Scenario: sort and filter together, default unchanged
  When the owner opens the Library
  Then the templates are sorted by name, as today
  And a filter keeps the chosen sort, and a reload goes back to name

Scenario: Compose's template list
  When the owner opens Compose and picks "fewest inherited first" for its template list
  Then the list is in the same order as the Library's for that choice

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No API change; the count comes from the lineage the API returns (REQ-007 §3).
- A template whose `template.toml` cannot be read counts as 0 and sorts after the other templates with 0.
- The sort control can be used by keyboard and is readable in both themes and at phone width.
- The Library's graph view is TSK-138; this task leaves room for it but does not build it.

## Out of scope
- The graph; remembering the sort across reloads; sorting projects.

## Testing notes
- Open the Library and Compose for a library with a chain, a diamond, a fork and a broken template; switch the sort,
  filter, reload.

## Release notes
- Templates can be sorted by how much they inherit, next to the Library's filter and in Compose.

## Log
- 2026-11-17: references set by the librarian (dd66ef0). Dispatched to worker on task/TSK-137-sort-templates-by-inheritance.
- 2026-11-17: submission 13822fe. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — the UI never works out a lineage itself; it only uses the answer's ancestors, so the count is taken from `lineage.ancestors`
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — Library cards are `Card`s labelled "template <shown>" in `.templates`, with the filter above them; the sort went beside it
  Wiki: must-read wiki/pages/web-ui/compose/README.md — Compose's template list is the "Templates" card with Add buttons (`.available`), no filter
  Wiki: also used wiki/pages/web-ui/screens/shortcuts.md, wiki/pages/core/library/lineage.md, wiki/pages/web-ui/checks/stub-and-tests.md (linkedStub, recordingClient), wiki/pages/web-ui/screens/look/README.md
  Wiki: created wiki/pages/web-ui/lineage/sorting.md
  Wiki: updated wiki/pages/web-ui/lineage/README.md, wiki/pages/web-ui/README.md, wiki/pages/web-ui/compose/README.md, wiki/pages/web-ui/screens/screens-0-2/README.md, wiki/pages/web-ui/screens/shortcuts.md
  Wiki: missing the happy-dom `:checked` / Svelte select `bind:value` gotcha (now in sorting.md)
  Wiki: saved ~10 min (checks/stub-and-tests.md, linkedStub) | cost ~5 min (why select picks did not take effect in tests)
  Proposed: records/build/software-development-and-management/proposed/user-docs-template-sort.md
- 2026-11-17: review round 1: PASS (suggestion: FilterBox gap between filter field and sort in a wide window; check at the milestone test). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — the UI never works out a lineage itself and only groups the answer's ancestors, so the count must come from `lineage.ancestors` (verified in inherited.ts)
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — Library cards are `Card`s in `.templates` under the filter; the sort sits in the filter row and the cards keep their shape
  Wiki: must-read wiki/pages/web-ui/compose/README.md — Compose's template list is the "Templates" card with Add buttons (`.available`) and no filter, so the sort heads that card
  Wiki: also used wiki/pages/core/library/lineage.md (a template is listed once per kind; forked sources are recorded, not walked, so counting distinct `template.raw` is right), wiki/pages/web-ui/screens/shortcuts.md (`TYPED_IN` includes `select`)
  Wiki: missing whether the server's `listTemplates` order is sorted, and by what (I found it in crates/library-git/src/library.rs:154; the api-contract page does not say)
  Wiki: saved ~5 min (core/library/lineage.md) | cost ~3 min (the server's list order for templates)
