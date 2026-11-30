---
covers: [crates/server/src/guard.rs, crates/server/src/secret.rs, crates/server/src/api/request.rs, crates/server/src/api/request/**, crates/server/tests/contract/query_fields.rs, crates/server/tests/contract/query_calls.rs, tests/e2e/tests/server_security.rs, tests/e2e/tests/server_ui.rs, tests/e2e/tests/server_refused_writes.rs, tests/e2e/tests/server_library_write_guards.rs, crates/server/tests/contract/author_check_guards.rs]
reviewed: 2026-11-30
---
# The request guard (as built)

The rules are in `README.md` (ADR-008); this page is how TSK-018 built them.

- One middleware in front of the API and the UI checks, in this order: `Host`, `Origin` (both compared lowercase
  against `127.0.0.1:<port>` and `localhost:<port>`), `OPTIONS` on any path, the token on `/api/` paths (compared
  in constant time, `secret.rs`), then the body: any `Content-Length` over 0 or a `Transfer-Encoding` needs
  `application/json` (parameters allowed), and a declared length over 16 MiB is 413 before routing.
- It adds `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer` to every
  response, refusals and UI files included; the page also gets the CSP and `X-Frame-Options: DENY`.
- Token: 32 bytes from the OS (`getrandom`), 64 hex digits. Nonce: 16 bytes, 32 hex digits, a valid CSP nonce.
- Tests: `tests/e2e/tests/server_security.rs` (one hostile construct each), `server_ui.rs` (headers, nonce, assets, the
  socket on `127.0.0.1` only, read from `/proc/net/tcp`), `server_refused_writes.rs` (a reviewed resolution refused
  without the token or for a foreign Host or Origin, then written from the UI); `server_library_write_guards.rs` does
  the same for the library writes, plus a form body and other methods. The contract binary holds the guard tests of the
  template check: `crates/server/tests/contract/author_check_guards.rs` (raw hostile requests, see
  `../server-tests.md`). The 415 for a non-JSON body comes before any extractor's 400 (the query's included), an order
  the stub copies: `web/stub/guard.ts` answers it before `queryRefusal`, comparing the type's essence as the guard does
  (`isJson`, which the stub's body checks share). Checks run in that order, so a test of one rule sends only that
  construct: a foreign Origin hides the OPTIONS rule (TSK-018 review).
- **Closed queries** (network-security rules 1 and 3): past the guard, every operation reads its query through
  `Params<T>` (`crates/server/src/api/request.rs`), before the body and before the operation runs. A field `T` does not
  declare is `400 bad-request` with the one-line message `unknown query parameter "x"`, the name escaped, quoted and cut
  after 40 printed characters, so a backtick or a long name cannot break out of the line, and the value never shown; a
  field given twice is "a query parameter is given twice"; a required one left out is `missing query parameter "name"`
  (its name is the contract's); a value the deserializer cannot read is "a query parameter has a value the operation
  cannot read", with no axum text (`request/words.rs`). The declared names are read from `T`'s `Deserialize`
  (`request/declared.rs`), and `T` keeps `deny_unknown_fields` as well. Then axum's own reader reads `T` through a
  wrapper that keeps serde's `missing_field` call (`request/classified.rs`): a missing field is told by structure,
  never by serde's or axum's words, every value keeps that reader's rules (an `Option` beside a missing field is
  read), and an unreadable value, met while the fields are read, wins over a missing one, met at their end, as in
  v0.8.0. An operation that declares none takes
  `_: Params<NoParameters>`; a new operation takes one of the two and lists `400` in the contract. The stub's
  `queryRefusal` (`web/stub/parameters.ts`) reads each operation's parameters, required or not, and their `enum`, from
  the contract and says the same words in the same order (an unreadable value before a missing one); no operation's list
  is written by hand there. The words of an unknown `evil` and of an unreadable value (`checkTemplate`'s `save=copy`)
  are the contract's `BadRequest` examples `undeclaredParameter` and `unreadableValue`, which the server and the stub
  tests compare whole. Tests: `query_fields.rs`, `query_required.rs`, `author_check.rs` (`../server-tests.md`) and
  `web/tests/query-fields.test.ts`.

See `../local-server.md`.
