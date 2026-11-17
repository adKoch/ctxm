---
covers: [web/src/lib/outline/**, web/tests/outline.test.ts, web/tests/outline-view.test.ts]
reviewed: 2026-11-17
---
# The Library's outline: shape and lines

What the Library's outline (`README.md`) shows: where a template sits, repeated branches, loops, and what a line holds.

## The shape
- Roots are the templates with no parent: bases, missing templates, and templates without a lineage. Siblings and
  roots follow the sort choice (`../sorting.md`).
- A template sits under each parent the same way, with its whole branch every time, so each place reads alike
  (REQ-008 amendment 1, TSK-149: the owner dropped the earlier single "also under <parent>" line). How large a
  repeated branch may get is not limited (out of scope).
- Each line has a `place`: the URI-encoded raw names from its root down, joined by `/`. It is unique where a name is
  not, so it keys the `{#each}`, the fold state and the list's id: each place folds on its own.
- A forked template under its source carries the `forked` pill (`KIND_PILLS`). A Compose copy also copies its
  source's links, so it also appears under those, as a plain line with its branch.
- A loop: what no root reaches (found by a plain walk down from the roots) is walked from a template on the loop
  (climb the first unreached parent until a name comes back). A link back to a template on the way down is never
  followed, so every walk ends; a loop shows once per place it is reached from. Loop roots sort among the bases.
  Each loop template, and each linking in, has the problem.
- A missing template: plain text, "not in the library".

## The lines
- A line is a toggle (only with lines under it), the pill, the name as a link-style `Button` (native button: click,
  Tab, Enter open the page through `open`; `underline="hover"`: underlined only on `:hover` or `:focus`, owner's
  choice for the outline only), notes, the problem. Names are `Shown` wrapping anywhere; lines wrap at
  phone width; each level is indented 0.75 rem beside a `--color-border` line. Existing tokens only.
- The toggle is a plain `button`, `aria-label` "templates under <name>", `aria-expanded`, `aria-controls` the list
  under it; the ▸/▾ marker is a `::before` with empty alt text, as the lineage sections (`../sections.md`). A folded
  list stays as an empty `hidden` `ul`, so `aria-controls` names an element. Folds start open, by template,
  last as long as the component.
- Nothing matches: "No template matches."
