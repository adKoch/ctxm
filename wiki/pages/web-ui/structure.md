---
covers: [web/src/**, web/stub/**, web/tests/**, web/scripts/**, web/index.html, web/vite.config.ts]
reviewed: 2026-10-13
---
# Structure of `web/`

Built in TSK-019 (library side) and TSK-020 (project side). One page, no router: `App.svelte` keeps a trail of
screens (`src/lib/navigation.ts`) with Back; `replace` swaps the current screen (after a resolution, the status).

| Path | What it holds |
|---|---|
| `src/main.ts` | Reads the token and the style nonce, mounts `App` |
| `src/lib/api/` | `types.ts` and `project-types.ts` (the contract's schemas, by hand), `client.ts` (the only network access) |
| `src/lib/session.ts` | Token from `#token=` and `sessionStorage`; nonce from the meta element |
| `src/lib/visible.ts`, `editor.ts` | The core's hidden set (`\u{X}`); the extensions every editor shares (nonce, hidden characters) |
| `src/lib/*.svelte` | `Shown`, `CodeView` (read-only), `MergeEditor`, `DiffLines`, `CodeMarks`, `WithheldNote`, `ResolutionReviewPanel`, `ErrorBox` |
| `src/views/` | One screen each: library, template, preview, fragment, compose; projects, project, local diff, incoming, conflict |
| `stub/` | The contract stub: tests and the Vite dev server use it, the build never does |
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
- Text a user typed is shown back through `typedText` (hidden characters as `\u{X}`), since it has no `shown` form.

## The stub
`stub/examples.ts` reads `docs/api/openapi.yaml` and returns its examples by operation and status, so a changed
example changes what the tests see. `stub/library.ts` adds templates the examples lack and keeps composed ones;
`stub/contract.ts` routes and refuses as the server would (401 without a 64-hex Bearer token, compose refusals in the
core's order). The project side: `project-routes.ts` (routes, closed request bodies), `projects.ts` (the operations
in the server's order: registry, denylist, lock, flag), `project-cases.ts` (the example projects and a hostile one),
`resolution.ts` (review, markers, plan identifier, diff lines). Tests use `stub.projects.editOnDisk` (then
`plan-changed`) and `failNextWrite` (any refusal).

## Testing
- Component tests mount `App` and click through it; a button is found by its text or `aria-label`. Two buttons with
  one text (the nav's "Compose" and a confirm button) make tests click the wrong one: name them apart.
- CodeMirror runs in happy-dom: `.cm-content`, `.cm-ctxm-hidden` and its `<style nonce>` elements can be asserted.
  style-mod mounts one `<style>` per document for the whole test file; an editor mounted without a nonce leaves the
  attribute an earlier one set. CodeMirror's `img.cm-widgetBuffer` is in every editor: assert on `script` or
  `[onerror]`, not `img`, for markup that must not render.
- The merge view also runs in happy-dom: `EditorView.findFromDOM(root.querySelector(".cm-merge-a"))` gives the
  result's editor, and a `dispatch` of changes edits it as typing would.
- In a browser, CodeMirror's inline sizes go through the CSSOM, which the CSP allows (`docs/web-ui.md`); how to check
  the page in Chrome against `ctxm serve`: `browser-check.md`.
