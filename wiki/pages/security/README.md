---
covers: [crates/**, web/**]
reviewed: 2026-10-11
---
# Security

Approved design (ADR-008, ADR-005). Managed files can run code (Claude Code hooks, `.mcp.json`, scripts, `.envrc`),
so a compromised server or subscribed source must not get code running unreviewed.

## Review
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation, or run with an explicit flag
  after a `--dry-run`.
- **Rule (ADR-008):** changes that can run code are marked prominently in every diff: hooks, permissions, MCP
  servers, executable files, `.envrc`, scripts. An optional policy may refuse auto-accepting them from
  subscriptions.

## Paths and uploads
- **Rule (ADR-008):** a target path never leaves the project folder (no `..`, no absolute paths, no symlink
  escapes).
- **Rule (ADR-008):** web conflict-resolution uploads carry only managed files; a denylist (`.env`, `*.key`, ...)
  and secret detection block uploads.

## Servers and credentials
- **Rule (ADR-008):** hosted mode resolutions are proposals; no agent on a machine accepts writes from the server.
- **Rule (ADR-008):** hosted server: HTTPS, authentication, revocable per-machine CLI tokens; local server binds to
  localhost.
- **Rule (ADR-005):** credentials live in the OS keyring or environment variables, never in the library or in
  `.ctxm/`.
