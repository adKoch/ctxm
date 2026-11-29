---
covers: [web/src/lib/shortcuts.ts, web/src/lib/shortcuts-focus.ts, web/src/lib/shell/Shortcuts.svelte, web/src/lib/shell/FilterBox.svelte, web/src/lib/shell/NoMatch.svelte, web/src/lib/shell/filter.ts, web/tests/find.test.ts, web/tests/shortcuts.test.ts]
reviewed: 2026-11-17
---
# Shortcuts: how a key is told from typing

When a key press is a shortcut and when it is never one (typing, the browser's keys, dragging), and what `f` and the
list do; the files are in `README.md`.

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
- **Never while dragging:** a key pressed while a Compose source moves (`../../compose/README.md`) is `preventDefault`ed
  by
  the move, so `defaultPrevented` keeps it from being a shortcut. Svelte 5 delegates an element's `onkeydown`
  to the app root, below the window's bubble listener, so its `preventDefault` is enough; a capturing window listener
  runs before both (what a drag uses to swallow keys).
- `f` on a screen without a filter opens its section's list (Projects on the project side, the Library elsewhere)
and focuses that filter after a `tick()`, in `open`'s `then`: when leaving asks first (`../addresses/README.md`), only
  once
  the user leaves. While that question is shown no shortcut acts, Esc included (TSK-098). A shortcut's `keydown` is
  `preventDefault`ed, or the `f` would be typed into the field it just focused.
- The list takes the focus (its *Close* button) and gives it back on Esc, `?` or *Close*; any other shortcut hides it.

