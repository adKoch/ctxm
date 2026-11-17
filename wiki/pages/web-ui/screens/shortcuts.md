---
covers: [web/src/lib/shortcuts.ts, web/src/lib/shortcuts-focus.ts, web/src/lib/shell/Shortcuts.svelte, web/src/lib/shell/FilterBox.svelte, web/src/lib/shell/NoMatch.svelte, web/src/lib/shell/filter.ts, web/tests/find.test.ts, web/tests/shortcuts.test.ts]
reviewed: 2026-11-05
---
# The filter and the keyboard shortcuts (TSK-060, REQ-002 §2.3)

Library and Projects have a filter box; one plain key opens each sidebar section or focuses the filter, `?` shows
their list. The keys for users: `docs/web-ui.md`. The sidebar that holds the list's button: `shell.md`.

| File | What it holds |
|---|---|
| `lib/shell/filter.ts` | `showsFilter`, `narrowed`: a name's `shown` form holds the filter's text, case ignored |
| `lib/shell/FilterBox.svelte` | The field (`role="search"`, `type="search"`), Esc clears it; keeps itself for the shortcut. Optional children (Library's List / Graph switch and sort, `../lineage/graph.md`, `../lineage/sorting.md`) follow it with a constant gap at any width and wrap under it when narrow |
| `lib/shell/NoMatch.svelte` | "No template matches …" (`role="status"`), the filter through `typedText`, *Clear the filter* |
| `lib/shortcuts.ts` | `SHORTCUTS` (`l`, `p`, `c`, `f`, `?`) and `shortcutOf`: a key press → shortcut, or none |
| `lib/shortcuts-focus.ts` | The filter field of the screen shown, so `f` can focus it |
| `lib/shell/Shortcuts.svelte` | The window's `keydown`, the sidebar's *Shortcuts* button and the list (`role="dialog"`) |

## How it behaves
- **Matching follows what is shown:** the filter is compared with `shown` (hidden characters as `\u{X}`), never with
  `raw`. Typing `202e` finds `invoice\u{202e}exe.md`; a pasted raw RLO finds nothing, and the "no match" line shows it
  back as `\u{202e}`. Templates match by name, projects by their whole shown path. The filter is not kept in the
  address and starts empty on every visit.
- **Never the browser's keys:** a key with Ctrl, Alt or Cmd, a held key (`repeat`), an input method's composing and a
  key some handler took (`defaultPrevented`) are not shortcuts. Plain letters and `?` are no browser's keys; `/` is
  left alone, as Firefox's quick find uses it.
- **Never while typing:** a key whose target is in an `input`, `textarea`, `select`, an editable element or any
  `.cm-editor` (read-only views too) is typed. The merge view's result is `.cm-content` with `contenteditable`.
- **Never while dragging:** a key pressed while a Compose source moves (`../compose/README.md`) is `preventDefault`ed by
  the move, so `defaultPrevented` keeps it from being a shortcut. Svelte 5 delegates an element's `onkeydown`
  to the app root, below the window's bubble listener, so its `preventDefault` is enough; a capturing window listener
  runs before both (what a drag uses to swallow keys).
- `f` on a screen without a filter opens its section's list (Projects on the project side, the Library elsewhere)
  and focuses that filter after a `tick()`, in `open`'s `then`: when leaving asks first (`addresses/README.md`), only once
  the user leaves. While that question is shown no shortcut acts, Esc included (TSK-098). A shortcut's `keydown` is
  `preventDefault`ed, or the `f` would be typed into the field it just focused.
- The list takes the focus (its *Close* button) and gives it back on Esc, `?` or *Close*; any other shortcut hides it.

## Gotchas
- **The list's heading is an `h3`:** it sits in the sidebar, before `main`, and the tests' `heading()` takes the
  page's first `h2` as the screen's title.
- A test's filtered names: `.templates .card-header .shown`; `.templates .shown` also holds the descriptions.
- Driving Chrome (`../checks/browser-check.md`): a key without text (Escape) needs `type: "rawKeyDown"` and an empty
  `unmodifiedText` in `Input.dispatchKeyEvent`, or no `keydown` reaches the page. Checked on the Vite dev server
  (`--port <free> --strictPort`, other agents may hold 5173) at 1280 and 400 px: `p`, `f` then typing, Esc, `c`, a
  key in a compose field, `?`, Esc, Ctrl+L.
