---
covers: [web/src/lib/graph/ViewSwitch.svelte, web/src/views/LibraryScreen.svelte, web/tests/views.test.ts]
reviewed: 2026-11-17
---
# The Library's four views

The Library's switch beside its filter shows the templates as *List* (the cards), *Outline*, *Graph* or *Network*
(REQ-007 §2.4, REQ-008 §2.2; TSK-138, TSK-147); every visit starts on *List*, nothing is remembered.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/graph/ViewSwitch.svelte` | `LibraryView` (`list`, `outline`, `graph`, `network`); `viewSorts(view)`: true for `list` and `outline`; the switch: one `Button` per view, `aria-pressed` and the `primary` variant on the chosen one, in a `role="group"` "Show the templates as" that wraps (`flex-wrap`) at phone width |
| `src/views/LibraryScreen.svelte` | Holds `filter`, `order` and `view`; the switch and, when `viewSorts`, the `SortChoice` are children of `FilterBox` (`../shortcuts/README.md`), so they sit beside the field and wrap under it |

Each view is its own component with its own page: `../../lineage/outline/README.md` (`LibraryOutline`: `templates`,
`order`,
`filter`, `open`), `../../lineage/graph/README.md` (`LibraryGraph`) and `../../lineage/network.md` (`LibraryNetwork`),
the last two
without `order`.

## Filter and sort across views
- `filter` and `order` live on the screen, not in a view, so switching keeps both. A view hidden by the switch is
  unmounted: the outline's folds and the network's dragged boxes start afresh when it comes back.
- The list sorts, then narrows (`../../lineage/sorting.md`), and shows `NoMatch` with *Clear the filter* when nothing
  matches. The outline orders its lines by `order` and shows the path to each match, saying "No template matches."
  itself: a missing template may match a filter no listed template matches, so the screen's `NoMatch` is not used for
  it. Graph and network dim what does not match.
- The sort is hidden with graph and network (their places come from links, not from an order), but `order` keeps
  its value, so back on *List* or *Outline* the same choice shows.
- An empty library says "The library has no templates yet." in every view.

## Tests
`views.test.ts` mounts the app on a `linkedStub` chain: the four words in order with *List* pressed, the sort only
with *List* and *Outline*, each view's picture, and a filter and a sort carried through all four. It fakes
`matchMedia` (less motion) so the network settles without its opening animation (`../../lineage/network.md`).
`graph-screen.test.ts` keeps the graph's own screen checks.
