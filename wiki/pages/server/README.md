---
covers: [crates/server/**]
reviewed: 2026-10-12
---
# Server

An axum server: REST API, serves the web UI, owns a git-backed library; planned (ADR-002).

- Local server in 0.1, bound to localhost; hosted server later (ADR-008, REQ-001).
- **Rule (ADR-008):** the local server binds to localhost.
- **Rule (ADR-008):** a hosted server uses HTTPS, authentication and revocable per-machine CLI tokens.
- **Rule (ADR-008):** a conflict resolved in the web UI against a hosted server is a proposal, applied only by the CLI
  after approval.
- The local server may write the resolution the user made in the web UI, which the CLI then sees as resolved
  (REQ-001 section 6; Leader reading of ADR-008 decision 3, TSK-017 Log).
- **Rule (ADR-002):** a server cannot reach other machines' project folders; the CLI reports project state to it.

See `../architecture/modes.md`, `../web-ui/README.md`.
