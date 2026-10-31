---
covers: [web/src/lib/routes.ts, web/src/lib/routes-history.ts, web/src/lib/navigation.ts, web/src/App.svelte]
reviewed: 2026-10-31
---
# Screen addresses (TSK-054, REQ-002 §2.1)

Every screen has its own address in the fragment; the forms are listed in `docs/web-ui.md`. The layout is in
`structure.md`, testing with history in happy-dom in `../checks/stub-and-tests.md`.

- The server serves the page only at `/` and `/index.html` (`crates/server/src/web_ui.rs`): a path address would
  404 on reload, so addresses live in the fragment, which never reaches the server.
- `routes.ts`: `addressOf` (screen → `#/…`, raw names percent-encoded, one segment each), `routeAt` (address → raw
  names, `null` for anything the UI never writes) and `screenOf`, which looks the raw names up again
  (`listTemplates`, `getFragment`, `listProjects`, `getProjectStatus`, all GET) for the server's Labels, or returns
  a `Missing` the shell shows as "Not found" (its name through `typedText`). A Label's `shown` is never taken from
  an address: a crafted link could show one name and load another.
- `routes-history.ts`: each entry's `history.state` keeps only its screen (with Labels), so back, forward and reload
  need no lookup. Back and Forward are the browser's own, so the UI counts no entries; the depth an entry kept for
  the UI's Back button went with that button (TSK-061, TSK-063). An entry of the earlier page version still holding a
  depth is read like any other (`navigation.test.ts` checks it). A state is used only when its screen's address is
  the current address (a hand-edited address is looked up). A resolution's note is not kept, so it is not repeated
  on a reload.
- A kept entry is not checked again: reloading a template or project removed since shows the screen's server error,
  not "Not found" (a new tab gives "Not found"); accepted in the TSK-054 review. Entries of "Not found" and of a
  failed lookup keep no state, so Back or Forward to one reads its address again.
- The token is read before the shell mounts (`session.ts`, which leaves a `#/…` address alone); no address or
  state holds it.
