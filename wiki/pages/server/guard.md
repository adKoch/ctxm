---
covers: [crates/server/src/guard.rs, crates/server/src/secret.rs, tests/e2e/tests/server_security.rs, tests/e2e/tests/server_ui.rs, tests/e2e/tests/server_refused_writes.rs, tests/e2e/tests/server_library_write_guards.rs, crates/server/tests/contract/author_check_guards.rs]
reviewed: 2026-11-02
---
# The request guard (as built)

The rules are in `local-security/README.md` (ADR-008); this page is how TSK-018 built them.

- One middleware in front of the API and the UI checks, in this order: `Host`, `Origin` (both compared lowercase
  against `127.0.0.1:<port>` and `localhost:<port>`), `OPTIONS` on any path, the token on `/api/` paths (compared
  in constant time, `secret.rs`), then the body: any `Content-Length` over 0 or a `Transfer-Encoding` needs
  `application/json` (parameters allowed), and a declared length over 16 MiB is 413 before routing.
- It adds `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer` to every
  response, refusals and UI files included; the page also gets the CSP and `X-Frame-Options: DENY`.
- Token: 32 bytes from the OS (`getrandom`), 64 hex digits. Nonce: 16 bytes, 32 hex digits, a valid CSP nonce.
- Tests: `tests/e2e/tests/server_security.rs` (one hostile construct each), `server_ui.rs` (headers, nonce, assets,
  the socket on `127.0.0.1` only, read from `/proc/net/tcp`), `server_refused_writes.rs` (a reviewed resolution
  refused without the token or for a foreign Host or Origin, then written from the UI);
  `server_library_write_guards.rs` does the same for the library writes, plus a form body and other methods.
  The contract binary holds the guard tests of the template check: `crates/server/tests/contract/author_check_guards.rs`
  (raw hostile requests, see `server-tests.md`). The 415 for a non-JSON body comes before any extractor's 400, an order
  the stub copies.
  Checks run in that order, so a test of one rule sends only that construct: a foreign Origin hides the OPTIONS
  rule (TSK-018 review).

See `local-server.md`.
