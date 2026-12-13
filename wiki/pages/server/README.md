---
covers: [crates/server/**, docs/api/**]
reviewed: 2026-12-13
---
# Server

An axum HTTP server (`crates/server`, started by `ctxm serve`) providing the REST API, serving the embedded `web/dist/`
UI, and reading/writing the git-backed library through `core` (ADR-002); the hosted server is later (ADR-008, REQ-001
§5).

## How it works, boundaries and gotchas
`ctxm serve` wires `core`, `library-git` and `project-fs` into an axum router bound to localhost. Its HTTP contract is
defined contract-first in `docs/api/openapi.yaml` (checked by `scripts/check-api.sh`) and `docs/api/README.md`, with
shared fixed words verified three-way across `core/src/words.rs`, OpenAPI and `web/`. All mutating and reading routes
sit behind a fail-closed request guard (origin, per-session token and nonce checks, `local-security/guard.md`) and a
sensitive-file denylist; CLI-only operations (`apply`, `update`, `unapply`, `template release`) stay out of the API.
Known gotchas:
- `web/stub/` repeats server validation checks for offline UI tests and must mirror the server's check order
  (`template-editor/stub.md`).
- `ClashPin` in OpenAPI uses `oneOf` with a discriminator and per-variant `const` `kind` (no separate `PinKind` enum).
- A lost release commit on a template currently fails every read of that template with HTTP 500 (`template-versions/`).

## Rules
- **Rule (ADR-008):** the local server binds to localhost.
- **Rule (ADR-008):** a hosted server uses HTTPS, authentication and revocable per-machine CLI tokens.
- **Rule (ADR-008):** a conflict resolved in the web UI against a hosted server is a proposal, applied only by the CLI
  after approval.
- The local server may write the resolution the user made in the web UI, which the CLI then sees as resolved
  (REQ-001 §6; ADR-008 decision 3).
- **Rule (ADR-002):** a server cannot reach other machines' project folders; the CLI reports project state to it.

| Item | What it covers |
|---|---|
| `api-contract.md` | The contract: shape, text kinds, how it is checked |
| `api-writes.md` | The core pieces built for the server, the writes, what stays CLI-only |
| `draft-api.md` | Several templates, the own layer and the draft's preview in the answers (`clashes` in 0.7.0) |
| `local-security/` | Origin/page isolation (`README.md`); writes and denylist (`writes.md`); request guard check order, headers, token, nonce (`guard.md`) |
| `local-server.md` | `crates/server` layout, what it takes from the CLI, conventions |
| `plan-warnings/` | Clash warnings in plan replies (`clashes`, contract 0.7.0): shape, reading order, extending and tests |
| `server-tests.md` | Contract tests, e2e guard and hostile-request tests, and their fixtures |
| `template-editor/` | Template editor read, create and save: check order, marks (`README.md`); contract stub mirror (`stub.md`) |
| `template-versions/` | Template versions and read-only versioned reads (contract 0.7.0): check order, stub, extending |

See `../architecture/modes.md`, `../web-ui/README.md`, `../security/README.md`.
