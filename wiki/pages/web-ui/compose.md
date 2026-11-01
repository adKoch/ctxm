---
covers: [web/src/views/ComposeScreen.svelte, web/src/lib/compose/**, web/tests/compose.test.ts, web/tests/compose-order.test.ts, web/tests/compose-description.test.ts]
reviewed: 2026-11-01
---
# Compose: order, follow per source, description

Built in TSK-073 (REQ-003 §2.3–2.5, ADR-017). What the user sees: `docs/web-ui.md`, Library and compose. What the
server stores and refuses: `../core/library/following-and-copying.md`. The screen's look: `screens/screens-0-2.md`.

## The parts
| File | What it does |
|---|---|
| `views/ComposeScreen.svelte` | Name, sources, templates to add, description; the review; `composeTemplate` on *Store the template* only. Holds the sources and the description text, so both outlast Write / Preview and *Change* |
| `lib/compose/SourceList.svelte` | The ordered list: a `⋮⋮` handle (`aria-label` "move <shown>"), the name, a *Follow source template changes* checkbox (`aria-label` "… of <shown>"), *Remove*. The status line (`.announced`, `role="status"`, visually hidden) says each move |
| `lib/compose/order.ts` | `SourceChoice` (`template`, `follow`), `moved`, `dropIndex` (the drop place from the rows' middles), `placeOf` |
| `lib/compose/drag.ts` | `followDrag`: window listeners for `pointermove`, `pointerup`, `pointercancel` and a capturing `keydown` until the drag ends |
| `lib/compose/DescriptionDraft.svelte` | *Write* / *Preview* switch (`aria-pressed`) over `DescriptionEditor` and `MarkdownView` (`description.md`, `markdown.md`) |

## How it behaves
- A source is added with `follow: false` (ADR-017 §4). The request sends each source's own flag, in the order shown;
  the review says per source "follows source template changes" or "copied, not followed". "Link" and "copy" never
  show. The done line counts the followed sources.
- A description of only spaces is not sent (no `description` key); anything else is sent as written.
- **Keyboard:** Space or Enter on a handle lifts the source; arrows move it one place (focus stays on its handle);
  Space or Enter drops it; Escape puts the whole order back. Tab leaves and drops it. While lifted every other key is
  `preventDefault`ed and stopped, so no shortcut fires (`screens/shortcuts.md`).
- **Pointer:** `pointerdown` on a handle (`preventDefault`: no text selection, the handle takes the focus) starts a
  drag; the list reorders live as the pointer passes another row's middle; release drops, `pointercancel` or Escape
  puts it back. Any key during a drag is swallowed at the window's capture phase. `touch-action: none` on the handle.
- No drag-and-drop library (REQ-002 §3): pointer events and the arithmetic in `order.ts` are enough.

## Gotchas
- **A keyed `{#each}` moves DOM nodes, and a moved node loses the focus** (and pointer capture). The drag listens on
  `window` instead of `setPointerCapture`; a key move puts the focus back on the handle after `tick()`, and a
  `refocusing` flag keeps that blur from counting as leaving (which would drop the source).
- **happy-dom has no layout:** a drag test gives each row a `getBoundingClientRect` (`layOut` in
  `compose-order.test.ts`). Set it before the drag; a row keeps its fake box after it moves.
- **Biome breaks long text in markup** across lines, so the done line builds its words in a `$derived` string.
- **`let x: T | undefined = $state(undefined)`** narrowed to `never` in `svelte-check` once the script read `x.field`;
  `$state<T | undefined>(undefined)` does not.
- Leaving the screen drops the unsaved name, sources and description without a word (as Edit does, `description.md`).

## Checked
- Tests: `compose.test.ts` (follow per source, request, refusals, entry-clash with a hostile name),
  `compose-order.test.ts` (keyboard, drag, no shortcut, the arithmetic), `compose-description.test.ts`.
- In Chrome on the Vite dev server with the stub (TSK-073), 1280 and 400 px, light and dark: a real
  `Input.dispatchMouseEvent` drag of the fourth source above the first; Space, ArrowUp, Space and Escape by
  `Input.dispatchKeyEvent`; `l` while moving and in the editor stayed on Compose; a followed `claude-base` with a
  copied hostile template showed `entry-clash` naming both; no sideways scroll, no CSP violation.
