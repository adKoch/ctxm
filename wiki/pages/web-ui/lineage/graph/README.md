---
covers: [web/src/lib/graph/**, web/tests/graph.test.ts, web/tests/graph-lines.test.ts, web/tests/graph-screen.test.ts]
reviewed: 2026-11-17
---
# The Library's graph

The Library switches between its cards and a graph of the whole library: a box per template, a solid arrow per link,
a dashed line labelled "forked" per fork in the `forked` pill's accent colour (amendment 1.2, TSK-144; links stay
neutral grey), bases on top (REQ-007 §2.4, §2a.4–2a.6; TSK-138), drawn from the lineages
`listTemplates` already answers, with no library or API change.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/graph/model.ts` | `libraryGraph(templates)`: one node per raw name; per ancestor of each lineage one edge (direct: link, forked: fork, indirect: a link from its `via`; forks are never walked), repeats and self-edges dropped. A name no template lists becomes a node whose `inLibrary` is the ancestor's own flag |
| `src/lib/graph/rows.ts` | `placed`: each node's row and column (below) |
| `src/lib/graph/drawing.ts` | Pixels: fixed boxes (176 × 68, `geometry.ts`), rows centred, per edge a line of upright cubic curves, one per space between two rows; a fork beside a link of the same two templates is moved aside |
| `src/lib/graph/lanes.ts` | A line spanning several rows crosses each row between straight down the gap nearest its straight way, 8 px from boxes; lines sharing a gap get lanes 8 px apart |
| `src/lib/graph/labels.ts` | Each "forked" label: the first place clear of labels and boxes, middles of its curves first |
| `src/lib/graph/relations.ts` | A box's lines in words ("links a; forked from b; problem: …"), its `aria-describedby` |
| `LibraryGraph.svelte`, `GraphLegend.svelte` | The SVG and its legend (`src/lib/lineage/legend/`) |
| `ViewSwitch.svelte` | The Library's four views: `../../screens/views/library.md` |

Rows and columns, and what a box shows: `layout.md`. Gotchas (no inline style, colours, the focus ring, keyboard
tests, the stub): `../graph-gotchas.md`.
