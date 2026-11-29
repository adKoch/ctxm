---
covers: [web/src/views/ComposeScreen.svelte, web/src/lib/compose/DescriptionDraft.svelte, web/src/lib/compose/Announcement.svelte, web/tests/compose.test.ts, web/tests/compose-description.test.ts]
reviewed: 2026-11-17
---
# Compose: order, follow per source, description

The Compose screen stores ordered sources, each with its own follow flag, and a description as one template.
Moving a source by keyboard or pointer: `moving.md`.

Built in TSK-073 (REQ-003 §2.3–2.5, ADR-017). What the user sees: `docs/web-ui.md`, Library and compose. What the server
stores and refuses: `../../core/library/following-and-copying.md`. The screen's look:
`../screens/screens-0-2/README.md`.

## The parts
| File | What it does |
|---|---|
| `views/ComposeScreen.svelte` | Name, sources, templates to add, description; the review; `composeTemplate` on *Store the template* only. Holds the sources and the description text, so both outlast Write / Preview and *Change* |
| `lib/compose/SourceList.svelte` | The ordered list: a `⋮⋮` handle (`aria-label` "move <shown>"), the name, a *Follow source template changes* checkbox (`aria-label` "… of <shown>"), *Remove*. `Announcement.svelte` (`.announced`, `role="status"`, visually hidden) says each move |
| `lib/compose/order.ts` | `SourceChoice` (`template`, `follow`), `moved`, `dropIndex` (the drop place from the rows' middles), `placeOf` |
| `lib/compose/drag.ts` | `followDrag`: window listeners for `pointermove`, `pointerup`, `pointercancel` and a capturing `keydown` until the drag ends; answers a `StopDrag` the list calls `onDestroy` |
| `lib/compose/DescriptionDraft.svelte` | *Write* / *Preview* switch (`aria-pressed`) over `DescriptionEditor` and `MarkdownView` (`../markdown/description.md`, `../markdown/README.md`) |

## How it behaves
- A source is added with `follow: false` (ADR-017 §4). The request sends each source's own flag, in the order shown;
  the review says per source "follows source template changes" or "copied, not followed". "Link" and "copy" never
  show. The done line counts the followed sources.
- A description of only spaces is not sent (no `description` key); anything else is sent as written.
- The templates to add are sorted fewest inherited first (the default, bases first), most inherited first or by name
  A–Z, by a sort at the head of their card (TSK-137, TSK-143, `../lineage/sorting.md`).
- Leaving the screen drops the unsaved name, sources and description without a word (as Edit does,
  `../markdown/description.md`).

## Checked
- Tests: `compose.test.ts` (follow, request, refusals), `compose-order.test.ts` (keyboard, drag, edges, no
  shortcut), `compose-description.test.ts`.
- In Chrome on the Vite dev server with the stub (TSK-073), 1280 and 400 px, light and dark: an
  `Input.dispatchMouseEvent` drag, Space / arrows / Escape by `Input.dispatchKeyEvent`, `l` while moving, a hostile
  `entry-clash`; no sideways scroll, no CSP violation.
