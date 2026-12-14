---
covers: [crates/core/src/update/mod.rs, crates/core/src/update/whole.rs, crates/core/src/update/whole/**, crates/core/src/update/writers.rs, crates/core/src/update/files.rs]
reviewed: 2026-12-14
---
# Updating every template together

Detail of `plan_update` (`README.md`) since TSK-153 (ADR-022 §1–2): a project's templates are updated as one
whole, so a file several templates write keeps every template's parts and the owner's edits.

## The whole
- `UpdateRequest.template` picks the project (it must be listed, else `NotApplied`); `plan_update` moves **every**
  template to its latest version, `plan_scoped_update` one alone (`pins.md`). Under `UpdateScope::Every`, a plain
  target (`target.is_plain()`) intentionally matches any applied instance of `request.template` so whole-project
  `ctxm update` works on preset-only projects without triggering `Ambiguous`. `ctxm update` passes the first template
  (TSK-156, `../../../../cli/update-command/README.md`), as do `update --all` (TSK-166) and the server's `getIncoming`
  (TSK-162, `../../../../server/draft-api.md`).
- Each template instance is flattened and rendered independently via `apply::render_instance` (`../../instances.md`) in
  the order the history keeps them (the order they were added, TSK-165), each at its recorded pin (`listed_at`,
  `pins.md`) and 5-layer `RenderContext`; `.ctxm/own/` renders on top with project-wide values and accumulated template
  defaults. Identical `(target, effective_merge_type, rendered_bytes)` across instances are deduplicated while keeping
  all emitting instances in `ManagedFile.templates`.
- Every step after the pins are chosen fails only as an apply does (`ApplyError`): `plan_whole`, and the plans of
  adding a template, taking one out and a draft, return it, so no pin or lookup refusal is left to map away.
- The whole's joined name (`Flattened::template`, `a, b`) is never recorded or shown.

## Adding a template, the own layer, a draft
A template added later, the project's own layer on top and a draft's whole: `adding-and-own-layer.md`.

## Which template instances a file belongs to
- `update/writers.rs`: `Writers::from_fragments` collects the canonical emitting instance label of every non-own
  rendered fragment before shared-target deduplication, so directory-fragment children and deduplicated shared targets
  all record every emitting instance in `ManagedFile.templates`.
- A managed file keeps the templates it had that still write it, in their order, then gains the new ones in project
  order (`ManagedFile.templates`, `../../ctxm-folder/lock.md`): B's file that A joins lists `[b, a]`.
- A file one template drops but another still writes is not dropped: it is merged without the dropping template's
  part. Only a file no template writes is dropped (`dropped-files.md`).

## One template
For one template the plan is 0.6's: with the old tag (`ctxm update plan 1`) the identifiers equal 0.6's for the same
library and project (checked in TSK-153). Only the tag moved (`ctxm update plan 2`), so 0.6 identifiers are refused.

## Tests
`crates/core/src/update/tests/together.rs` builds a two-template project the way it was done before TSK-154: apply
`a`, list `b` in the lock, plan an update at C1 and write it. `crates/core/src/apply/tests/adding.rs` adds one with
`plan_applying_to` (shared layer, owner's edits, code marks).
