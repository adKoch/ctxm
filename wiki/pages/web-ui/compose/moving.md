---
covers: [web/src/lib/compose/drag.ts, web/src/lib/compose/order.ts, web/src/lib/compose/SourceList.svelte, web/tests/compose-order.test.ts]
reviewed: 2026-11-04
---
# Compose: moving a source by keyboard and pointer

A Compose source moves by a handle with the keyboard or the pointer, and the gotchas below are what broke while it was built (TSK-073). The rest of the screen: `README.md`.

## How it moves
- **Keyboard:** Space or Enter on a handle lifts the source; arrows move it one place (focus stays on its handle);
  Space or Enter drops it; Escape puts the whole order back. Tab leaves and drops it. An arrow at the edge says
  "already the first/last". Only `keydown` lifts: a screen reader in browse mode sends a `click`, which does not. While lifted every other key is
  `preventDefault`ed and stopped, so no shortcut fires (`../screens/shortcuts/keys.md`).
- **Pointer:** `pointerdown` on a handle (`preventDefault`: no text selection, the handle takes the focus) starts a
  drag; the list reorders live as the pointer passes another row's middle; release drops, `pointercancel` or Escape
  puts it back; the handle gets the focus back. Leaving the screen mid-drag removes the listeners (a chosen source is
  unsaved, so the test answers *Leave without saving* first: `../screens/addresses/README.md`). Keys during a
  drag are swallowed at the window's capture phase. `touch-action: none` on the handle.
- No drag-and-drop library (REQ-002 §3): pointer events and the arithmetic in `order.ts` are enough.

## Gotchas
- **A keyed `{#each}` moves DOM nodes, and a moved node loses the focus** (and pointer capture). The drag listens on
  `window` instead of `setPointerCapture`; a key move puts the focus back on the handle after `tick()`, and a
  `refocusing` flag keeps that blur from counting as leaving (which would drop the source).
- **happy-dom has no layout:** a drag test sets each row's `getBoundingClientRect` (`layOut`) before the drag; a
  row keeps that box after it moves.
- **Biome breaks long text in markup** across lines, so the done line builds its words in a `$derived` string.
- **`let x: T | undefined = $state(undefined)`** narrowed to `never` in `svelte-check` once the script read `x.field`;
  `$state<T | undefined>(undefined)` does not.
