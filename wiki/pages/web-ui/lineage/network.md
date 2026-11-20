---
covers: [web/src/lib/network/**, web/tests/network.test.ts, web/tests/network-view.test.ts]
reviewed: 2026-11-17
---
# The Library's network

`LibraryNetwork.svelte` draws the whole library as a force-directed network placed by d3-force (REQ-008 §2.3–2.4,
§2a.4–2a.6; ADR-021; TSK-146), with the layered graph's marks (`graph/README.md`) and the same props (`templates`,
`filter`, `open`); the Library's switch shows it (TSK-147, `../screens/views/library.md`).

## Where it is
| File | What it holds |
|---|---|
| `forces.ts` | The forces: links (200 px), repulsion (−600), collision (circles of 96 px, so boxes side by side never overlap), a weak pull to the centre, stronger in y so the network is wider than tall and unlinked groups stay near |
| `layout.ts` | `networkLayout(graph)`: 300 ticks (`ticksToRest`) run by hand, a frame kept every 4 ticks, then everything moved so the boxes start 24 px from the top and left; `extentOf` gives the room boxes take |
| `playback.ts` | The opening animation: the recorded frames over 1.5 s (`requestAnimationFrame`); `prefersReducedMotion()` |
| `motion.ts` | `NetworkMotion`: dragging, a second simulation started from the settled positions with the same forces |
| `dragging.ts` | `BoxDrag`: a press becomes a drag past 4 px; the click ending a drag does not open |
| `edges.ts` | Each line from box edge to box edge, the arrowhead 3 px off the box; lines between the same two templates bow apart 36 px |
| `LibraryNetwork.svelte`, `NetworkLines.svelte`, `NetworkBox.svelte`, `NetworkLegend.svelte` | The SVG, the lines and their markers, one box, the legend (its lines shared with the graph, `src/lib/lineage/legend/`) |
| `d3-force.d.ts` | The part of d3-force's API used: the package ships no types, and `@types/d3-force` would be one more dependency |

The model is the graph's own (`../graph/model.ts`, `relations.ts`): one node per name, missing templates as nodes, a
link per direct ancestor and its `via` for an indirect one, a fork per forked one. Its rows and columns are unused.

## The same picture every visit
- d3-force puts nodes with no position on a fixed spiral by their order and jitters with a seeded random source
  (`lcg.js`), and the layout ticks by count, never by the clock: the same template list settles the same way.
  Animated or not, the last frame is the settled picture (`network.test.ts`, and a Chrome check).
- A drag pins the box where it is dropped (`fx`, `fy`); nothing is stored, so a new mount starts from the seed.
- With less motion asked for, the settled picture shows at once, a dragged box follows the pointer alone and the
  others jump to rest on the drop. Otherwise the simulation stays warm (alpha target 0.3) while a box is held.
- A box grabbed during the opening animation ends it first.

## Look and use
- Tab order is by name (`compareNames`): a network has no reading order.
- The filter dims a box's content and border, not its background (`network-gotchas.md`).
- The SVG is the settled room, grown when a drag moves a box further right or down; boxes are kept inside the top
  and left margin. It scrolls inside `.network-area` (`overflow: auto`): no page scroll sideways at 400 px.
- Colours and markers follow `graph-gotchas.md`; the markers have their own ids (`network-arrow-link`, `-fork`).
- The SVG is not centred in its area: centred, its left edge moved as a drag grew it, and the box lagged the pointer.

Gotchas (pointer capture, dimming, hidden lines, the checks): `network-gotchas.md`.
