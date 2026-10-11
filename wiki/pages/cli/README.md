---
covers: [crates/cli/**]
reviewed: 2026-10-11
---
# CLI

The `ctxm` command, built with clap; planned (ADR-002, REQ-001 section 4).

## Commands in release 0.1
`apply`, `status`, `diff`, `update` (`--dry-run`, `--all <template>`), `resolve`, `unapply`.

- Works on a local library directly; later it can talk to a hosted server (ADR-002).
- **Rule (ADR-002):** apply, update and status run where the project lives.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation (or take an explicit flag after
  a `--dry-run`).
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.

Later: `promote` (local edit to library fragment) and pulling server proposals (REQ-001 section 5).

See `../core/history/README.md`, `../security/README.md`.
