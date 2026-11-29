---
covers: [crates/core/src/status/**, crates/cli/src/commands/status.rs, crates/cli/src/commands/status/**]
reviewed: 2026-11-29
---
# Status of the managed files

Approved design (ADR-004, ADR-014 §2); built in TSK-030 (`ctxm status`). Local edits are `diff(rendered, current)`
(`../ctxm-folder/README.md`). The diff lines and `ctxm diff`: `local-diff.md`.

## Core (`crates/core/src/status/`, pure)
- `compare(files, managed)` reads the stored `rendered` copy first, then the file on disk, both through the
  `ProjectFiles` port (`../project-files/README.md`). A `rendered` copy that is missing or unreadable is a
  `HistoryError` (`MissingCopy`, or `Project(...)` for a symlink in `.ctxm/`): a broken history is an error, never a
  state.
- The file on disk is `Current::Bytes`, `Missing`, or `Unreadable(ProjectError)`: a managed file that is a symlink
  (or a folder) is reported with the adapter's reason, never read through (`../project-files/write-refusals.md`).
- `FileState` (`unchanged`, `modified`, `missing`, `unreadable`) compares bytes only. The executable bit is left out
  on purpose: an apply never strips an existing `x`, so a file that had one before the apply would look modified
  right after it, and a non-unix adapter reports none.
- `FileState::Conflicted` (TSK-039) comes from the lock's `conflicted` flag alone and wins over the disk state
  (unchanged, missing, even unreadable), so a conflict never shows as a mere edit; the `rendered` copy is still read,
  so a broken history stays an error. `ProjectStatus::conflicted_files()` counts them for exit code 2.
- `project_status(files)` is `None` without `.ctxm/ctxm.lock` (not managed), else the templates and one state per
  file in the lock's order. It reads every file before returning, so a broken history prints nothing else.

## CLI (`commands/status.rs`, `status/versions.rs`)
- The project is `ProjectDir::new(".")` after `-C` (`../../../architecture/project-fs-adapter.md`).
  The command writes nothing; history errors become `CliError::Failed` with the core's escaped message (exit 1).
- `status` prints `template <name> (commit <c>, source <s>)` (bold on a terminal; a version pin as `<name>@<version>`),
  the version facts (below), then `<state padded> <path>`, with `: <reason>` for unreadable files; it exits 0 even
  then, and 2 while any file is `conflicted`. Porcelain: `applied`, `version-warning`, `clash` and `file` records
  (`docs/cli.md`).
- The version facts (`versions.md`) are read against the library at the project's pins, after the library is announced
  as every command that opens it does. The project is always listed. No library at its location: silent. A location that
  cannot be resolved, or a library that cannot be opened or read at the pins: `note: version facts left out: <why>` on
  stderr. Only a version pin whose release moved or is gone is refused (exit 1, no file listed); a commit pin
  the library lost only leaves the facts out.
- Several templates (TSK-166): templates in the order added; each file line ends with ` (<its templates>)`, and
  the `file` record gives the file's other templates as trailing fields. One template prints 0.6's output.
- The own layer (TSK-170): a project with a file the own layer (`.`) writes lists every file's templates too, the
  own layer last as "the project's own" (`writer_named`, `OWN`; REQ-009 §2a.7); the `file` record keeps `.`.
  E2e: `cli_apply_draft.rs` (a project made by applying a draft).

Version facts: `versions.md`.

Clearing the flag: `../resolve.md`.

Tests: `crates/core/src/status/tests.rs` and `diff/tests.rs` (over the shared `MemoryProject`,
`crate::history::tests::memory_files`); e2e `tests/e2e/tests/cli_status.rs`, `cli_diff.rs` and `cli_resolve.rs` build
their project with the shared `ctxm_e2e::managed_project::write_managed_project` (or `write_conflicted_project`;
`../../../testing/e2e/README.md`), written before `apply` existed; `apply` then `status`: `cli_apply.rs`; two templates:
`cli_several_templates_status.rs`.
