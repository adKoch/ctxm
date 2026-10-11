---
covers: [crates/server/**]
reviewed: 2026-10-11
---
# Server

An axum server: REST API, serves the web UI, owns a git-backed library; planned (ADR-002).

- Local server in 0.1, bound to localhost; hosted server later (ADR-008, REQ-001).
- **Rule (ADR-008):** the local server binds to localhost.
- **Rule (ADR-008):** a hosted server uses HTTPS, authentication and revocable per-machine CLI tokens.
- **Rule (ADR-008):** web conflict resolutions are proposals applied only by the CLI after approval.
- **Rule (ADR-002):** a server cannot reach other machines' project folders; the CLI reports project state to it.

See `../architecture/modes.md`, `../web-ui/README.md`.
