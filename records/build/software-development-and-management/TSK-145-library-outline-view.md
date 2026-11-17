---
id: TSK-145
title: "Web UI: an indented outline of the library (component)"
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-11-17: submission ea6fec8. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the graph's model uses each lineage's direct and forked ancestors, and a missing ancestor becomes a node whose `inLibrary` is the ancestor's flag; I followed the same approach, and the problem is the summary's own, else `lineage.problem`.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — `KIND_PILLS.forked` (accent tone, word "forked") is the only pill; I used it for forked lines and added an outline row to the item table.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — `sortedTemplates` and `compareNames` give the order; I rank siblings by a template's index in `sortedTemplates`.
  Wiki: read wiki/pages/web-ui/lineage/graph-gotchas.md, wiki/pages/web-ui/lineage/sections.md (toggle markup: ▸/▾ `::before` with empty alt text, aria-expanded), wiki/pages/web-ui/lineage/tests.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/web-ui/checks/stub-and-tests.md (deleteOnDisk for a missing link, compose copies links), wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/screens/look/wrapping.md, wiki/pages/core/library/lineage.md (self-links and loop back-links are left out of ancestors)
  Wiki: created wiki/pages/web-ui/lineage/outline.md
  Wiki: updated wiki/pages/web-ui/lineage/README.md
  Wiki: saved ~10 min (graph.md and sections.md: the model approach and the toggle markup were ready to reuse)
  Wiki: cost ~5 min (scoped CSS between instances of the same recursive component; Biome flagging a recursive snippet's parameter as unused; both now in outline.md's Gotchas)
- 2026-11-17: review round 1: PASS with issue 1 (non-blocking: with a loop plus a template linking outside it, roots are re-sorted after the walk, so an "also under …" line can come before the full line; breaks scenario 1 in that edge case). Leader: fix it in this task before merging; back to worker.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the graph's model turns a missing ancestor into a node whose `inLibrary` is the ancestor's own flag, and the problem is the summary's own, else `lineage.problem`; I checked that `outlineTemplates` does the same.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — `KIND_PILLS.forked` (accent, word "forked") is the only kind pill; the outline uses it for forked lines, and the new item row follows the table's form.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — `sortedTemplates` breaks ties by `compareNames` on raw names, and `fewest` is the default; I used this to check that `ranks` follows the sort choice and to build the default-sort case in finding 1.
  Wiki: read wiki/pages/web-ui/lineage/outline.md (new), wiki/pages/web-ui/lineage/graph.md (loop and problem rules)
  Wiki: saved ~5 min (graph.md: the loop and problem conventions made the model easy to check)
  Wiki: cost ~5 min (how to run a single Vitest file from the host and see its output; saved in /home/adam/projects/context-manager/agents/reviewer/vitest-probe.md)
- 2026-11-17: round-1 fixes submitted, 095b5ad. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the graph orders rows by walking in name order, which is where I saw that walk order and reading order can differ.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — unchanged in this round; the outline row added in ea6fec8 still holds.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — roots, loop roots included, follow `sortedTemplates`' order through `ranks`.
  Wiki: updated wiki/pages/web-ui/lineage/outline.md (the loop paragraph now says roots are walked again in sort order and why; the table row has its path prefix)
  Wiki: saved ~0 min | cost ~0 min
- 2026-11-17: review round 2: PASS (no findings). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/graph.md — the graph's rows come from a walk in name order, where a link back to the template being walked is skipped; I used this to check the outline's loop handling against it.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — `KIND_PILLS.forked` is the only kind pill, and its outline row from ea6fec8 is unchanged and still right.
  Wiki: must-read wiki/pages/web-ui/lineage/sorting.md — the default sort is `fewest`. That order puts a loop's root ahead of a missing root, which is the case the new test covers.
  Wiki: read wiki/pages/web-ui/lineage/outline.md (updated)
  Wiki: saved ~0 min | cost ~0 min
