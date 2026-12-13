---
covers: [crates/cli/**, docs/**]
reviewed: 2026-12-13
---
# CLI

The `ctxm` command-line entrypoint, built with clap (ADR-002, ADR-014, REQ-001 §4), wiring `core`, `library-git`,
`project-fs` and `server` with no merge or library logic of its own.

## How it works and boundaries
Each command resolves the library location (`config.rs`, `location.rs`) and project folder (current directory or
`-C <dir>`, as git does), invokes pure `core` planning or query functions over the adapters, renders human or
`--porcelain` output, and runs the review/confirmation flow before writing. Commands without a dedicated folder below:
`templates`, `show`, `library init`, `config library`, `status` and `diff`
(`../core/history/status-and-diff/README.md`), `resolve` (`../core/history/resolve.md`), `serve`
(`../server/local-server.md`) and `version` (prints clap's `render_version()`, matching `--version`). User reference:
`docs/cli.md`.

## Key invariants and rules
- **Rule (ADR-002):** `apply`, `update` and `status` run where the project lives.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation (or take `--yes <id>` after
  `--dry-run`); full review flow in `../core/history/update-and-unapply.md`.
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.
- **Shared format (ADR-014):** CLI and web UI share one plan and porcelain vocabulary; exit 2 is reserved strictly for
  `conflicts-left` (`output-and-exit-codes/README.md`).

| Item | What it covers |
|---|---|
| `architecture-and-gotchas.md` | Crate layout, e2e `cli_sandbox`, design rationale and module-visibility / stdout gotchas |
| `library-commands/` | Library and history paths, `library init`, `config`, `template new`/`add`, `template release`, `library status` and `show` versions |
| `output-and-exit-codes/` | Colours, `--porcelain`, escaping, exit codes, porcelain records/kinds and usage lines |
| `apply-command/` | `ctxm apply`: flow, `--dry-run`/`--yes`, review/question, plans, identifiers, stale plans and pins |
| `update-command/` | `ctxm update` and `diff --incoming`: up to date, conflicts, code shared with apply |
| `unapply-command/` | `ctxm unapply`, `--take-original`, `--template` and the session shared with apply and update |
| `update-all/` | `ctxm update --all` (flags, git warning, stop at conflicts, summary) and the registry file |
| `draft-command/` | `ctxm draft`: edits, variable values, preview with line marks, `--out`, drop |

Later: `promote` (local edit to library fragment) and pulling server proposals (REQ-001 §5). See
`../core/history/README.md`, `../security/README.md` and `../owner/design-rationale.md`.
