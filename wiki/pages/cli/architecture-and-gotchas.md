---
covers: [crates/cli/src/**, tests/e2e/src/cli_sandbox.rs]
reviewed: 2026-12-13
---
# CLI layout, rationale and gotchas

Internal layout of `crates/cli`, how its sandboxed end-to-end tests work, design rationale and non-obvious module and
I/O gotchas.

## Crate layout and flows
`cli.rs` defines the clap tree (per-command argument structs in `commands/<command>/arguments.rs`). Supporting modules:
`assignment.rs` (`NAME=VALUE` parsing), `reviewed_run.rs` (handling closed stdout), `commands/` (one file or folder
per command), `environment.rs`, `location.rs`, `config.rs`, `output.rs`, `porcelain.rs` (and `porcelain/`),
`registry.rs` (the project registry file), `replacement.rs` (staged atomic file replacement), `usage.rs` and `exit.rs`.

## Testing boundary
End-to-end tests (`tests/e2e/tests/cli.rs`, `cli_library*.rs`, `cli_templates.rs`, `cli_status.rs`, `cli_diff.rs`,
`cli_resolve.rs`, `cli_apply*.rs`, `cli_update*.rs`, `cli_unapply*.rs`, `cli_draft*.rs`,
`cli_several_templates_update.rs`, `cli_journey.rs`) use `ctxm_e2e::cli_sandbox` (`tests/e2e/src/cli_sandbox.rs`). The
sandbox builds the binary once and runs it with an empty environment containing only a temporary `HOME` (plus variables
the test explicitly sets), so the owner's real config and library directories are never touched.

## Design rationale
- **Thin adapter (ADR-002, ADR-014):** keeping planning, rendering and merging in `core` prevents drift between CLI and
  web UI; `ctxm serve` resolves the library and registry through the same helpers as other commands.
- **Predictable scripting:** `--porcelain` emits structured records with escaped values and fixed kinds shared with
  `core/src/words.rs`, while exit code 2 means `conflicts-left` and never anything else (e.g. an empty release exits 1).
- **Safe config and registry writes:** `replacement.rs` stages writes to a new file and removes only what the current
  run created, refusing planted files or links (`library-commands/config-library.md`).

## Known gotchas
- **Module visibility:** `commands.rs` declares `mod status;` privately, `porcelain.rs` re-exports `draft` through an
  explicit `pub use` list, and `commands/draft/printed` is private to `draft/`. A helper in `commands/status.rs` is
  unreachable from `porcelain/**`, and a new `pub fn` in `porcelain/draft.rs` is unreachable from `commands/**`. Any
  rule shared by plain text and porcelain needs `porcelain.rs` (or `commands/draft.rs`) in task scope so predicates are
  not duplicated; `kept_unmanaged` lives in `porcelain/draft.rs` and is re-exported through `porcelain` for this reason.
- **Draft managed flag:** `PreviewFile::managed` comes from `core` (`draft/preview.rs`), whereas the apply review of a
  draft recomputes `history.file(path).is_some()`.
- **Closed stdout:** interactive review paths go through `reviewed_run.rs` so a closed stdout pipe fails cleanly rather
  than panicking.

See `README.md`, `output-and-exit-codes/README.md` and `../architecture/shared-words/README.md`.
