---
covers: [web/src/lib/outline/**, web/tests/outline.test.ts, web/tests/outline-view.test.ts]
reviewed: 2026-11-17
---
# The Library's outline

`LibraryOutline.svelte` shows the library as an indented outline of who inherits from whom (REQ-008
§2a.1–2a.3; TSK-145) from the lineages `listTemplates` answers, no API change; the Library's
switch shows it (TSK-147, `../../screens/views/library.md`).

What the outline shows and why (roots, repeated branches, loops, the lines): `shape.md`.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/outline/templates.ts` | `outlineTemplates`: per raw name its parents, the direct and forked ancestors of its lineage (not indirect ones), one per template (linked and forked from one: a forked line); a missing ancestor becomes a template whose `inLibrary` is the ancestor's flag. `ranks`: each name's place in `sortedTemplates`, missing ones after, by `compareNames` |
| `src/lib/outline/model.ts` | `libraryOutline(templates, order)`: the roots, each with its branch (`OutlineNode`: `key` the raw name, `place` the encoded names from the root down, unique) |
| `src/lib/outline/filtered.ts` | `filteredOutline(roots, filter)`: keeps a line whose shown name `showsFilter`s, and the lines above it (`matches: false`) |
| `src/lib/outline/folding.svelte.ts` | `Folding`: folded state by place, list ids (prefix and place), the `open` callback, shared by every level |
| `src/lib/outline/LibraryOutline.svelte`, `OutlineBranch.svelte` | Props `templates`, `order` (`SortOrder`), `filter`, `open`; `OutlineBranch` renders one `ul` level and itself under each line |

## Tests
`outline.test.ts` checks the model as indented lines (chain and fork, two parents, places, missing, loop, sort,
filter); `outline-view.test.ts` mounts the component on `linkedStub` libraries (chain, Compose fork, a diamond folded
at one place, fold, open and the name's `underline-hover` class, missing, loop, sort, filter). The underline itself
is CSS jsdom does not apply: check hover and focus in a browser
(`../../checks/browser-drivers/archive-drivers/lineage.md`). Lines are
found by their path of names (`linePaths`): a name may show twice.

## Gotchas
- Biome flags a recursive `{#snippet}`'s parameter as unused, so the recursion is a self-importing component.
- Scoped CSS does not reach a child instance of the same component: the nested level's indent is its own class
  (`nested`, set when the list has an id), not `.branch .branch`.
- For the same reason the outline cannot restyle the shared `Button`'s underline from its own CSS (only through
  `:global`): the name passes `underline="hover"`, which `ui/Button.svelte` turns into a class of its own (TSK-149).
