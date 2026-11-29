---
covers: [crates/core/src/draft/apply.rs, crates/core/src/update/whole/**]
reviewed: 2026-11-27
---
# Applying a draft and the own layer

Core plans applying a draft (TSK-167; REQ-009 §2.6, §2a.2–2a.3, §2a.8; ADR-022 §2, §4); the CLI command is
`ctxm apply` with no template (TSK-170, `../../../cli/apply-command/draft.md`).

## The plan
`plan_draft(library, project, &PreviewRequest)` returns a `DraftPlan`: `plan()` (an `UpdatePlan`: files, history,
`write_plan`, `id`), `marks(path)`, `library_changed()`. The caller writes `plan().write_plan()` once the owner agrees.
- **At least one template (TSK-167 review):** a draft without templates is `PreviewError::NoTemplate` ("a draft
  needs at least one template"), in the preview too; a stored draft may still be empty while it is made. A lock
  without templates is an unmanaged project to every other plan, so a project with only its own layer never exists.
- **One plan (REQ-009 §3):** `preview_draft` is `plan_draft`'s files and marks, and `DraftPreview.id` is the plan's
  identifier, so applying writes byte for byte what the preview showed. Both run `update::plan_drafted`, the steps
  of `plan_whole` (`../plans/update/whole.md`) with `Recording::Drafted` (`update/whole/recording.rs`).
- **Values given with the apply (REQ-011 §2):** `Draft::with_given_values` (`draft/given.rs`) joins the `--var` values
  to the draft for one apply, each winning over the draft's value of its name and a later one over an earlier; a name no
  template could reach is `InvalidGivenValue`. `draft.toml` is not changed.
- **The draft is the whole setup (TSK-167 Log):** the history gets the draft's templates in its order and only the
  draft's values; a value the draft does not have is gone.
- **Left out (TSK-171; REQ-009 §6.2, extended to drafts by the owner):** a managed file no part of the draft writes
  is given back by the restore table (`../plans/unapply-plan/restore.md`) when one of its writers left the setup (a
  template, or the own layer: `Before::left_out`), on `unapply --template`'s code path: its `GiveBack` is
  `unapply::release` (`../plans/unapply-plan/several.md`). A file the restore would hold (edited into a
  conflict, or deleted) stays as the owner left it and is no longer managed, so a dropped template always leaves the
  lock and never comes back on an update. A file only a kept template stopped writing is dropped as an update drops
  it (`../plans/update/dropped-files.md`: held when it has an original).
  `Recording::finish` of a draft still runs `listed_first` and `finish_taken_out`: a dropped template stays listed
  only when a file of the history after still names it (a writer that stayed). Check that path when
  `Before::left_out` changes. `PreviewFile::managed` is the only way to tell "kept, no longer managed" from "held".
- **Preview of a kept file:** `PreviewFile::managed` says whether the lock names the file after the apply; a kept
  (`UpdateChange::Keep`) file of a dropped template is not managed, one a kept template held is. Tests:
  `draft/tests/applying_dropped.rs`.
- The write plan also stores the own layer (`compose_own_layer`) and removes the draft (`compose_draft_removal`).
- **Moved on:** planned at another commit than the draft's, `library_changed()` says so; it
  compares with the draft's commit, so a draft made at c1 and shown at c2 keeps saying so, even when only a project
  file changed (read refusal wording against that); the library's fragments and
  every file read are hashed, so a moved library or project gives another identifier (tag `ctxm apply draft 1`).

## The own layer once applied
Its files, how plans read it and what it makes managed: `own-layer.md`.

## Limits
- An own entry's flattened `fragment` names where its content was read (`own-layer.md`); only
  its content is read, from the layer.
- Unapplying the last template, or every template, leaves the own parts in the files as plain text and removes
  `own.toml` and `.ctxm/own/` with the lock (TSK-169, `own-layer-unapply.md`).

Tests: `crates/core/src/draft/tests/applying.rs`, `applying_kept.rs`, `applying_refusals.rs`;
`history/tests/own_layer.rs`.
