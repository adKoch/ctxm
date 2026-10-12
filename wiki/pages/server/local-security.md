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
  never attaches credentials on its own (no CSRF through cookies).
- `Host` must be `127.0.0.1:<port>` or `localhost:<port>` on every request, UI files included: a DNS-rebinding page
  reaches the server under its own host name and is refused (403). An `Origin` other than the server's is 403.
- No `Access-Control-Allow-*` header ever, `OPTIONS` is 403: another origin cannot send the token header nor read a
  response. Bodies must be `application/json` (415), which a plain HTML form cannot send; over 16 MiB is 413.
- `Cache-Control: no-store` and `nosniff` on API responses; the UI page has a CSP of `default-src 'self';
  frame-ancestors 'none'`.

## What it may write
- `composeTemplate`: one library commit, no project file.
- `resolveConflict`: one managed file the lock marks conflicted, and the lock, all or nothing, and only the plan
  `planResolution` returned (its review: change, `EXECUTABLE`, code marks, diff), named by `planId`. A file changed
  since is `409 plan-changed`.
- Nothing else: apply, update and unapply stay with the CLI and its question (`api-contract.md`).
- Projects are only the registered ones; any other path is `not-registered`, never read.
- Content of a denylisted path (`.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, SSH private key names) is
  never sent or accepted (`403 denied-path`). Secret detection is for uploads to a hosted server (later): local
  content never leaves the machine.
