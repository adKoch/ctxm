---
covers: [crates/server/**, web/**, docs/api/README.md]
reviewed: 2026-11-02
---
# Local server security

Contract written in TSK-017 (ADR-008; `docs/api/README.md`, Security). The local server runs on the user's machine
and can write the library and project files; any web page the user opens can send requests to `127.0.0.1`, so the
server must tell its own UI from everything else. The rules it builds on: `../security/README.md`.
How it is built: `guard.md`.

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

## What it may write
- `composeTemplate`: one library commit, no project file.
- `setTemplateDescription` (REQ-003 §2.3, TSK-072): one library commit changing only a local template's
  `description`, read at the commit the page names (`readAt`); a library changed since is `409 library-changed`,
  uncommitted user changes of that `template.toml` are `409 unsaved-changes` and stay.
- `createTemplate`, `saveTemplate` (REQ-004, TSK-084): one library commit holding one template's `template.toml`
  and its own fragment files under `local/fragments/<name>/`, read at `readAt`; refused alike when stale or over
  uncommitted user work. Written content for a denylisted path or target is `403 denied-path`
  (`template-editor-api.md`). `checkTemplate` (TSK-093) plans the same body and writes nothing; it is guarded and
  refuses denylisted content as they do.
- `resolveConflict`: one managed file the lock marks conflicted, and the lock, all or nothing, and only the plan
  `planResolution` returned (its review: change, `EXECUTABLE`, code marks, diff), named by `planId`. A file changed
  since is `409 plan-changed`.
- Nothing else: apply, update and unapply stay with the CLI and its question (`api-writes.md`).
- Projects are only the registered ones; any other path is `not-registered`, never read.
- Content of a denylisted path (last segment `.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, SSH private key
  names) is never sent or accepted, but the file is still listed: status as usual, diffs and fragments with
  `withheld: true` and no content; `getConflict` and a resolution with content are `403 denied-path` (table:
  `docs/api/README.md`, Denylist). Secret detection is for uploads to a hosted server (later): local
  content never leaves the machine.
