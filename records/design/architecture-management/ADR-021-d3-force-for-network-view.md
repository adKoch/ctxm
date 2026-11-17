---
id: ADR-021
title: The web UI may use d3-force for the library network view
status: accepted
date: 2026-11-17
deciders: adam koc (owner)
amends: REQ-007 §2a.5 ("No new library dependency for the graph unless…") for the network view only
---
## Context
REQ-008 adds a force-directed network view of the library. A force layout needs a physics simulation (repulsion
between boxes, springs along links, collision). REQ-007 §2a.5 kept the layered graph free of new dependencies, and
it is hand-written SVG. The owner was asked how the network should get its simulation.

## Decision
The owner on 2026-11-17 chose "Add d3-force (Recommended)": "A small, widely used library (only the force module, not
all of d3). Less code of our own to maintain." Not chosen: a hand-written simulation.

1. **Only `d3-force`** joins the page as a runtime dependency, with the packages it needs (`d3-dispatch`,
   `d3-quadtree`, `d3-timer`). Not the whole of d3, not d3's drawing modules: the view draws its own SVG, like the
   layered graph.
2. **Pinned** in `web/package.json` and the lock file; bundled into the page and served by ctxm, so the CSP is
   unchanged (nothing loaded from outside).
3. **Notices:** the packages and their licences (ISC) appear in `THIRD-PARTY-NOTICES`, and `check-notices` covers them.
4. **The same picture every visit** (REQ-008 §2.4): the simulation starts from a fixed, seeded layout, so the same
   library gives the same network.
5. The layered graph (REQ-007) stays hand-written; this decision does not open the door to d3 elsewhere.

## Consequences
- The page grows by the force module, a few tens of KB before compression.
- One more dependency to keep up to date; it is small and changes rarely.
- A later wish for zoom or panning would be a new decision (d3-zoom is not included).
