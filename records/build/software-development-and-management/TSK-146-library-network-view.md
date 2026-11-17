---
id: TSK-146
title: "Web UI: a force-directed network of the library (component, d3-force)"
status: working
requirement: REQ-008
release: 0.6
milestone: 8
branch: task/TSK-146-library-network-view
depends_on: []
scope: [web/src/lib/network/**, web/package.json, web/package-lock.json, THIRD-PARTY-NOTICES, scripts/notices/**, web/tests/network*.test.ts, wiki/pages/web-ui/lineage/network*.md, wiki/pages/development/packaging/**]
wiki:
  - wiki/pages/development/packaging/gotchas.md   # notices go stale on merge; regenerate after adding a dependency
  - wiki/pages/development/web-toolchain.md   # npm conventions, pinning, the lock file
  - wiki/pages/development/web-gotchas.md   # read-only store, new tracked files before nix develop
  - wiki/pages/web-ui/lineage/README.md   # the lineage the API answers and the forked pill
  - wiki/pages/web-ui/checks/browser-drivers.md   # Chrome drivers for the browser check of both themes, drag, keyboard
  - wiki/pages/web-ui/checks/ui-testing.md   # component tests in happy-dom
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub library
  - wiki/pages/web-ui/screens/look/README.md   # tokens, themes, contrast
  - wiki/pages/web-ui/lineage/sorting.md   # filter/sort conventions beside the views
  - wiki/pages/web-ui/contract.md   # CSP stays unchanged (bundled)
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-008 "Approve"; ADR-021)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # closest model: the layered graph (data, legend, forks dashed in accent, problems, filter)
- wiki/pages/web-ui/lineage/graph-gotchas.md   # CSP refuses inline style, focus ring, Enter in tests, the stub's edges
- wiki/pages/development/packaging/README.md   # THIRD-PARTY-NOTICES and the notices scripts a new npm dependency must pass
- wiki/pages/web-ui/checks/browser-drivers-0-6.md   # Chrome driver lessons of release 0.6 (token, user-data-dir, buttons)

## Goal
A component shows the library as a force-directed network, using d3-force, that opens the same way on every visit,
ready for TSK-147 to place on the Library screen (REQ-008 §2.3–2.4, §2a.4–2a.6; ADR-021).

## Acceptance criteria
```gherkin
Scenario: the network
  Given the API's template list for a library with a chain, a diamond, a fork and a missing link
  When the network is shown
  Then every template is drawn once, links solid and neutral with an arrowhead,
    forks dashed in the accent colour with "forked", and a legend says so in words

Scenario: the same picture every time
  When the network is shown twice for the same library
  Then the settled positions are the same, and a dragged template moves (with its neighbours) until the next reload

Scenario: opening, problems, filter, motion
  Then clicking a template, or Tab and Enter, opens its page
  And problems and "not in the library" are marked, and a filter dims the other templates
  And with reduced motion asked for, the settled picture shows without animation

Scenario: dependency and checks
  Then only d3-force and the packages it needs are added, pinned, with their licences in THIRD-PARTY-NOTICES
  And scripts/check.sh passes
```

## Constraints
- ADR-021: d3-force only, bundled (CSP unchanged), not the rest of d3; the layered graph stays hand-written.
- No API change. Kind never by colour alone; contrast in both themes. Fits the width; scrolls inside its own area.
- Do not change LibraryScreen.svelte or the view switch (TSK-147 wires it in).

## Out of scope
- The outline (TSK-145); zoom and panning; remembering dragged positions.

## Testing notes
- Component tests with the stub; a browser check of both themes, drag, keyboard and reduced motion.

## Release notes
- (with TSK-147) The Library can show a force-directed network of how templates link and fork.

## Log
- 2026-11-17: references set by the librarian (931adbc). Dispatched to worker (parallel with the other component task).
