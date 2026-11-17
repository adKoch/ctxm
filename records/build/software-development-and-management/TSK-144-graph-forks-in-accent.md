---
id: TSK-144
title: "Web UI: fork lines in the Library graph use the accent colour"
status: completed
requirement: REQ-007
release: 0.6
milestone: 7
branch: task/TSK-144-graph-forks-in-accent
depends_on: []
scope: [web/src/lib/graph/**, web/tests/graph*.test.ts, web/tests/ui-contrast.test.ts, web/src/lib/ui/tokens.css, docs/web-ui.md, wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/graph-gotchas.md, wiki/pages/web-ui/screens/look/**]
wiki:
  - wiki/pages/web-ui/lineage/README.md   # the forked pill's accent tone, which the fork lines should match
  - wiki/pages/web-ui/checks/browser-check.md   # checking both themes in Chrome
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-007 amendment 1: "Yes, forks in accent (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # the graph as built: lines, arrowheads, labels, legend
- wiki/pages/web-ui/screens/look/README.md   # tokens, contrast pairs; a colour used for lines needs both themes checked
- wiki/pages/web-ui/checks/browser-drivers-0-6.md   # r06rc4-ui.mjs and screenshots; short TMPDIR for Chrome

## Goal
In the Library graph, fork lines, their arrowheads and "forked" labels are drawn in the same accent colour as the
"forked" pill on cards and pages, while link lines stay neutral, so the two kinds are easier to tell apart at a
glance (REQ-007 amendment 1.2).

## Acceptance criteria
```gherkin
Scenario: forks in accent, links neutral
  When the owner opens the Library as Graph
  Then fork lines, their arrowheads and "forked" labels use the forked pill's accent colour
  And link lines keep their neutral colour, and the legend shows both the same way

Scenario: never colour alone, readable in both themes
  Then forks are still dashed with an open arrowhead and the word "forked"
  And the fork colour has enough contrast against the background in light and dark (at least 3:1 for lines)

Scenario: everything else unchanged
  Then the graph is as in rc.4: no line behind a box, filter dims (including fork lines), keyboard and click open

Scenario: docs and checks
  Then docs/web-ui.md says forks are drawn in the accent colour, and scripts/check.sh passes
```

## Constraints
- No new colour unless the existing accent fails contrast for lines; a new token needs both themes and a contrast test.
- No API change; no new dependency.

## Out of scope
- The sort (TSK-143); colouring indirect chains.

## Testing notes
- Open the graph in both themes at 1280 and 2560 px; compare the fork colour with the forked pill.

## Release notes
- Fork lines in the Library graph are drawn in the same colour as the "forked" pill.

## Log
- 2026-11-17: from REQ-007 amendment 1 (rc.4 change request). References set by the Leader. Dispatched to worker.
- 2026-11-17: submission b3913ad. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the edges are drawn in LibraryGraph.svelte with the arrowheads as shared markers, and the legend reuses those markers, so changing a marker's colour once covers the legend's arrowheads too
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — a colour used for lines needs its pair in tests/ui-contrast.test.ts in both themes (3:1 for non-text, 4.5:1 for text), and components use var(--...) only
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — run the drivers as nix develop -c node with a short TMPDIR under /tmp and the setup scripts via bash; used for r06rc4-ui.mjs and r06rc4-scrolled.mjs
  Wiki: read wiki/pages/web-ui/lineage/README.md (the forked pill is the accent tone, KIND_PILLS)
  Wiki: updated wiki/pages/web-ui/lineage/graph.md (forks drawn in accent, links neutral)
  Wiki: updated wiki/pages/web-ui/lineage/graph-gotchas.md (which tokens colour which lines, the contrast pairs, the legend's markers are shared)
  Wiki: updated wiki/pages/web-ui/screens/look/README.md (the graph's fork lines use the accent, and the contrast test also covers the graph's lines)
  Wiki: saved ~10 min (browser-drivers-0-6.md: short TMPDIR, the order of the setup scripts, nix develop -c node)
- 2026-11-17: review round 1: PASS (suggestion: graph-gotchas.md covers: lacks GraphLegend.svelte; nitpick: look/README.md reviewed: date). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the edges and the shared arrowhead markers are drawn in LibraryGraph.svelte and the legend reuses those markers, so a marker's colour only needs changing there
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — a colour used for lines needs its pair in tests/ui-contrast.test.ts in both themes (3:1 for non-text, 4.5:1 for text); components use var(--...) only
  Wiki: must-read wiki/pages/web-ui/checks/browser-drivers-0-6.md — r06rc4-ui.mjs is the rc.4 UI driver (Chrome, both themes, line behind a box, sideways scroll, CSP); I relied on the worker's run of it and did not rerun it (the full tier is the tester's)
  Wiki: read wiki/guidelines.md (page header fields), wiki/pages/web-ui/lineage/graph-gotchas.md
  Wiki: saved ~5 min (graph.md: the legend's arrowheads are the graph's markers, so I did not need to look for a second marker definition)
