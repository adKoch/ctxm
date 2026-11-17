---
id: TSK-138
title: "Web UI: a graph of the whole library on the Library screen"
status: working
requirement: REQ-007
release: 0.6
milestone: 6
branch: task/TSK-138-library-graph
depends_on: [TSK-137]
scope: [web/src/lib/graph/**, web/src/views/LibraryScreen.svelte, web/tests/graph*.test.ts, web/tests/helpers.ts, web/stub/**, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look/README.md   # tokens, themes, contrast pairs: a new colour needs both themes and a contrast test
  - wiki/pages/core/library/lineage.md   # missing sources, loops and the problem field the graph must show
  - wiki/pages/web-ui/lineage/sections.md   # how the lineage kinds are told apart in text
  - wiki/pages/web-ui/screens/shortcuts.md   # keyboard use: Tab and Enter on nodes
  - wiki/pages/web-ui/screens/look/wrapping.md   # names wrap anywhere; phone width without sideways scroll
  - wiki/pages/web-ui/screens/look/gotchas.md   # dark mode and stylesheet gotchas
  - wiki/pages/server/api-contract.md   # the lineage fields the graph draws (no API change)
  - wiki/pages/web-ui/checks/browser-check.md   # driving Chrome for the theme and phone-width checks
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-007 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/README.md   # closest model: the lineage answer in the UI (kinds, missing sources, problems)
- wiki/pages/web-ui/screens/screens-0-2/README.md   # the Library screen the graph is added to

[worker, reviewer]
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub (web/stub) and test helpers the graph tests use

[tester]
- wiki/pages/web-ui/checks/browser-drivers-0-6.md   # how the 0.6 library is set up and driven in Chrome

## Goal
The Library screen can switch to a graph of all templates: each template once, arrows for links, a different and
labelled line for forks, bases at the top, so the owner sees the library's relations at a glance (REQ-007 §2.4,
§2a.4–2a.6).

## Acceptance criteria
```gherkin
Scenario: the graph
  Given agents-base inherits from nothing, agents-metawork links agents-base, coding links agents-metawork,
    and a template is forked from coding
  When the owner switches the Library to Graph
  Then every template is drawn once, with an arrow for each link and a different, labelled line for each fork
  And bases are in the top row, and each template is below everything it inherits from

Scenario: opening a template from the graph
  When the owner clicks a node, or reaches it with Tab and presses Enter
  Then that template's page opens

Scenario: problems and the filter
  Given a template linking a missing template, a template in a link loop, and the filter set to "agents"
  Then the missing template is shown as "not in the library", the template with the loop is marked
  And templates not matching "agents" are dimmed

Scenario: back to the list, both themes, phone width
  When the owner switches back to the list, changes theme, or narrows the window to phone width
  Then the list is as before, the graph is readable in both themes, and the page does not scroll sideways

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No API change (REQ-007 §3). Forks and links are told apart by line style and a legend, never by colour alone.
- No new library dependency; if the drawing cannot be kept simple without one, stop and report it (REQ-007 §2a.5).
- The graph may scroll inside its own area.

## Out of scope
- A graph on the template page; editing links from the graph; remembering list/graph across reloads.

## Testing notes
- Open the graph for a library with a chain, a diamond, a fork with a deleted source, a missing link and a loop;
  click and use the keyboard; filter; switch themes; narrow to phone width.

## Release notes
- The Library can show a graph of how all templates link and fork.

## Log
- 2026-11-17: TSK-137 merged a14ae36. Dispatched to worker on task/TSK-138-library-graph.
