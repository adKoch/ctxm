---
covers: [web/src/**, web/stub/**, web/tests/**, web/scripts/**, web/index.html, web/vite.config.ts]
reviewed: 2026-10-13
---
# Structure of `web/`

Built in TSK-019 (library side) and TSK-020 (project side). One page, no router library: since TSK-054 each screen
(`src/lib/navigation.ts`) has its own address in the fragment, so the browser's history is the trail of screens.
`open` pushes a history entry, `replace` swaps the current one (after a resolution, the status). Addresses below.

| Path | What it holds |
|---|---|
| `src/main.ts` | Reads the token and the style nonce, mounts `App` |
| `src/lib/api/` | `types.ts` and `project-types.ts` (the contract's schemas, by hand), `client.ts` (the only network access) |
| `src/lib/session.ts` | Token from `#token=` and `sessionStorage`; nonce from the meta element |
| `src/lib/navigation.ts`, `routes.ts`, `routes-history.ts` | The screens; their addresses and lookup; what a history entry keeps |
| `src/lib/visible.ts`, `editor.ts`, `line-endings.ts`, `inserted-lines.ts` | Hidden set (`\u{X}`); shared editor extensions; kept line endings; multi-line inserted text (`merge-view.md`) |
| `src/lib/*.svelte` | `Shown`, `CodeView` (read-only), `MergeEditor`, `DiffLines`, `CodeMarks`, `WithheldNote`, `ResolutionReviewPanel`, `ErrorBox` |
| `src/lib/ui/` | The look (`look.md`): tokens and both themes, `Button`, `Card`, `Badge`, `StatusBadge`, `PageHeader` |
| `src/app.css` | Page-wide base styles on the tokens; imports `src/lib/ui/*.css` |
| `src/views/` | One screen each: library, template, preview, fragment, compose; projects, project, local diff, incoming, conflict |
| `stub/` | The contract stub: tests and the Vite dev server use it, the build never does (`testing.md`) |
| `tests/` | Vitest in happy-dom; `helpers.ts` mounts the app against the stub |
| `scripts/check-dist.mjs` | The built page against the CSP |

## Conventions
- A screen loads with `{#await}` on a `$derived` call of the client; errors go to `ErrorBox` (`role="alert"`).
- The client takes raw strings (a Label's `raw`); screens never build URLs.
- The type files are kept in step with `docs/api/openapi.yaml` by hand. A field the contract adds needs a type change
  and, when the stub serves it, nothing else: the stub reads the examples from the contract.
- Writes ask first: compose shows what will be stored and sends `composeTemplate` only on the user's confirmation;
  a resolution sends `resolveConflict` only for a review `planResolution` returned, with the request it reviewed.
  A refusal keeps the review open with the server's word; after a refused confirmation only *Review again* is offered.
- `DiffLine`s render one element per line as text (`DiffLines`); code-running marks always go through `CodeMarks`.
- Colours, sizes and spacing come from the tokens, buttons, cards, badges and screen headers from `src/lib/ui/`
  (`look.md`); a component sets no literal colour.
- Text a user typed is shown back through `typedText` (hidden characters as `\u{X}`), since it has no `shown` form.

## Addresses (TSK-054, REQ-002 §2.1)
The forms are listed in `docs/web-ui.md`.
- The server serves the page only at `/` and `/index.html` (`crates/server/src/web_ui.rs`): a path address would
  404 on reload, so addresses live in the fragment, which never reaches the server.
- `routes.ts`: `addressOf` (screen → `#/…`, raw names percent-encoded, one segment each), `routeAt` (address → raw
  names, `null` for anything the UI never writes) and `screenOf`, which looks the raw names up again
  (`listTemplates`, `getFragment`, `listProjects`, `getProjectStatus`, all GET) for the server's Labels, or returns
  a `Missing` the shell shows as "Not found" (its name through `typedText`). A Label's `shown` is never taken from
  an address: a crafted link could show one name and load another.
- `routes-history.ts`: each entry's `history.state` keeps its screen (with Labels) and a depth (for the Back button),
  so back, forward and reload need no lookup. A state is used only when its screen's address is the current address
  (a hand-edited address is looked up). A resolution's note is not kept, so it is not repeated on a reload.
- The token is read before the shell mounts (`session.ts`, which leaves a `#/…` address alone); no address or
  state holds it.

The contract stub and how the UI is tested: `testing.md`.
