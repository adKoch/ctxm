# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| `0.9.x` | Yes |
| `< 0.9.0` | No |

## Reporting a vulnerability

Please report security vulnerabilities privately using [GitHub Security Advisories](https://github.com/adKoch/ctxm/security/advisories/new).

Do not open a public GitHub issue for suspected security vulnerabilities. Include a clear description of the issue, reproduction steps or a minimal proof of concept, and any affected commands or endpoints.

## Security posture

`ctxm` is designed for local, offline use with untrusted or third-party templates kept behind explicit review boundaries:

- **Loopback-only Web UI & API:** `ctxm serve` binds strictly to `127.0.0.1` and requires a fresh per-run 256-bit bearer token on API requests, alongside `Host` and `Origin` checks and a strict Content Security Policy.
- **Sensitive-file denylist:** Known secret and credential paths (such as `.env`, `*.key`, and similar patterns) are withheld from template writes.
- **Strict template sandbox:** Template rendering uses MiniJinja with strict undefined handling and no filesystem or network access from expressions.
- **Path-safety validation:** Rendered target paths and template links are validated against traversal, absolute paths, and symlinks; project writes refuse to follow symlinks.
- **Reviewed plans before writes:** Mutating CLI operations (`apply`, `update`, `unapply`, `template release`) print a plan — flagging files that can run code — and require confirmation or an exact plan identifier (`--yes <id>`) before writing atomically.
- **Offline dependency audits:** `scripts/audit.sh` checks both `Cargo.lock` and `web/package-lock.json` offline against pinned advisory databases via `cargo-audit` and `osv-scanner`.
