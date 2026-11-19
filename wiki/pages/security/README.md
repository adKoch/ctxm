---
covers: [crates/**, web/**]
reviewed: 2026-10-12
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
- The apply plan marks a file (`CodeRisk`, `crates/core/src/apply/code.rs`, TSK-014) when it is written
  executable, is named `.envrc` or `.mcp.json`, is `.claude/settings.json` or `.claude/settings.local.json` (hooks,
  permissions), starts with `#!` (a leading BOM looked past), or has a `.git` segment in its path (hooks, config).
  Templates may target `.git/` (ADR-015): such a target is allowed and carries this mark. Reserved paths (a template
  keeping a folder untouched) are later research.
  Names compare ignoring ASCII case, as a case-insensitive file system would open them. The plan counts the created
  or modified files with a mark (`../core/history/plans/apply-plan.md`).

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
- The local server's contract (TSK-017, `docs/api/README.md`) adds to binding: a token per start sent as a bearer
  header, `Host` and `Origin` checks, no CORS, and writes limited to a library compose and a reviewed resolution of
  one conflicted file; how and why: `../server/local-security/README.md`. Web uploads stay local in 0.1 (only managed
  files, denylisted paths refused); secret detection comes with the hosted server.
