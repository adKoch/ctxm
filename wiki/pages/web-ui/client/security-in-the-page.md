---
covers: [web/src/lib/Shown.svelte, web/src/lib/markdown/**, web/src/lib/session.ts, web/scripts/check-dist.mjs, scripts/lib/web.sh]
reviewed: 2026-11-20
---
# Security in the page

Where the CSP, outside text, the Markdown allowlist and the address rules are described and checked; the rules are
`.claude/rules/web-ui.md` and `.claude/rules/network-security.md`.

- **CSP:** the server sets it (`default-src 'self'; style-src 'self' 'nonce-<n>'; frame-ancestors 'none'`,
  `../../server/local-security/README.md`). The built page holds the placeholder `__CTXM_CSP_NONCE__` in
  `<meta name="ctxm-csp-nonce">`; CodeMirror takes the nonce (`README.md`). `web/scripts/check-dist.mjs`, run by
  `scripts/build.sh` and in the flake's `webDist` build, checks the built page: no inline script or style, nothing
  loaded from another origin, no `data:` URL, no network call besides the API client's, the nonce element present.
- **Outside text:** a template's or a path's text is shown only as a `Label`'s `shown` through `Shown.svelte`, or as
  an already escaped `DiffLine` or message; `raw` is never displayed. `scripts/lint.sh` fails on `{@html`, `.innerHTML`,
  `.outerHTML`, `insertAdjacentHTML` and `document.write` in `web/src` (`README.md`, `../screens/structure/README.md`).
- **Rich text:** the one renderer is markdown-it with raw HTML off; its HTML is parsed in an inert document and rebuilt
  element by element from an allowlist; links keep `http:`, `https:` and `mailto:` only and get `rel="noopener
  noreferrer"`; images are never loaded (`../markdown/README.md`, tests: `../checks/markdown-checks.md`).
- **Addresses:** the token lives in the first `#token=` fragment and then in `sessionStorage`, never in a `#/` screen
  address; a `Label`'s `shown` is never taken from an address (`../screens/addresses/README.md`, `session.ts`).
- **Real browser:** `../checks/browser-check.md` shows the page loading under the real CSP.
