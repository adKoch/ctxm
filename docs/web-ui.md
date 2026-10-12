# Web UI

The web UI in `web/` is a Svelte 5 + CodeMirror 6 single page, a client of the local server's API
(`api/openapi.yaml`, prose in `api/README.md`). Release 0.1 so far: browse the library, open a template and its
fragments, preview the flattened template, compose a new template by link or by copy.

## Build output (for the server)
`scripts/build.sh` builds it before the Rust workspace, into `web/dist/`:

| File | What it is |
|---|---|
| `web/dist/index.html` | The page, served at `/`. No inline script or style. |
| `web/dist/assets/index-<hash>.js` | The one script, referenced as `/assets/...` (same origin). |
| `web/dist/assets/index-<hash>.css` | The one stylesheet, referenced as `/assets/...`. |

What the server (`ctxm serve`, `crates/server`) does with them (its CSP is in `api/README.md`, Security):
- Embeds every file of `web/dist/` into the `ctxm` binary when it is compiled (`crates/server/build.rs`), so the
  binary needs no file beside it. `cargo build` without the UI built first gives a binary without a UI; `ctxm serve`
  then says so and `/` answers 404.
- Serve `index.html` for `/` with the CSP header and `X-Frame-Options: DENY`, after replacing the placeholder
  `__CTXM_CSP_NONCE__` (in `<meta name="ctxm-csp-nonce" content="__CTXM_CSP_NONCE__">`, the only occurrence) with
  the response's nonce, new for each response. The UI hands that nonce to CodeMirror, whose style elements carry it.
- Serve `assets/*` as they are, for `GET` only. Every response, page and assets included, has `Cache-Control:
  no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`, and is refused with 403 for a
  `Host` or `Origin` that is not the server's own.
- The CSP's `style-src` has no `'unsafe-inline'`, so the `style` attributes CodeMirror sets itself (tab size, gutter
  heights) are blocked by the browser: what they set does not take effect (a tab shows at the browser's default
  width), and the browser's console reports a CSP violation for each (TSK-019 review, TSK-018). The editor's own
  stylesheet, mounted with the nonce, applies.
- The UI's address is `http://127.0.0.1:<port>/#token=<64 hex digits>`. The UI reads the token once, keeps it in
  `sessionStorage`, removes the fragment from the address bar, and sends it as `Authorization: Bearer` on every
  `/api/v1` request; it makes no other request (`web/scripts/check-dist.mjs` checks the build for this).

`scripts/build.sh` fails when the built page breaks the CSP: an inline script or style, a URL outside the page's
origin, a `data:` URL in the stylesheet, a network API other than the API client's `fetch`, or a missing nonce
placeholder.

## Checks
All run through the scripts, inside the dev shell (`scripts.md`):

| Script | Web step |
|---|---|
| `scripts/build.sh` | `vite build` into `web/dist/`, then `web/scripts/check-dist.mjs` |
| `scripts/lint.sh` | `biome ci` (format and lint), `svelte-check` (TypeScript and Svelte warnings fail), no `{@html}` or HTML-parsing DOM call in `web/src/` |
| `scripts/test.sh` | `vitest run`: unit and component tests in `web/tests/` against the contract stub |
| `scripts/format.sh` | `biome check --write` in `web/` |

## Dependencies
npm packages are pinned by `web/package-lock.json`. The dev shell fetches exactly those (their URLs and integrity
hashes in the lock) through Nix, and `scripts/` link `web/node_modules/` to them; npm never installs. Run no
`npm install` in `web/`.

To add or update a package:
1. `cd web`, then `nix develop .. -c npm install --package-lock-only <package>@<range>` (with `-D` for a tool), so
   the flake's pinned Node and npm edit the lock. This changes only `package.json` and `package-lock.json`.
2. Leave the dev shell if you are in one, then run any script: entering the shell again builds the new packages. A
   script run in a shell entered before the lock changed stops and says so.
3. Name the dependency in the task's submission (ADR-012).

## Manual check against the contract stub
`web/stub/` answers the library operations from the examples in `api/openapi.yaml`, plus its own cases: hostile
names (an RLO, a zero-width space, markup), a fragment with an RLO, ZWSP, NBSP and NUL in its content, a withheld
`.env` fragment, and refusals for compose. The tests use it; so does the Vite dev server:

1. `nix develop`, then `scripts/test.sh` once (it links `web/node_modules/`).
2. `cd web && node_modules/.bin/vite`
3. Open `http://localhost:5173/#token=` followed by any 64 hex digits (for example 64 times `a`).

The stub keeps composed templates until the dev server stops. Without a token the page says to open the address
`ctxm serve` printed; a token the server refuses shows its `unauthorized` message.
