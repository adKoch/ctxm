---
id:
title: "Web UI: the graph's and the network's legends repeat each other"
status: proposed
requirement: REQ-008
release: 0.6
milestone:
branch:
depends_on: [TSK-146]
scope: [web/src/lib/graph/GraphLegend.svelte, web/src/lib/network/NetworkLegend.svelte, wiki/pages/web-ui/lineage/graph.md, wiki/pages/web-ui/lineage/network.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-146 reviewer
approved_by:
---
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
- (none: internal clean-up)
