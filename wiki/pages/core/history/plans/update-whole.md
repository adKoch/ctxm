---
covers: [crates/core/src/update/mod.rs, crates/core/src/update/whole.rs, crates/core/src/update/whole/**, crates/core/src/update/writers.rs, crates/core/src/update/files.rs]
reviewed: 2026-11-18
---
# Updating every template together

Detail of `plan_update` (`update-plan.md`) since TSK-153 (ADR-022 §1–2): a project's templates are updated as one
whole, so a file several templates write keeps every template's parts and the owner's edits.

## The whole
- `UpdateRequest.template` only picks the project (it must be listed, else `NotApplied`); **every** template of the
  project moves to the request's `source`/`commit`. Updating one template alone is not built. `ctxm update`
  passes the first template (TSK-156, `../../../cli/update-command/README.md`), as do `update --all` (TSK-166) and the
  server's `getIncoming` (TSK-162, `../../../server/draft-api.md`).
- The templates are flattened with `flatten_list` (`../../library/flattening.md`) in the order the history keeps
  them, the order they were added (TSK-165).
- The whole's joined name (`Flattened::template`, `a, b`) is never recorded or shown.

## Adding a template
`apply::plan_applying` (TSK-154, REQ-009 §2.1) on a project with templates refuses one it lists
(`AlreadyApplied`), else returns `Applying::Added`: `update::plan_added` appends the template to the history's list
and plans that whole with `plan_update`'s steps (`plan_whole`), every template at the request's commit. So the
result is an `UpdatePlan`: it can leave conflicts and drop files of templates that changed. Its identifier uses the
update's tag with the added template as the request's. A missing template is `NotApplied` only in `plan_update`;
`plan_applying` passes on the other errors as `ApplyError`.

## The own layer and a draft's whole
- Every whole has the project's own layer on top: `render` flattens with `flatten_with_own` and reads an own
  entry's bytes from the layer. Update, adding and taking out read it from `.ctxm/own.toml` (`read_own_layer`), so
  it stays on top; a file it writes lists `.` last (`Before::templates_of`).
- `Whole.recording` (`update/whole/recording.rs`) says what the plan records: `Update`, `TakenOut` (give back,
  unapply's tag) or `Drafted` (TSK-167: the draft's values only, give back, own layer stored and draft removed in the
  write plan, tag `ctxm apply draft 1`).
- `update::plan_drafted` returns a `MarkedPlan` (the plan and each file's line marks by path); its request's
  `template` is empty, as only an identifier reads it. A plan that looks up no applied template maps its
  `UpdateError` back with `update::planning_failure`. Details: `../ctxm-folder/draft-apply.md`.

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
`crates/core/src/update/tests/together.rs` builds a two-template project the way it was done before TSK-154: apply
`a`, list `b` in the lock, plan an update at C1 and write it. `crates/core/src/apply/tests/adding.rs` adds one with
`plan_applying` (shared layer, owner's edits, code marks).
