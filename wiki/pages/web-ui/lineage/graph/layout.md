---
covers: [web/src/lib/graph/**, web/tests/graph.test.ts, web/tests/graph-lines.test.ts, web/tests/graph-screen.test.ts]
reviewed: 2026-11-17
---
# The Library's graph: layout and boxes

How the graph (`README.md`) places its templates in rows and columns and what a box shows.

## Rows and columns
- Row 0 holds the templates that inherit from nothing in the graph; every other template sits one row below the
  lowest template it inherits from, so it is below all of them.
- A link loop cannot be ordered so: walking in name order, the link back to a template being walked is not counted
  for the rows; it is still drawn (two curves between `a` and `b`).
- A missing template (`inLibrary: false`) is no base: it sits one row above the highest template naming it. In the
  top row its curve crossed every row between, behind other boxes.
- Columns: the top row by name (`compareNames`), each row below by the mean column of its parents, then by name.
- No line passes behind a box (DEF-007): curves stay between rows and cross a row only down a gap; beside the widest
  row the gap widens outwards (`../graph-gotchas.md`). `graph-lines.test.ts` and `r06rc4-ui.mjs` sample each path
  against the boxes.

## What a box shows
- A template is a native `button` (Tab, Enter, click open its page through `context.open`); its name is `Shown`
  wrapping anywhere, clamped to two lines, the whole name and the problem in its `title`.
- `problem` (the summary's own, else `lineage.problem`: a missing link, a loop) gives a red border and a `problem`
  badge. In a loop every template on it, and every template linking into it, has the problem.
- A missing template is a dashed `div`, not focusable, saying "not in the library".
- The filter (`showsFilter`, as the list) dims boxes and curves whose ends do not match (`opacity`); the dimmed
  text is meant to recede, so it is not held to 4.5:1.

