---
id: TSK-137
title: "Web UI: sort templates by name or by how much they inherit (Library and Compose)"
status: submitted
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-137-sort-templates-by-inheritance
depends_on: []
scope: [web/src/lib/lineage/**, web/src/lib/sorting/**, web/src/lib/shell/FilterBox.svelte, web/src/views/LibraryScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/sort*.test.ts, web/tests/library-look.test.ts, web/tests/compose.test.ts, web/tests/find.test.ts, web/tests/helpers.ts, wiki/pages/web-ui/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-007 "Approve")
---
## Must read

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
