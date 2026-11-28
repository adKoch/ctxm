---
covers: [crates/core/src/unapply/**, crates/core/src/history/save.rs]
reviewed: 2026-11-27
---
# Planning an unapply

Built in TSK-034 (ADR-004, ADR-008, ADR-014; REQ-001 §6). `plan_unapply(project, UnapplyRequest,
&ProjectBuiltins)` (the built-ins render an own layer's parts, TSK-169: `several.md`) works out what removing a
template does and writes nothing; the caller runs `ProjectFiles::write_all(plan.write_plan())` after the
review, as for an apply (`../apply/README.md`). No library is read: everything comes from `.ctxm/`. Command:
`../../../../cli/unapply-command/README.md`.

## Input and refusals
`UnapplyRequest::Template(name)` (its files, then it), `Everything` (`several.md`), `File(path)` (one file; the rest stays
managed) or `TakeOriginal(path)` (TSK-036, `unapply/original.rs`: the base byte for byte with the recorded flag,
edits discarded, released; without base `NoOriginal`). No lock or an unlisted template is
`UnapplyError::NotApplied` (`NothingApplied` for `Everything`); an own part nothing renders, `OwnPartUnrendered` (`../../ctxm-folder/own-layer-unapply.md`), or one whose variable only the leaving template filled, `DefaultLeaves` (`../../ctxm-folder/own-layer-defaults.md`); an unlisted path `NotManaged`; a selected
`conflicted` file `Conflicted(path)` (pointing to `ctxm resolve`). A missing stored copy is `History(MissingCopy)`,
so a lost base is never taken for "the apply created it".

## Per file (`unapply/file.rs`, `after.rs`)
Each file's restore is a 3-way merge with a table of situations (restore, keep, remove; held originals): `restore.md`.

## History after (`unapply/remaining.rs`)
Released files leave the history. A template with no file left goes too, whatever the request (TSK-036), so
`update --all` no longer reaches the project; a held file keeps it listed. With no template left the history is
`None`: `compose_unapply` removes the lock and values; the adapter removes the emptied `.ctxm/` (TSK-044).

The folders the apply created go once empty: `freed_folders`, `../../project-files/created-folders.md`.

## What the plan says
`UnappliedFile`: an apply's `PlannedFile` without warnings, plus `original_flag`; `clears_executable()` gives the
review's `EXECUTABLE BIT REMOVED` (porcelain `cleared`). `code_running_changes` counts `Restore` files with a risk;
`kept_files` lists `Keep` files. Files in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm unapply plan 2`): the request kind and name, the
re-rendered lock before, its `[defaults]` included (`render_lock` of the model read, not the bytes on disk: a hand edit the model ignores, such as
a comment, changes nothing; the lock format does), per file its path, the file on disk, the stored
`rendered` and base and the base's flag, then the write plan (`empty_folders` only when any). Older requests hash as before.

One template of several, and every template at once (REQ-009 §2.2): `several.md`.

## Pages here
| Item | What it covers |
|---|---|
| `several.md` | One template of several, every template: the request and the history after |
| `restore.md` | The restore of one file: the 3-way merge, the table of situations, held originals |
| `restore-several.md` | The restore when a project has several templates, or when every template is taken out |
