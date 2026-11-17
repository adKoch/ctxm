---
id: TSK-145
title: "Web UI: an indented outline of the library (component)"
status: working
requirement: REQ-008
release: 0.6
milestone: 8
branch: task/TSK-145-library-outline-view
depends_on: []
scope: [web/src/lib/outline/**, web/tests/outline*.test.ts, wiki/pages/web-ui/lineage/outline*.md, wiki/pages/web-ui/lineage/README.md]
wiki:
  - wiki/pages/web-ui/lineage/graph-gotchas.md   # CSP (no inline style), focus ring, Enter in tests, the stub's edges
  - wiki/pages/web-ui/lineage/sections.md   # how lineage lines are grouped and toggled (fold state)
  - wiki/pages/web-ui/lineage/tests.md   # colour and component checks for lineage
  - wiki/pages/web-ui/checks/ui-testing.md   # component tests in happy-dom, clicking by text
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub library the tests use
  - wiki/pages/web-ui/screens/look/README.md   # tokens, themes, badge tones (forked pill), both themes
  - wiki/pages/web-ui/screens/look/wrapping.md   # long names wrap, phone width
  - wiki/pages/core/library/lineage.md   # what the lineage answer holds (order, missing, loop problem)
  - wiki/pages/web-ui/contract.md   # the page's CSP
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-008 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # closest model: the Library's graph component built from the API's lineages, with problems, loops, filter
- wiki/pages/web-ui/lineage/README.md   # the lineage the API answers, kinds and the forked pill; you add outline pages here
- wiki/pages/web-ui/lineage/sorting.md   # the sort choice the outline must follow

## Goal
A component shows the library as an indented outline of who inherits from whom, ready for TSK-147 to place on the
Library screen (REQ-008 §2a.1–2a.3).

## Acceptance criteria
```gherkin
Scenario: the outline's shape
  Given ctxm is a base, agents-base links ctxm, agents-metawork links agents-base, coding links agents-metawork,
    and a template is forked from coding
  When the outline is shown with the API's template list
  Then ctxm is a root with agents-base under it, agents-metawork under that, coding under that,
    and the forked template under coding with its "forked" pill
  And a template linking two templates appears under both, the second marked "also under …"

Scenario: folding and opening
  When the owner folds coding
  Then what is under it is hidden, and unfolding shows it again; everything starts unfolded
  And a template's name opens its page by click or by Tab and Enter

Scenario: order, problems and filter
  Given a sort choice, a template linking a missing template, a link loop, and a filter
  Then children follow the sort choice, the missing template shows "not in the library",
    the loop is shown once with its problem, and only matching templates show, each with its path from its base

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No API change; the outline uses the lineage the API returns. Kind never by colour alone.
- Readable in both themes and at phone width; long names wrap.
- Do not change LibraryScreen.svelte or the view switch (TSK-147 wires it in).

## Out of scope
- The network view (TSK-146); the switch.

## Testing notes
- Component tests with the stub library: chain, two parents, fork, missing link, loop, filter, sort.

## Release notes
- (with TSK-147) The Library can show an indented outline of how templates inherit.

## Log
- 2026-11-17: references set by the librarian (931adbc). Dispatched to worker (parallel with the other component task).
