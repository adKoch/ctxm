---
covers: [crates/cli/**, crates/server/**]
reviewed: 2026-11-29
---
# Local and hosted modes

Release 0.1 is local only; hosted mode is later (REQ-001 section 5).

## Local
The CLI works on the local library directly. The local server (axum) owns a git-backed library, serves the web UI
and binds to localhost (ADR-002, ADR-008).

## Hosted (later)
A separately set up server is a git remote plus the web UI and API; sync is push and pull (ADR-005). The CLI then
talks to it and reports project state to it.

- **Rule (ADR-002):** apply, update and status run where the project lives; a hosted server cannot reach project
  folders on other machines.
- **Rule (ADR-008):** a conflict resolved in the web UI against a hosted server is a proposal; the CLI pulls it, shows
  the diff and applies it after the user approves.
- **Rule (ADR-008):** no agent on a machine accepts writes from the server.

See `../security/README.md`, `../server/README.md`, `../cli/README.md`.
