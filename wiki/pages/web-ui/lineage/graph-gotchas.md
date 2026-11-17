---
covers: [web/src/lib/graph/LibraryGraph.svelte, web/tests/graph-screen.test.ts]
reviewed: 2026-11-17
---
# The Library graph: gotchas

What drawing the Library's graph (`graph.md`) ran into: the CSP, colours, the focus ring, keyboard tests and the stub.

- **No inline style:** the page's CSP refuses `style` attributes (`../contract.md`), so boxes are `foreignObject`s
  positioned by SVG attributes, and the SVG's size is its `width` / `height` attributes. It scrolls inside
  `.graph-area` (`overflow: auto`): at 400 px the page has no sideways scroll.
- Colours are the existing tokens only (`--color-text-muted` for curves and arrowheads, `--color-problem` for a
  problem's border), so no contrast pair was added (`../screens/look/README.md`).
- The focus ring is drawn inside the box (`outline-offset: -3px`): the `foreignObject` clips anything outside it.
- happy-dom does not turn Enter on a button into a click; the component test checks the boxes are focusable buttons
  in reading order, and Chrome was checked by hand (Enter after `focus()` opened the page, no CSP violation, light
  and dark, 1280 and 400 px).
- The stub's default templates already link (`rust` → `claude-base`) and fork (`game\u{a0}art` from the missing
  `art`): a test counts edges against a plain `ContractStub`'s. Copying a template copies its links, so a fork made
  by Compose also links what its source linked.
