---
covers: [web/src/lib/sorting/**, web/tests/sort.test.ts, web/tests/sort-screens.test.ts]
reviewed: 2026-11-17
---
# Sorting templates by how much they inherit

The Library (beside its filter) and Compose's template list sort templates by name A–Z, fewest inherited first (the
default, REQ-007 amendment 1.1, TSK-143) or most inherited first (REQ-007 §2.3, §2a.1–2a.3, §5; TSK-137), counted
from the lineage the API already answers.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/sorting/inherited.ts` | `SortOrder` (`name`, `fewest`, `most`), `DEFAULT_SORT` (`fewest`), `SORT_ORDERS` (the offered words, in rc.4's order: name, fewest, most), `inheritedCount`, `compareNames`, `sortedTemplates` |
| `src/lib/sorting/SortChoice.svelte` | A labelled native `select` ("Sort templates", `label.sort`) bound to a `SortOrder` |

- **Library:** the `SortChoice` is a child of `FilterBox` (`../screens/shortcuts/README.md`), after the view
  switch and shown with List and Outline only (`../screens/library-views.md`), inside its `role="search"` row, and wraps under the field at phone width. The list is sorted, then narrowed: the filter keeps the sort.
  The field's `label` does not grow (`flex: 0 1 auto`, the field 24rem wide): a growing label took the whole row and
  pushed the switch and the sort to the far right of a wide window (DEF-006). `agents/tester/r06rc4-wide.mjs`
  measures the gaps.
- **Compose:** the `SortChoice` heads the *Templates* card (Compose has no filter, REQ-007 §5); same words, same
  default. Its own choice: picking one on the Library does not carry over.
- Not remembered (§2a.3): each screen starts at `DEFAULT_SORT`, so a reload or a new visit goes back to fewest
  inherited first. Both screens and `SortChoice` take the default from that one constant; the default is not the
  first option, so a check must not read "the first option" as "the default".

## The count and the order
- `inheritedCount` is the number of distinct `template.raw` among the lineage's ancestors: direct links, forked
  sources and indirect links, each template once. A template both linked and forked from (two lines in the
  answer) counts once, as §2a.2 says "each template once".
- `lineage: null` (its `template.toml` cannot be read) counts 0 and sorts after the other 0s, in both directions.
  A lineage with a `problem` (a cycle, a missing link) still counts what it lists.
- Ties and the name sort compare `raw` names by code point (`compareNames`), the order Rust's `String` sort gives
  the server's `list_templates`; JavaScript's `<` compares UTF-16 units and differs above U+FFFF. The stub lists
  templates in the order they were made, so the UI sorts by name itself rather than trusting the answer's order.

## Gotchas
- A native `select` keeps the keyboard and the shortcuts right without code: arrow keys pick, and a key typed in
  a `select` is never a shortcut (`../screens/shortcuts/keys.md`). Its look comes from `controls.css` in both themes.
- **No `bind:value` on the `select`:** Svelte's binding reads the `:checked` option on `change`, and happy-dom
  matches none, so in a component test every pick fell back to the first option. `SortChoice` sets `value` and reads
  `currentTarget.value` in `onchange`. A test sets the `select`'s `value` and dispatches `change`
  (`sort-screens.test.ts`).
