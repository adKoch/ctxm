# Reviewing hand-written drag and keyboard moves in the web UI (TSK-073)

- Shortcuts listen on `<svelte:window onkeydown>` (bubble phase, `lib/shell/Shortcuts.svelte`) and skip any key with
  `defaultPrevented` (`lib/shortcuts.ts`). An element's `onkeydown` is delegated by Svelte 5 to the app root, below
  the window, so `preventDefault` there is enough to keep a key from being a shortcut. A capturing window
  listener runs before both, so a drag can swallow keys there.
- Things to check in a drag: listeners on `window` are removed on every end (drop, cancel, Escape) and also when the
  component unmounts mid-drag; the focus after a keyed `{#each}` moves a node; the order sent is mapped from the
  same array the list shows; a move at the list's edge says something.
- Screen readers in browse mode send a `click`, not a `keydown`, for Space/Enter on a button: a handle that lifts
  only on `keydown` cannot be lifted there.
- `.claude/rules/clean-code.md` Exceptions: a function over 20 lines needs a one-line comment with the reason; a
  worker saying so in the submission is not the comment.
