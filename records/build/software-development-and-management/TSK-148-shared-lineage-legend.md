---
id: TSK-148
title: "Web UI: the graph's and the network's legends repeat each other"
status: completed
requirement: REQ-008
release: 0.6
milestone: 8
branch: task/TSK-148-shared-lineage-legend
depends_on: [TSK-146]
scope: [web/src/lib/graph/GraphLegend.svelte, web/src/lib/network/NetworkLegend.svelte, web/src/lib/lineage/legend/**, wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/network.md]
wiki:
  - wiki/pages/web-ui/lineage/graph-gotchas.md   # markers are defined where the lines are; legend samples use them
  - wiki/pages/web-ui/lineage/network.md   # the network legend and its markers (NetworkLines.svelte)
  - wiki/pages/web-ui/checks/ui-testing.md   # component tests
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-146 reviewer
approved_by: standing approval for corrections (Leader triage 2026-11-17; behaviour unchanged)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/graph.md   # the graph legend as built
- wiki/pages/web-ui/lineage/README.md   # where shared lineage pieces live

## Goal
`web/src/lib/network/NetworkLegend.svelte` (TSK-146) is a copy of `web/src/lib/graph/GraphLegend.svelte`: the same
markup, words and styles; only the arrowheads' marker ids and the last line differ. `.claude/rules/clean-code.md`
rule 17 ("Don't repeat logic"): a change to how a link, a fork, "not in the library" or a problem is explained must
now be made twice, and the two views can drift apart. TSK-146 could not share it, because `graph/` was outside its
scope. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: one legend for both views
  Given the Library's layered graph and its network
  When their legends are shown
  Then each says the same as before in the same look, with its own arrowheads and its own last line,
    the words of the shared lines live in one place, and the Vitest suite passes unchanged
```

## Constraints
- No change in what either view shows. CSP unchanged (no inline style).

## Out of scope
- Sharing anything else between the graph and the network.

## Testing notes
- The graph and network component tests; a look at both legends in both themes.

## Release notes
- (internal) The graph and network legends share one source.

## Log
- 2026-11-17: from proposed/lineage-legend-repeated.md (TSK-146 reviewer); triaged as a correction. References set by the Leader. Dispatched to worker (parallel with TSK-147; no shared code files).
- 2026-11-17: submission cd82dee. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the "Where it is" table lists `LibraryGraph.svelte`, `GraphLegend.svelte` as "The SVG and its legend". I updated that row without growing the page past 588 words.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — shared lineage pieces live in src/lib/lineage/ and are listed in its "Where it is" table, so the new component sits under lineage/legend/ and got a row there.
  Wiki: also used wiki/pages/web-ui/lineage/graph-gotchas.md (the legend samples use the view's own markers, so marker colours stay in the view)
  Wiki: updated wiki/pages/web-ui/lineage/graph.md, network.md, README.md, graph-gotchas.md
  Wiki: saved ~5 min (graph-gotchas.md, marker ownership)
- 2026-11-17: review round 1: PASS (suggestion: graph-gotchas.md:17 `../lineage/legend/` reads as a wiki path; nitpick: NetworkLines.svelte:4 comment; note: no test checks each legend's marker id). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — its "Where it is" table lists `LibraryGraph.svelte`, `GraphLegend.svelte` as "The SVG and its legend"; the updated row points to the shared legend, and the page's other rules are untouched.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — it covers `web/src/lib/lineage/**`, so the new `legend/LineageLegend.svelte` is described there and its new "Where it is" row is the right place.
  Wiki: also used wiki/pages/web-ui/lineage/graph-gotchas.md, wiki/pages/web-ui/lineage/network.md, .claude/rules/clean-code.md (rule 17), .claude/agents/worker.md (wiki description permission)
  Wiki: saved ~3 min (lineage/README.md, where shared lineage pieces live)
