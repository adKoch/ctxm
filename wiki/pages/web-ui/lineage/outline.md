---
covers: [web/src/lib/outline/**, web/tests/outline.test.ts, web/tests/outline-view.test.ts]
reviewed: 2026-11-17
---
# The Library's outline

`LibraryOutline.svelte` shows the whole library as an indented outline of who inherits from whom (REQ-008
§2a.1–2a.3; TSK-145), built from the lineages `listTemplates` already answers, with no API change; TSK-147 places it
on the Library screen behind the view switch.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/outline/templates.ts` | `outlineTemplates`: per raw name its parents, the direct and forked ancestors of its lineage (indirect ones are reached through them), one per template (linked and forked from one: a forked line); a missing ancestor becomes a template whose `inLibrary` is the ancestor's flag. `ranks`: each name's place in `sortedTemplates`, missing ones after, by `compareNames` |
| `src/lib/outline/model.ts` | `libraryOutline(templates, order)`: the roots, each with its branch (`OutlineNode`) |
| `src/lib/outline/filtered.ts` | `filteredOutline(roots, filter)`: keeps a line whose shown name `showsFilter`s, and the lines above it (`matches: false`) |
| `src/lib/outline/folding.svelte.ts` | `Folding`: folded state by key, list ids, the `open` callback, shared by every level |
| `LibraryOutline.svelte`, `OutlineBranch.svelte` | Props `templates`, `order` (`SortOrder`), `filter`, `open`; `OutlineBranch` renders one `ul` level and itself under each line |

## The shape
- Roots are the templates with no parent: bases, missing templates, and templates without a lineage. Siblings and
  roots follow the sort choice (`sorting.md`).
- A template sits under each parent. Only its first appearance in reading order (depth first) holds its branch; each
  later one is a single line marked "also under <first parent>" ("also at the top" when the first is a root), so a
  diamond never repeats a branch.
- A forked template under its source carries the `forked` pill (`KIND_PILLS`). A copy made by Compose also copies its
  source's links, so it also appears under what the source links, marked "also under <source>".
- A loop: what no root reaches is walked from a template on the loop (climb the first unplaced parent until a name
  comes back), and a link back to a template on the way down is not followed, so each template on it shows once.
  Every template on the loop or linking into it has the problem: a `problem` badge and its words (`.problem`).
- A missing template: plain text, "not in the library".

## The lines
- A line is a toggle (only with lines under it), the pill, the name as a link-style `Button` (native button: click,
  Tab, Enter open the page through `open`), notes, the problem. Names are `Shown` wrapping anywhere; lines wrap at
  phone width; each level is indented 0.75 rem beside a `--color-border` line. Existing tokens only.
- The toggle is a plain `button`, `aria-label` "templates under <name>", `aria-expanded`, `aria-controls` the list
  under it; the ▸/▾ marker is a `::before` with empty alt text, as the lineage sections (`sections.md`). A folded
  list stays as an empty `hidden` `ul`, so `aria-controls` names an element. Folds start open, keyed by template,
  live as long as the component.
- Nothing matches: "No template matches."

## Tests
`outline.test.ts` checks the model as indented lines (chain and fork, two parents, missing, loop, sort, filter);
`outline-view.test.ts` mounts the component on `linkedStub` libraries (chain, Compose fork, fold, open, missing,
loop, sort, filter). Lines are found by their path of names (`linePaths`): a name may show twice.

## Gotchas
- Biome flags a recursive `{#snippet}`'s parameter as unused, so the recursion is a component importing itself.
- Scoped CSS does not reach a child instance of the same component: the nested level's indent is its own class
  (`nested`, set when the list has an id), not `.branch .branch`.
