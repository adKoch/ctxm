---
covers: [crates/core/src/update/mod.rs, crates/core/src/update/writers.rs, crates/core/src/update/files.rs]
reviewed: 2026-11-18
---
# Updating every template together

Detail of `plan_update` (`update-plan.md`) since TSK-153 (ADR-022 §1–2): a project's templates are updated as one
whole, so a file several templates write keeps every template's parts and the owner's edits.

## The whole
- `UpdateRequest.template` only picks the project (it must be listed, else `NotApplied`); **every** template of the
  project moves to the request's `source`/`commit`. Updating one template alone is not built; the CLI and the
  server still refuse a project with several (until TSK-156).
- The templates are flattened with `flatten_list` (`../../library/flattening.md`) in the order the history keeps
  them. The lock sorts templates by name, so that is name order, not the order they were added.
- The whole's joined name (`Flattened::template`, `a, b`) is never recorded or shown.

## Which templates a file belongs to
- `update/writers.rs`: each project template is also flattened and its fragments read (`apply::fragments::read`) on
  its own, and a target belongs to every project template whose fragments target it. A whole entry's `source`
  cannot tell: it can name a linked template, and a diamond keeps one entry for two templates. Entries alone are not
  enough either: a directory fragment's entry targets the folder, its files only appear when the fragments are read
  (TSK-153 review; `apply-plan.md`).
- A managed file keeps the templates it had that still write it, in their order, then gains the new ones in project
  order (`ManagedFile.templates`, `../ctxm-folder/lock.md`): B's file that A joins lists `[b, a]`.
- A file one template drops but another still writes is not dropped: it is merged without the dropping template's
  part. Only a file no template writes is dropped (`dropped-files.md`).

## One template
For one template the plan is 0.6's: with the old tag (`ctxm update plan 1`) the identifiers equal 0.6's for the same
library and project (checked in TSK-153). Only the tag moved (`ctxm update plan 2`), so 0.6 identifiers are refused.

## Tests
`crates/core/src/update/tests/together.rs` builds a two-template project before adding a template exists (TSK-154):
apply `a`, list `b` in the lock, plan an update at C1 and write it.
