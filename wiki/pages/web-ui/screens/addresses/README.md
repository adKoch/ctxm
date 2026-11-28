---
covers: [web/src/lib/routes.ts, web/src/lib/routes-lookup.ts, web/src/lib/routes-history.ts, web/src/lib/navigation.ts, web/src/lib/shell/trail.ts, web/src/App.svelte, web/src/lib/unsaved/**]
reviewed: 2026-11-19
---
# Screen addresses (TSK-054, REQ-002 §2.1)

Every screen has its own address in the fragment; the forms are listed in `docs/web-ui.md`. The layout is in
`../structure/README.md`, testing with history in happy-dom in `../../checks/ui-testing.md`.

- The server serves the page only at `/` and `/index.html` (`crates/server/src/web_ui.rs`): a path address would
  404 on reload, so addresses live in the fragment, which never reaches the server.
- `routes.ts`: `addressOf` (screen → `#/…`, raw names percent-encoded, one segment each; the editor is
  `#/new-template` and `#/template/<name>/edit`, TSK-085), `routeAt` (address → raw
  names, `null` for anything the UI never writes); `routes-lookup.ts`: `screenOf`, which looks the raw names up again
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

Unsaved changes and the question before leaving a screen: `unsaved.md`.

## A new screen kind: every file that matches on it
`web/src/lib/navigation.ts` (the `Screen` union), `routes.ts` (the address union, `addressOf`, `routeAt`), `routes-lookup.ts` (`screenOf`),
`shell/trail.ts` (`sectionOf` and `trailOf`: the section and breadcrumb; `trailOf` is exhaustive, svelte-check fails
without it), `App.svelte` (the case that renders it) and the address list in `docs/web-ui.md`. A task's `scope:` must
name all of them; `grep -rn '"<kind>"' web/src` after the change shows any that was missed. A new refusal word of the
API likewise: `crates/server/src/api/refusal.rs`, `docs/api/openapi.yaml` and its README table, `web/stub/*.ts`, and
the screen that shows it (`../views/draft.md`: `no-draft` is a note, not an error box).
