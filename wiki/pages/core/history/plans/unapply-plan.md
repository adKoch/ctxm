---
covers: [crates/core/src/unapply/**, crates/core/src/history/save.rs]
reviewed: 2026-11-09
---
# Planning an unapply

Built in TSK-034 (ADR-004, ADR-008, ADR-014; REQ-001 §6). `plan_unapply(project, UnapplyRequest)` works out what
removing a template does and writes nothing; the caller runs `ProjectFiles::write_all(plan.write_plan())` after the
review, as for an apply (`apply-plan.md`). No library is read: everything comes from `.ctxm/`. Command:
`../../../cli/unapply-command.md`.

## Input and refusals
`UnapplyRequest::Template(name)` (every file of it, then the template), `File(path)` (one managed file; the rest
stays managed) or `TakeOriginal(path)` (TSK-036, `unapply/original.rs`: that file's base byte for byte with the
recorded flag, edits discarded, `Restore` or `Unchanged`, released; a file without base is `NoOriginal`). No lock or
an unlisted template is `UnapplyError::NotApplied`; an unlisted path `NotManaged`; a selected `conflicted` file
`Conflicted(path)` (pointing to `ctxm resolve`); other files still unapply one by one. A missing stored copy is
`History(MissingCopy)`, so a lost base is never taken for "the apply created it".

## Per file (`unapply/file.rs`)
Each file's restore is a 3-way merge with a table of situations (restore, keep, remove; held originals): `unapply-restore.md`.

## History after (`unapply/remaining.rs`)
Released files leave the history. A template with no file left goes too, whatever the request (TSK-036), so
`update --all` no longer reaches the project; a held file keeps it listed. With no template left the history is
`None`: `compose_unapply` removes the lock and values; the adapter removes the emptied `.ctxm/` (TSK-044).

The folders the apply created go once empty: `freed_folders`, `../created-folders.md`.

## What the plan says
`UnappliedFile`: an apply's `PlannedFile` without warnings, plus `original_flag`; `clears_executable()` gives the
review's `EXECUTABLE BIT REMOVED` (porcelain `cleared`). `code_running_changes` counts `Restore` files with a risk;
`kept_files` lists `Keep` files. Files in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm unapply plan 2`): the request kind and name, the
lock text before, per file its path, the file on disk, the stored `rendered` and base and the base's flag, then the
write plan (`empty_folders` only when any). Older requests hash as before.

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_apply`, then edited).
