---
covers: [crates/core/src/unapply/**, crates/core/src/history/save.rs]
reviewed: 2026-11-18
---
# Planning an unapply

Built in TSK-034 (ADR-004, ADR-008, ADR-014; REQ-001 §6). `plan_unapply(project, UnapplyRequest)` works out what
removing a template does and writes nothing; the caller runs `ProjectFiles::write_all(plan.write_plan())` after the
review, as for an apply (`apply-plan.md`). No library is read: everything comes from `.ctxm/`. Command:
`../../../cli/unapply-command/README.md`.

## Input and refusals
`UnapplyRequest::Template(name)` (its files, then it), `Everything` (below), `File(path)` (one file; the rest stays
managed) or `TakeOriginal(path)` (TSK-036, `unapply/original.rs`: the base byte for byte with the recorded flag,
edits discarded, released; without base `NoOriginal`). No lock or an unlisted template is
`UnapplyError::NotApplied` (`NothingApplied` for `Everything`); an unlisted path `NotManaged`; a selected
`conflicted` file `Conflicted(path)` (pointing to `ctxm resolve`). A missing stored copy is `History(MissingCopy)`,
so a lost base is never taken for "the apply created it".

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

## One template of several (TSK-155)
`plan_unapplying(library, project, &TakeOut { template, project })` (`unapply/template.rs`; REQ-009 §2.2, ADR-022
§2) takes one template out. Refusals first, as `Template`: no lock or an unlisted template is `NotApplied`, a
`conflicted` file of it `Conflicted`.
- **The last template:** `Unapplying::Last`, the plan of `plan_unapply(Template)` above, identifier included; the
  library is never read.
- **Others left:** `Unapplying::Others(UpdatePlan)`: `update::plan_taken_out` plans the templates left as one whole,
  like an update (`update-whole.md`), at `pin_after(history, template)` (the first other template's source and
  commit; every template shares one pin since TSK-153/154). The caller opens the library at that pin. No values
  change. Per file: `unapply-restore.md`, "One template of several". Planning errors are `UnapplyError::Plan`.
- History after: as an update's, then `unapply::finish_taken_out`: a template a held file still names stays listed
  (in its old place and pin), and the recorded folders no managed file is left in go once empty.
- Identifier: the update's (`ctxm update plan 2`, request = the template taken out with the pin, no values) hashed
  again under `ctxm unapply plan 3` (`taken_out_id`), so it never equals an update's or a 0.6 unapply's.
- `plan_unapply(Template)` itself is unchanged. The CLI (TSK-156) calls `plan_unapplying` only when another
  template is left, else `plan_unapply` (`../../../cli/unapply-command/taking-out.md`).

## Every template at once (TSK-168)
`UnapplyRequest::Everything` (REQ-009 §2.2): the plan above over every file, no library; per file
`unapply-restore.md`. Every template counts as touched (`remaining.rs`), so each goes once no held file names it.
Identifier: kind `everything`, empty name. On one template the plan is `Template(name)`'s but for that, so the CLI
sends `Template` there (0.6's identifier).

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_apply`, then edited);
`tests/taking_out.rs` one template of two, `tests/everything.rs` both (with `taking_out/setup.rs`).
