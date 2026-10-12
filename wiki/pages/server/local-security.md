---
covers: [crates/server/**, web/**, docs/api/README.md]
reviewed: 2026-10-12
---
# Local server security

Contract written in TSK-017 (ADR-008; `docs/api/README.md`, Security). The local server runs on the user's machine
and can write the library and project files; any web page the user opens can send requests to `127.0.0.1`, so the
server must tell its own UI from everything else. The rules it builds on: `../security/README.md`.

## Keeping other pages out
- Binds `127.0.0.1` only (ADR-008); no option to bind another address in 0.1.
- A random 256-bit token per start, printed only in the URL fragment (`#token=`), which a browser never sends; the UI
  keeps it in `sessionStorage` and sends `Authorization: Bearer`. Missing or wrong: 401. No cookies, so the browser
  never attaches credentials on its own (no CSRF through cookies). `ctxm serve` prints the address and never opens a
  browser with it: an `xdg-open` argument shows the token in the process list to other local users.
- `Host` must be `127.0.0.1:<port>` or `localhost:<port>` on every request, UI files included: a DNS-rebinding page
  reaches the server under its own host name and is refused (403). An `Origin` other than the server's is 403.
- No `Access-Control-Allow-*` header ever, `OPTIONS` is 403: another origin cannot send the token header nor read a
  response. Bodies must be `application/json` (415), which a plain HTML form cannot send; over 16 MiB is 413.
- `Cache-Control: no-store` and `nosniff` on API responses; the UI page has a CSP of `default-src 'self';
  style-src 'self' 'nonce-<n>'; frame-ancestors 'none'`, the nonce new per response and in a `<meta
  name="ctxm-csp-nonce">` for CodeMirror's `EditorView.cspNonce`; no inline script, no Svelte transitions.

## As built (TSK-018, `crates/server/src/guard.rs`)
- One middleware in front of the API and the UI checks, in this order: `Host`, `Origin` (both compared lowercase
  against `127.0.0.1:<port>` and `localhost:<port>`), `OPTIONS` on any path, the token on `/api/` paths (compared
  in constant time, `secret.rs`), then the body: any `Content-Length` over 0 or a `Transfer-Encoding` needs
  `application/json` (parameters allowed), and a declared length over 16 MiB is 413 before routing.
- It adds `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer` to every
  response, refusals and UI files included; the page also gets the CSP and `X-Frame-Options: DENY`.
- Token: 32 bytes from the OS (`getrandom`), 64 hex digits. Nonce: 16 bytes, 32 hex digits, a valid CSP nonce.
- Tests: `tests/e2e/tests/server_security.rs` (one hostile construct each), `server_ui.rs` (headers, nonce, assets,
  the socket on `127.0.0.1` only, read from `/proc/net/tcp`), `server_refused_writes.rs` (a reviewed resolution
  refused without the token or for a foreign Host or Origin, then written from the UI). Checks run in that order, so
  a test of one rule sends only that construct: a foreign Origin hides the OPTIONS rule (TSK-018 review).

## What it may write
- `composeTemplate`: one library commit, no project file.
- `resolveConflict`: one managed file the lock marks conflicted, and the lock, all or nothing, and only the plan
  `planResolution` returned (its review: change, `EXECUTABLE`, code marks, diff), named by `planId`. A file changed
  since is `409 plan-changed`.
- Nothing else: apply, update and unapply stay with the CLI and its question (`api-contract.md`).
- Projects are only the registered ones; any other path is `not-registered`, never read.
- Content of a denylisted path (last segment `.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, SSH private key
  names) is never sent or accepted, but the file is still listed: status as usual, diffs and fragments with
  `withheld: true` and no content; `getConflict` and a resolution with content are `403 denied-path` (table:
  `docs/api/README.md`, Denylist). Secret detection is for uploads to a hosted server (later): local
  content never leaves the machine.
