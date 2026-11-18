---
covers: [crates/core/src/draft/apply.rs, crates/core/src/history/own/**, crates/core/src/update/whole/**]
reviewed: 2026-11-18
---
# Applying a draft and the own layer

Core plans applying a draft (TSK-167; REQ-009 §2.6, §2a.2–2a.3, §2a.8; ADR-022 §2, §4); the CLI command is TSK-161.

## The plan
`plan_draft(library, project, &PreviewRequest)` returns a `DraftPlan`: `plan()` (an `UpdatePlan`: files, history,
`write_plan`, `id`), `marks(path)`, `library_changed()`. The caller writes `plan().write_plan()` once the owner agrees.
- **At least one template (TSK-167 review):** a draft without templates is `PreviewError::NoTemplate` ("a draft
  needs at least one template"), in the preview too; a stored draft may still be empty while it is made. A lock
  without templates is an unmanaged project to every other plan, so a project with only its own layer never exists.
- **One plan (REQ-009 §3):** `preview_draft` is `plan_draft`'s files and marks, and `DraftPreview.id` is the plan's
  identifier, so applying writes byte for byte what the preview showed. Both run `update::plan_drafted`, the steps
  of `plan_whole` (`../plans/update-whole.md`) with `Recording::Drafted` (`update/whole/recording.rs`).
- **The draft is the whole setup (TSK-167 Log):** the history gets the draft's templates in its order and only the
  draft's values; a value the draft does not have is gone.
- **Left out:** a managed file no part of the draft writes is given back as `unapply --template` gives it back
  (`unapply::give_back`, `../plans/unapply-restore.md`) when one of its writers left the setup (a template, or the
  own layer: `Before::left_out`); a file only a kept template stopped writing is dropped as an update drops it.
  A file held with its original keeps its template listed, after the draft's (`Recording::finish`).
- The write plan also stores the own layer (`compose_own_layer`) and removes the draft (`compose_draft_removal`).
- **Moved on:** planned at another commit than the draft's, `library_changed()` says so; the library's fragments and
  every file read are hashed, so a moved library or project gives another identifier (tag `ctxm apply draft 1`).

## The own layer once applied
- `.ctxm/own.toml` (`OWN_LAYER_PATH`): `version = 1`, then `[[own]]` (`target`, `merge_type` only when set,
  `render`), in the draft's order; the TOML entry is shared with `draft.toml` (`history/own/entry.rs`). Each
  content, byte for byte, at `.ctxm/own/<target>` (`own_layer_content_path`).
- `read_own_layer(files, &history)` (empty without `own.toml`) checks targets as the draft does (write-plan rules,
  none inside `.ctxm/`), merge types, the version (`OwnLayerUnreadable`). A listed content that is missing, or a
  file the lock marks `.` that the layer does not list (also with no `own.toml`), is `MissingCopy { copy: "own" }`:
  the own part is in no stored copy, so planning on would lose it. `compose_own_layer(files, own)` writes it, removes contents it no longer lists
  (case ignored, read leniently with `listed_targets`) and `own.toml` itself when `own` is empty.
- **Managed (REQ-009 §2a.8):** a file the layer writes lists `.` (`OWN_LAYER`) last in its lock `templates`
  (`lock.md`, format 6); a file only it writes lists `["."]`. Its copies are kept like any file's, so status reports
  it `unchanged` until edited.
- Every plan reads the layer (`plan_update`, `plan_added`, `plan_taken_out`), so an update keeps the own parts on
  top; `start_draft` starts with it, so an own part changes through a draft.

## Limits
- An own entry's flattened `fragment` still names the draft's path (`own_fragment_path`), also after apply; only
  its content is read, from the layer.
- Unapplying the last template, or every template, still leaves `own.toml` and `.ctxm/own/` behind. TSK-169
  settles it: the own parts stay in the files as plain text and ctxm leaves the project.

Tests: `crates/core/src/draft/tests/applying.rs`, `applying_kept.rs`, `applying_refusals.rs`;
`history/tests/own_layer.rs`.
