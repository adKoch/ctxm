---
covers: [crates/cli/**, docs/**]
reviewed: 2026-10-11
---
# CLI

The `ctxm` command, built with clap; planned (ADR-002, ADR-014, REQ-001 section 4). The CLI only wires adapters to
the core: no merge or library logic lives in it.

| Item | What it covers |
|---|---|
| `library-and-config.md` | Where the library and the project history live; `library init`, `config` |
| `output-and-exit-codes.md` | Colours, `--porcelain`, escaping, exit codes |

## Commands in release 0.1 (ADR-014)
`apply <template> [--var k=v]`, `status`, `diff [--incoming | --local] [file]`, `update [--dry-run] [--all <template>]`,
`resolve <file>`, `unapply [file]`, `templates`, `show <template>`, `library init`, `config`.

- Commands act on the current directory's project, or on `-C <dir>` (as git does).
- `templates` lists the library's templates; `show` prints a template's flattened entries
  (`../core/library/joining.md`).
- Works on a local library directly; later it can talk to a hosted server (ADR-002).
- **Rule (ADR-002):** apply, update and status run where the project lives.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation (or take an explicit flag after
  a `--dry-run`); the review step in full: `../core/history/update-and-unapply.md`.
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.

Later: `promote` (local edit to library fragment) and pulling server proposals (REQ-001 section 5). The CLI and the
web UI share one plan and porcelain format (ADR-014).

See `../core/history/README.md`, `../security/README.md`.
