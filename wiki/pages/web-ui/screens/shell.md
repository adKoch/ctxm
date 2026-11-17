---
covers: [web/src/App.svelte, web/src/lib/shell/**, web/tests/shell.test.ts, web/tests/shell-names.test.ts]
reviewed: 2026-11-01
---
# The frame: sidebar and breadcrumb (TSK-057, REQ-002 §2.1)

Every screen sits in one frame (`src/lib/shell/Frame.svelte`): the sidebar beside it, the breadcrumb above it.
`App.svelte` decides only what the frame shows; the screens know nothing of it.

| File | What it holds |
|---|---|
| `trail.ts` | `SECTIONS` (Library, Projects, Compose), `sectionOf` (screen, route or missing name → section), `trailOf` (screen → crumbs), `sectionTrail` (while looking up, failed, "Not found"), `lastPart` |
| `ScreenLink.svelte` | An `<a href>` at the screen's address (`addressOf`); a plain click calls `open`, a click with a modifier or another button is left to the browser |
| `Sidebar.svelte`, `Breadcrumb.svelte`, `CrumbText.svelte` | The two navs (`aria-label` "Sections" and "Breadcrumb"); a crumb's name as text |
| `Frame.svelte` | The grid: sidebar column and content; one column under 40rem. The page has no max-width (`app.css` `body`): it fills the window (TSK-065). Rendered Markdown caps its own prose (`../markdown/README.md`, Layout) |
| `NotFound.svelte` | "Not found": what the address names that is missing (each name through `Shown`'s `typed`) and the ways to Library and Projects; split out of `App.svelte` for the file limit (TSK-098) |
| `Shortcuts.svelte` | Under the sidebar's sections: the *Shortcuts* button, the list and the keys (`shortcuts/README.md`) |

## How it behaves
- The current section and the last crumb carry `aria-current="page"`, so the highlight is not colour alone. Every
  part is a link (the current one too, as the WAI-ARIA breadcrumb pattern has it), so Tab reaches each one and Enter
  opens it; the focus ring is the page's `:focus-visible`.
- A project crumb is the last part of its shown path (`game`), the whole shown path in its `title`. Names are the
  server's `shown` form only, as on the screens; the frame never shows a name taken from an address (a missing
  name's crumb is just "Not found").
- In a narrow window the sidebar is a row above the screen and the breadcrumb wraps anywhere. A screen wider than the
  window scrolls inside `main` (`overflow-x: auto`), so the page never scrolls sideways; restyling the screens'
  own wide tables and `pre` names is theirs (TSK-058, TSK-059).
- The UI has no Back button of its own (TSK-061, REQ-002 §2.1): the ways back are the browser's back button, the
  sidebar and the breadcrumb. Tests go back with `goBack` (`tests/helpers.ts`) or a crumb.
- The frame's parts style themselves; `app.css` has no rule for them (no page-wide `nav` rule). The sidebar's list
  is `width: fit-content`, so the sections are as wide as the widest one, not the column.

## Gotchas
- **A history entry must be plain data.** `pushState` structured-clones its state, and a Svelte `$state` proxy
  cannot be cloned (`DataCloneError`). A crumb's screen is built from the shown screen's Labels, so `App`'s `view`
  is `$state.raw`. happy-dom does not clone the state: `tests/shell.test.ts` checks `structuredClone(history.state)`
  and caught it; Chrome showed it as a link that did nothing.
- `tests/helpers.ts`: `click` finds a button or a link (`control`) by its text, in the page's order, so the sidebar's
  "Projects" comes before a breadcrumb's; `button` finds buttons only.
- Biome flags a `{#snippet}` parameter as unused; a small component (`CrumbText`) avoids it.
- Checked in Chrome at 1280 and 400 px; how to check a style change: `../checks/browser-check.md`.
