---
covers: [crates/cli/**, docs/**]
reviewed: 2026-11-29
---
# CLI

The `ctxm` command, built with clap (ADR-002, ADR-014, REQ-001 section 4). The CLI only wires adapters to the core: no
merge or library logic lives in it. Commands without a page in the table: `templates`, `show`, `library init`,
`config library` (TSK-027); `status` and `diff` (`../core/history/status-and-diff/README.md`); `resolve`
(`../core/history/resolve.md`); `serve` (`../server/local-server.md`: it resolves the library and the registry as the
other commands do); `version` (prints clap's `render_version()`, so it cannot differ from `--version`). Crate layout:
`cli.rs` (clap: the commands; arguments in `commands/<command>/arguments.rs`), `assignment.rs` (`NAME=VALUE`),
`reviewed_run.rs` (stdout not open), `commands/` (one file per command), `environment.rs`, `location.rs`, `config.rs`,
`output.rs`, `porcelain.rs` (and `porcelain/`), `registry.rs` (the registry file), `replacement.rs`, `usage.rs`,
`exit.rs`. User-facing page: `docs/cli.md`. E2e tests: `tests/e2e/tests/cli.rs`, `cli_library*.rs`, `cli_templates.rs`,
`cli_status.rs`, `cli_diff.rs`, `cli_resolve.rs`, `cli_apply*.rs`, `cli_update*.rs`, `cli_unapply*.rs`, `cli_draft*.rs`,
`cli_several_templates_update.rs` and `cli_journey.rs`; all use `ctxm_e2e::cli_sandbox`
(`tests/e2e/src/cli_sandbox.rs`), which builds the binary once and runs it with an empty environment holding only a
temporary HOME (and the variables a test sets), so the owner's real directories are never touched.

Module visibility: `commands.rs` declares `mod status;` privately and `porcelain.rs` re-exports `draft` through an
explicit `pub use` list, so a helper in `commands/status.rs` is unreachable from `porcelain/**`, a new `pub fn` in
`porcelain/draft.rs` is unreachable from `commands/**`, and `commands/draft/printed` is private to `draft/`. A rule both
plain text and porcelain need puts `porcelain.rs` (or `commands/draft.rs`) in the task's scope; without it a one-line
predicate would be copied; `kept_unmanaged` lives in `porcelain/draft.rs`, exported through `porcelain`, for that
reason. `PreviewFile::managed` comes from the core (`draft/preview.rs`); the apply review of a draft recomputes
`history.file(path).is_some()`.

| Item | What it covers |
|---|---|
| `library-commands/` | Where the library and the project history live, `library init`, `config` (`config-library.md`); `ctxm template new` and `template add` (`template-command.md`); `ctxm template release` (`template-release/`); `ctxm library status` and the version list of `show` (`library-status.md`) |
| `output-and-exit-codes/` | Colours, `--porcelain`, writing, exit codes (`README.md`); escaping and its grammars (`escaping.md`); the porcelain records, their modules and kinds (`porcelain.md`, `porcelain-kinds.md`, `usage-line.md`) |
| `apply-command/` | `ctxm apply`: the flow, `--dry-run`/`--yes`, tests; `review.md`: the review and question; `plans-and-questions.md`: where plans, identifiers, questions, stale plans and risky marks are described |
| `update-command/` | `ctxm update` and `diff --incoming`: up to date, conflicts; `sharing.md`: what it takes from apply |
| `unapply-command/` | `ctxm unapply`, `--take-original`, `--template`; the session shared by apply, update and unapply |
| `update-all/` | `ctxm update --all` (flags, git warning, stop at conflicts, summary) and the registry file |
| `draft-command/` | `ctxm draft`: edits, the preview with line marks, `--out`, drop |

## Commands in release 0.1 (ADR-014)
`apply <template> [--var k=v]`, `status`, `diff [--incoming | --local] [file]`, `update [--dry-run] [--all <template>]`,
`resolve <file>`, `unapply [file]`, `templates`, `show <template>`, `library init`, `config`; and `serve` (REQ-001
§4.8, the local web UI).

- Commands act on the current directory's project, or on `-C <dir>` (as git does).
- `templates` lists the library's templates; `show` prints a template's flattened entries
  (`../core/library/joining.md`).
- Works on a local library directly; later it can talk to a hosted server (ADR-002).
- **Rule (ADR-002):** apply, update and status run where the project lives.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation (or take an explicit flag after
  a `--dry-run`); the review step in full: `../core/history/update-and-unapply.md`.
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.

## `template new` and `template add`
Planned by the core and stored in one commit: `library-commands/template-command.md`.

Later: `promote` (local edit to library fragment) and pulling server proposals (REQ-001 section 5). The CLI and the
web UI share one plan and porcelain format (ADR-014).

See `../core/history/README.md`, `../security/README.md`.
