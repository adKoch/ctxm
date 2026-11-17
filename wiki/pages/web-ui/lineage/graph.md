---
covers: [web/src/lib/graph/**, web/tests/graph.test.ts, web/tests/graph-screen.test.ts]
reviewed: 2026-11-17
---
# The Library's graph

The Library switches between its cards and a graph of the whole library: a box per template, a solid arrow per link,
a dashed line labelled "forked" per fork, bases on top (REQ-007 §2.4, §2a.4–2a.6; TSK-138), drawn from the lineages
`listTemplates` already answers, with no library and no API change.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/graph/model.ts` | `libraryGraph(templates)`: one node per raw name; per ancestor of each lineage one edge (direct: link, forked: fork, indirect: a link from its `via`; forks are never walked), repeats and self-edges dropped. A name no template lists becomes a node whose `inLibrary` is the ancestor's own flag |
| `src/lib/graph/rows.ts` | `placed`: each node's row and column (below) |
| `src/lib/graph/drawing.ts` | Pixels: fixed boxes (176 × 68), rows centred, a cubic curve per edge; a fork beside a link of the same two templates is moved aside |
| `src/lib/graph/relations.ts` | A box's lines in words ("links a; forked from b; problem: …"), its `aria-describedby` |
| `LibraryGraph.svelte`, `GraphLegend.svelte` | The SVG and its legend |
| `ViewSwitch.svelte` | *List* / *Graph* (`aria-pressed`) in the `FilterBox` row; the sort shows only with the list |

## Rows and columns
- Row 0 holds the templates that inherit from nothing in the graph; every other template sits one row below the
  lowest template it inherits from, so it is below all of them.
- A link loop cannot be ordered so: walking in name order, the link back to a template being walked is not counted
  for the rows; it is still drawn (two curves between `a` and `b`).
- A missing template (`inLibrary: false`) is no base: it sits one row above the highest template naming it. In the
  top row its curve crossed every row between and passed behind other boxes, and a fork's label then sat between two
  unrelated boxes.
- Columns: the top row by name (`compareNames`), each row below by the mean column of its parents, then by name.
  Curves spanning several rows can still pass behind a box; boxes are drawn over curves.

## What a box shows
- A template is a native `button` (Tab, Enter, click open its page through `context.open`); its name is `Shown`
  wrapping anywhere, clamped to two lines, the whole name and the problem in its `title`.
- `problem` (the summary's own, else `lineage.problem`: a missing link, a loop) gives a red border and a `problem`
  badge. In a loop every template on it, and every template linking into it, has the problem.
- A missing template is a dashed `div`, not focusable, saying "not in the library".
- The filter (`showsFilter`, as the list) dims boxes and curves whose ends do not match (`opacity`); the dimmed
  text is meant to recede, so it is not held to 4.5:1.

Gotchas (no inline style, colours, the focus ring, keyboard tests, the stub): `graph-gotchas.md`.
