---
covers: [web/src/lib/shortcuts.ts, web/src/lib/shortcuts-focus.ts, web/src/lib/shell/Shortcuts.svelte, web/src/lib/shell/FilterBox.svelte, web/src/lib/shell/NoMatch.svelte, web/src/lib/shell/filter.ts, web/tests/find.test.ts, web/tests/shortcuts.test.ts]
reviewed: 2026-11-17
---
# The filter and the keyboard shortcuts (TSK-060, REQ-002 §2.3)

Library and Projects have a filter box; one plain key opens each sidebar section or focuses the filter, `?` shows
their list. The keys for users: `docs/web-ui.md`. The sidebar that holds the list's button: `../shell.md`.
When a key is a shortcut and when it never is: `keys.md`.

| File | What it holds |
|---|---|
| `lib/shell/filter.ts` | `showsFilter`, `narrowed`: a name's `shown` form holds the filter's text, case ignored |
| `lib/shell/FilterBox.svelte` | The field (`role="search"`, `type="search"`), Esc clears it; keeps itself for the shortcut. Optional children (Library's List / Graph switch and sort, `../../lineage/graph/README.md`, `../../lineage/sorting.md`) follow it with a constant gap at any width and wrap under it when narrow |
| `lib/shell/NoMatch.svelte` | "No template matches …" (`role="status"`), the filter through `typedText`, *Clear the filter* |
| `lib/shortcuts.ts` | `SHORTCUTS` (`l`, `p`, `c`, `f`, `?`) and `shortcutOf`: a key press → shortcut, or none |
| `lib/shortcuts-focus.ts` | The filter field of the screen shown, so `f` can focus it |
| `lib/shell/Shortcuts.svelte` | The window's `keydown`, the sidebar's *Shortcuts* button and the list (`role="dialog"`) |

## Gotchas
- **The list's heading is an `h3`:** it sits in the sidebar, before `main`, and the tests' `heading()` takes the
  page's first `h2` as the screen's title.
- A test's filtered names: `.templates .card-header .shown`; `.templates .shown` also holds the descriptions.
- Driving Chrome (`../../checks/browser-check.md`): a key without text (Escape) needs `type: "rawKeyDown"` and an empty
  `unmodifiedText` in `Input.dispatchKeyEvent`, or no `keydown` reaches the page. Checked on the Vite dev server
  (`--port <free> --strictPort`, other agents may hold 5173) at 1280 and 400 px: `p`, `f` then typing, Esc, `c`, a
  key in a compose field, `?`, Esc, Ctrl+L.
