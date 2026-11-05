---
covers: [web/src/lib/routes.ts, web/src/lib/routes-history.ts, web/src/lib/navigation.ts, web/src/App.svelte, web/src/lib/unsaved/**]
reviewed: 2026-11-04
---
# Screen addresses (TSK-054, REQ-002 §2.1)

Every screen has its own address in the fragment; the forms are listed in `docs/web-ui.md`. The layout is in
`structure.md`, testing with history in happy-dom in `../checks/ui-testing.md`.

- The server serves the page only at `/` and `/index.html` (`crates/server/src/web_ui.rs`): a path address would
  404 on reload, so addresses live in the fragment, which never reaches the server.
- `routes.ts`: `addressOf` (screen → `#/…`, raw names percent-encoded, one segment each; the editor is
  `#/new-template` and `#/template/<name>/edit`, TSK-085), `routeAt` (address → raw
  names, `null` for anything the UI never writes) and `screenOf`, which looks the raw names up again
  (`listTemplates`, `getFragment`, `listProjects`, `getProjectStatus`, all GET) for the server's Labels, or returns
  a `Missing` the shell shows as "Not found" (each name through `Shown`'s `typed`, `wrap="anywhere"`, TSK-066). A
  Label's `shown` is never taken from an address: a crafted link could show one name and load another.
- `routes-history.ts`: each entry's `history.state` keeps only its screen (with Labels), so back, forward and reload
  need no lookup. Back and Forward are the browser's own, so the UI counts no entries; the depth an entry kept for
  the UI's Back button went with that button (TSK-061, TSK-063). An entry of the earlier page version still holding a
  depth is read like any other (`navigation.test.ts` checks it). A state is used only when its screen's address is
  the current address (a hand-edited address is looked up). A resolution's note is not kept, so it is not repeated
  on a reload.
- A kept entry is not checked again: reloading a template or project removed since shows the screen's server error,
  not "Not found" (a new tab gives "Not found"); accepted in the TSK-054 review. Entries of "Not found" and of a
  failed lookup keep no state, so Back or Forward to one reads its address again.
- `encodeURIComponent` leaves only `A-Z a-z 0-9 - _ . ! ~ * ' ( )` unescaped, none in the fragment percent-encode
  set, so `location.hash` returns exactly what the UI wrote and `addressOf(screen) === location.hash` is safe.
- The token is read before the shell mounts (`session.ts`, which leaves a `#/…` address alone); no address or
  state holds it.

## Unsaved changes (TSK-087, REQ-004 §2.4)
- `lib/unsaved/unsaved.ts`: a part with text not saved calls `holdUnsaved(isUnsaved)` while it is set up (Compose,
  `EditableDescription`, `TemplateForm`: a draft whose `sentTextOf` differs from the one read). `hasUnsaved` asks
  every mounted one.
- `lib/unsaved/leave-guard.svelte.ts` (`LeaveGuard`) and `LeaveQuestion.svelte`: App's `open` (sidebar, breadcrumb,
  shortcuts, a screen's buttons) waits for the answer; `replace` never asks, as a screen replaces itself only after
  its save. A modal `<dialog>`, *Stay* focused, Esc stays; the focus goes back where it was.
- Only the question reacts to keys (TSK-098): a modal leaves window listeners live, so `LeaveQuestion`'s capturing
  window `keydown` `stopPropagation`s every key (shortcuts and screens never see it); Esc stays, Tab and Enter keep
  their default (Chrome-checked).
- `open(screen, then?)`: `then` runs once the screen is shown, so after *Leave*, never after *Stay* (`f`,
  `shortcuts.md`). Screens get the one-argument form.
- Back or Forward has moved the address already, and the page cannot tell which: *Stay* pushes the screen's entry
  again (`entryFor`, same shape), so entries after it are dropped, as by any new screen.
- A reload or closing the tab: `beforeunload` is `preventDefault`ed (and `returnValue` set) only while
  `hasUnsaved()`; the browser words that question.
