---
id: TSK-146
title: "Web UI: a force-directed network of the library (component, d3-force)"
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-11-17: submission 1f1f656. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the model and marks: one node per raw name, missing templates as nodes, links neutral, forks dashed in --badge-accent-text with "forked", filter dims via showsFilter; reused libraryGraph and relationsOf as-is
  Wiki: must-read wiki/pages/web-ui/lineage/graph-gotchas.md — no inline style (CSP), so boxes are foreignObjects placed by SVG attributes and the SVG sized by width/height attributes; focus ring outline-offset -3px; happy-dom does not turn Enter into a click, so Enter was checked in Chrome
  Wiki: must-read wiki/pages/development/packaging/README.md — render.mjs takes every non-dev lock entry's license file from CTXM_WEB_NODE_MODULES, so scripts/notices.sh after the lock change was enough (4 ISC entries, 41→45 packages)
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — a short --user-data-dir via TMPDIR=$(mktemp -d /tmp/…) inside nix develop -c, node only through nix develop
  Wiki: also used wiki/pages/development/web-toolchain.md, wiki/pages/development/web-gotchas.md, wiki/pages/development/packaging/gotchas.md, docs/web-ui.md (npm install --package-lock-only via nix develop)
  Wiki: created wiki/pages/web-ui/lineage/network.md, wiki/pages/web-ui/lineage/network-gotchas.md
  Wiki: updated wiki/pages/web-ui/lineage/README.md, wiki/pages/development/web-toolchain.md
  Wiki: saved ~15 min (graph-gotchas.md, browser-drivers-0-6.md)
  Dependency: d3-force 3.0.0 (exact) with d3-dispatch 3.0.2, d3-quadtree 3.0.2, d3-timer 3.0.2 — the force simulation of the network view, as decided in ADR-021 — alternatives: a hand-written simulation (not chosen by the owner); @types/d3-force not added (local declaration instead) — 3 transitive deps, all ISC, no install scripts, registry.npmjs.org with integrity; notices regenerated; not in the bundle until TSK-147 imports the component
- 2026-11-17: review round 1: CHANGES REQUESTED (1 blocking: LibraryNetwork.svelte 206 lines, over the 200-line limit). Back to worker, review round 1/3.
  Dependency: d3-force 3.0.0 (exact) with d3-dispatch 3.0.2, d3-quadtree 3.0.2, d3-timer 3.0.2 — accepted — the owner chose it in ADR-021 over a hand-written simulation. It is a small module from a widely used project that changes rarely; all four packages are ISC; there are only 3 transitive packages, all the ones ADR-021 names; no install scripts; pinned in package.json and the lock with integrity; the notices are regenerated. Bundle cost is a few tens of KB, as ADR-021 says, and only once TSK-147 imports the component. Not adding @types/d3-force (a small local d3-force.d.ts instead) keeps to ADR-021 decision 1.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the model drops self-edges and repeats, one node per raw name; so networkLines never sees a zero-length self-loop and the `{#each}` keys from/to/kind are unique
  Wiki: must-read wiki/pages/web-ui/lineage/graph-gotchas.md — no inline style (CSP): checked that boxes are placed by foreignObject x/y attributes and the SVG is sized by width/height attributes
  Wiki: must-read wiki/pages/development/packaging/README.md — check-notices takes every non-dev lock entry; confirmed the four ISC entries appear and check-notices passes
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — a short TMPDIR for the Chrome user-data-dir; the worker's Chrome check follows it (no browser run is needed from the reviewer, minimal tier)
  Wiki: read wiki/guidelines.md (one README line per item, at most 10 items per folder), wiki/pages/development/web-toolchain.md
  Wiki: also used .claude/rules/clean-code.md, records/design/architecture-management/ADR-021-d3-force-for-network-view.md, proposed/app-svelte-file-size.md (precedent for the 200-line limit)
  Wiki: missing the 200-line file limit and its exception marking in a web-ui page a Svelte worker would read (it is only in .claude/rules and in passing in library-gotchas.md)
  Wiki: saved ~5 min (graph.md: self-edges are dropped, so no edge case to chase)
  Proposed: records/build/software-development-and-management/proposed/lineage-legend-repeated.md
- 2026-11-17: round-1 fixes submitted, e3651ec. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the network keeps the layered graph's marks (neutral link arrow, dashed accent fork with "forked"); the split only moved them, it did not change them
  Wiki: must-read wiki/pages/web-ui/lineage/graph-gotchas.md — the marker colours are set where the markers are defined, and the legend's samples use those markers; that is now NetworkLines.svelte, which is why the legend's comment changed
  Wiki: must-read wiki/pages/development/packaging/README.md — no dependency change this round, and check-notices stays ok
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — the short TMPDIR under /tmp for the Chrome profile, with node run through nix develop
  Wiki: updated wiki/pages/web-ui/lineage/network.md (the file table names NetworkLines.svelte; a line saying why the SVG is not centred)
  Wiki: saved ~5 min (network.md, my own page from round 0)
- 2026-11-17: review round 2: PASS. Merged into main.
  Dependency: d3-force 3.0.0 (exact) with d3-dispatch 3.0.2, d3-quadtree 3.0.2, d3-timer 3.0.2 — accepted — the same as in round 1. The lock and notices did not change this round.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the network keeps the graph's marks (a neutral link arrow, a dashed accent fork with "forked"); I checked that the split left them as they were
  Wiki: must-read wiki/pages/web-ui/lineage/graph-gotchas.md — no inline style (CSP): NetworkLines sets everything through SVG attributes and scoped CSS
  Wiki: must-read wiki/pages/development/packaging/README.md — no change to the lock this round; check-notices stays ok
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — the worker's Chrome re-check used the short TMPDIR and stopped its processes by PID; the reviewer's tier is minimal, so I ran no browser
  Wiki: read wiki/pages/web-ui/lineage/network.md (updated)
  Wiki: saved ~5 min (network.md: its file table pointed straight at the moved code)
  Proposed: records/build/software-development-and-management/proposed/lineage-legend-repeated.md (filed in round 1, still open)
