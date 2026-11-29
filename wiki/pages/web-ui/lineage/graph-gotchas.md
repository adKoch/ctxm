---
covers: [web/src/lib/graph/LibraryGraph.svelte, web/src/lib/graph/labels.ts, web/src/lib/graph/lanes.ts, web/src/lib/graph/drawing.ts, web/src/lib/graph/GraphLegend.svelte, web/tests/graph-screen.test.ts]
reviewed: 2026-11-17
---
# The Library graph: gotchas

What drawing the Library's graph (`graph/README.md`) ran into: the CSP, colours, the focus ring, keyboard tests, the
stub and the lanes.

- **No inline style:** the page's CSP refuses `style` attributes (`../client/README.md`), so boxes are `foreignObject`s
  positioned by SVG attributes, and the SVG's size is its `width` / `height` attributes. It scrolls inside
  `.graph-area` (`overflow: auto`): at 400 px the page has no sideways scroll.
- Colours are existing tokens only: `--color-text-muted` for link curves and arrowheads, `--badge-accent-text` (the
  `forked` pill's text, `../README.md`) for fork curves, their open arrowheads and "forked" labels (TSK-144),
  `--color-problem` for a problem's border. Both line colours sit on `--color-bg` (the `.graph-area`), so
  `ui-contrast.test.ts` holds both to 3:1 as lines and the accent to 4.5:1 as the label's text
  (`../screens/look/README.md`). The legend's samples set the same tokens in `src/lib/lineage/legend/`; its arrowheads
  are the graph's own markers, so a marker's colour changes in `LibraryGraph.svelte` only.
- The focus ring is drawn inside the box (`outline-offset: -3px`): the `foreignObject` clips anything outside it.
- happy-dom does not turn Enter on a button into a click; the component test checks the boxes are focusable buttons
  in reading order, and Chrome was checked by hand (Enter after `focus()` opened the page, no CSP violation, light
  and dark, 1280 and 400 px).
- The stub's default templates already link (`rust` → `claude-base`) and fork (`game\u{a0}art` from the missing
  `art`): a test counts edges against a plain `ContractStub`'s. Copying a template copies its links, so a fork made
  by Compose also links what its source linked.
- Two lines leaving one box together (both forks of `forklink`) start at the same point, so their labels at the
  middle of the first curve printed over each other ("forkedd"); `labels.ts` moves a label to another curve of its
  line. Look at the 2560 px screenshot: the unit tests check overlaps only against an estimated label size (52 × 18).
- Beside the widest row the margin leaves a 0 px gap (8 px from the edge, 8 px from the box), so a gap beside a row
  widens outwards when its lines need lanes (TSK-142); `overhangOf` says how far they reach past the margin, and the
  drawing moves everything right and grows by that much. A gap between two boxes never widens: too many lines there
  are spread evenly, closer than 8 px.
- Two boxes in one row are joined top to top with no pass (`rowsBetween` is empty). `rows.ts` never makes such an
  edge, but a row walk stepping towards the other end would never stop on it.
- Lanes, labels and lines travel as one record per route (`Passing<EdgeRoute>`, then `Line`), never as arrays matched
  by index (clean-code rule 12); `labels.get(line)` relies on the `Line` object being the same one passed to
  `labelPlaces`, so do not copy lines between the two.
- To check the drawing in Chrome: `r06m1-setup.sh`, `r06rc3-setup.sh`, `r06rc4-setup.sh` on one root (run them with
  `bash`, they are not executable), then `nix develop -c node agents/tester/r06rc4-ui.mjs <root> <ctxm> <shots>`; it
  checks at 2560, 1280 and 390 px, light and dark, that no path point lies inside a box.
- A refactor of lanes or labels keeps its output when three orders stay: `nearestGap` ties (first minimum), label
  order (stable sort, fewest curves first) and `taken` insertion order.
