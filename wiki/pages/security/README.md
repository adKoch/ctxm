---
covers: [crates/**, web/**]
reviewed: 2026-11-27
---
# Security

The security rules and design of `ctxm` (ADR-008, ADR-005); the local server and the review of code-running changes are
built, the hosted server is later. Managed files can run code (Claude Code hooks, `.mcp.json`, scripts, `.envrc`),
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
  or modified files with a mark (`../core/history/plans/apply/README.md`).
- The same `CodeRisk` marks a library write that can reach projects: `template add` marks the entries it adds
  (`crates/cli/src/commands/template/`) and the release review marks each released file, per project path an entry
  lands it at (`release_plan/marks.rs`), because a release is the gate to projects. The marks are in the review, the
  records (`mark`) and the count.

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

## Pages
| Item | What it covers |
|---|---|
| `trust-boundaries.md` | Where outside input enters, where it is checked, the refusal kinds, where the guard lives |
| `verification.md` | What counts as a boundary change, the abuse cases and their tests, what the release-tester tries |
| `dependencies.md` | Approval, pinning, licences, notices and the audit's place in review |
| `audit/` | How `scripts/audit.sh` decides, its boundary and abuse cases, the advisory refresh, extending it |

Secrets: no credential is stored by 0.7 (the hosted server and its tokens are later), so the keyring rule (ADR-005)
has no code yet; the denylist and what the local server withholds are in `../server/local-security/writes.md`;
secret detection is not built. Servers: `../server/local-security/README.md`, `../server/local-security/guard.md`. Paths
and
writes: `../core/history/project-files/write-refusals.md`, `../architecture/project-fs-adapter.md`.
