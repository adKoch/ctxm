---
covers: [crates/server/**, docs/api/**]
reviewed: 2026-11-02
---
# Server

An axum server: REST API, serves the web UI, reads and writes the git-backed library (ADR-002). Release 0.1 has the
local server only (`ctxm serve`, built in TSK-018 as `crates/server`); the hosted server is later (ADR-008, REQ-001
§5). Its API is written
down before it is built: `docs/api/openapi.yaml` (the contract, checked by `scripts/check-api.sh`) and
`docs/api/README.md` (needs, core functions, text rule, security, CLI-only commands). Both are the reference; the
pages here summarise them for the server's builders.

- **Rule (ADR-008):** the local server binds to localhost.
- **Rule (ADR-008):** a hosted server uses HTTPS, authentication and revocable per-machine CLI tokens.
- **Rule (ADR-008):** a conflict resolved in the web UI against a hosted server is a proposal, applied only by the CLI
  after approval.
- The local server may write the resolution the user made in the web UI, which the CLI then sees as resolved
  (REQ-001 section 6; Leader reading of ADR-008 decision 3, TSK-017 Log).
- **Rule (ADR-002):** a server cannot reach other machines' project folders; the CLI reports project state to it.

| Item | What it covers |
|---|---|
| `api-contract.md` | The contract: shape, text kinds, how it is checked |
| `api-writes.md` | The core pieces built for the server, the writes, what stays CLI-only |
| `draft-api.md` | Several templates, the own layer and the draft's preview in the answers (contract 0.6.0, TSK-162) |
| `local-security/` | How the local server keeps other web pages and origins out (`README.md`); what it may write and send, the denylist (`writes.md`) |
| `guard.md` | The request guard as built: check order, headers, token and nonce, its tests |
| `local-server.md` | `crates/server` as built (TSK-018): layout, what it takes from the CLI, conventions |
| `server-tests.md` | The server's contract tests, e2e guard and hostile-request tests, and their fixtures |
| `template-editor-api.md` | The template editor's read, create and save (TSK-084): order of checks, marks, the stub |
| `template-editor-stub.md` | What the contract stub repeats of the editor's operations, and what it does not |

See `../architecture/modes.md`, `../web-ui/README.md`, `../security/README.md`.
