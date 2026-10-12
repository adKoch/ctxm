---
covers: [web/src/**, web/stub/**, web/tests/**, web/scripts/**, web/index.html, web/vite.config.ts]
reviewed: 2026-10-12
---
# Structure of `web/`

Built in TSK-019. One page, no router: `App.svelte` keeps a trail of screens (`src/lib/navigation.ts`) with Back.

| Path | What it holds |
|---|---|
| `src/main.ts` | Reads the token and the style nonce, mounts `App` |
| `src/lib/api/` | `types.ts` (the contract's schemas, by hand), `client.ts` (the only network access) |
| `src/lib/session.ts` | Token from `#token=` and `sessionStorage`; nonce from the meta element |
| `src/lib/visible.ts` | The core's hidden set for the editor (`\u{X}`), mirrored from `is_hidden` |
| `src/lib/*.svelte` | `Shown` (a Label), `CodeView` (read-only CodeMirror), `ErrorBox` |
| `src/views/` | One screen each: library, template, preview, fragment, compose |
| `stub/` | The contract stub: tests and the Vite dev server use it, the build never does |
| `tests/` | Vitest in happy-dom; `helpers.ts` mounts the app against the stub |
| `scripts/check-dist.mjs` | The built page against the CSP |

## Conventions
- A screen loads with `{#await}` on a `$derived` call of the client; errors go to `ErrorBox` (`role="alert"`).
- The client takes raw strings (a Label's `raw`); screens never build URLs.
- `src/lib/api/types.ts` is kept in step with `docs/api/openapi.yaml` by hand. A field the contract adds needs a
  type change here and, when the stub serves it, nothing else: the stub reads the examples from the contract.
- Writes ask first: compose shows what will be stored and sends `composeTemplate` only on the user's confirmation;
  a refusal keeps the review open with the server's word and message.
- Text a user typed is shown back through `typedText` (hidden characters as `\u{X}`), since it has no `shown` form.

## The stub
`stub/examples.ts` reads `docs/api/openapi.yaml` and returns its examples by operation and status, so a changed
example changes what the tests see. `stub/library.ts` adds templates the examples lack (hostile names, a `.env`
fragment, every listed template browsable) and keeps composed ones; `stub/contract.ts` routes and refuses as the
server would (401 without a 64-hex Bearer token, compose refusals in the core's order).

## Testing
- Component tests mount `App` and click through it; a button is found by its text or `aria-label`. Two buttons with
  one text (the nav's "Compose" and a confirm button) make tests click the wrong one: name them apart.
- CodeMirror runs in happy-dom: `.cm-content`, `.cm-ctxm-hidden` and its `<style nonce>` elements can be asserted.
  style-mod mounts one `<style>` per document for the whole test file; an editor mounted without a nonce leaves the
  attribute an earlier one set.
- CodeMirror sets a few `style` attributes (for example `tab-size`), which `style-src` without `'unsafe-inline'`
  blocks in a browser; the editor still works. Worth a look in the milestone's browser check.
