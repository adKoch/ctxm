---
covers: [crates/core/src/draft/start.rs, crates/core/src/draft/preview.rs, crates/core/src/update/mod.rs, crates/core/src/update/whole.rs, crates/core/src/update/files.rs]
reviewed: 2026-11-18
---
# Starting and previewing a draft

Core starts a draft from a project and previews it: every file applying it would write, with each line's mark and
its difference to the file on disk, written nowhere (TSK-160; REQ-009 §2.4–2.6, §2a.1–2a.3; ADR-022 §2, §4, §5).

## Starting
`start_draft(project, library_commit)` returns a `Draft` (`draft.md`) and writes nothing; the caller stores it with
`compose_draft`.
- A project with templates: its templates in the history's order (`update::template_names`), its values, and the
  commit its templates are pinned to (the first's: every plan pins the whole to one commit).
- A new folder, or a lock without templates: no templates, the lock's values if any, `library_commit`.
- No own fragments yet: a project keeps no own layer before TSK-167.

## Previewing
`preview_draft(library, project, &PreviewRequest { draft, source, commit, project })` checks the draft
(`Draft::validate`, `PreviewError::Draft`), then plans it with `update::plan_drafted` (`PreviewError::Plan`, an
`ApplyError`).
- **One planning path (REQ-009 §3):** `plan_drafted` runs the steps of `plan_whole` (`../plans/update-whole.md`): the
  draft's templates and own layer flattened with `flatten_with_own` (`../../library/flattening.md`), rendered,
  combined onto each managed file's stored base or a new target's file on disk, then merged three ways with the
  disk. Only the recording (lock, stored copies, identifier) is skipped. The history before is the project's, or an
  empty one for a new folder, which plans every target as a first apply does.
- An own entry's bytes come from the draft (`OwnFragment::content`), never from the library; an own fragment is
  never executable.
- The draft's values win over the history's, as a request's values do (ADR-007); a value the draft dropped stays in
  the history's.
- `DraftPreview { draft_commit, commit, files }`: the request's commit is the one planned at;
  `library_changed()` says when the draft was made at another (REQ-009 §2a.2). The library store must be opened at
  that commit.
- Each `PreviewFile` holds the `UpdatedFile` an update reports (`change`, `before` = the file on disk, `content`,
  `conflicted`, risks, warnings) and `marks`, one `LineMark` per content line. `diff()` is `ChangeSides`'s diff
  (`../status-and-diff.md`).
- So the preview of a draft that adds a template equals `plan_applying`'s `Added` plan file for file.

## Marks of a merged file
- **Rule (REQ-009 §2.4, TSK-160 task item):** a file merged three ways with the disk is marked along the merged
  result's lines; lines the owner wrote are marked as already in the file.
- How: `targets::MarkedLines::after_merge` aligns the merged content with the combined content
  (`../plans/attribution.md`'s alignment, new lines `LineMark::Existing`). A conflict's markers and the owner's side
  are `Existing`; the template's side keeps its mark.
- A managed file no template writes any more (dropped, kept, given back) is marked `Existing` throughout; an absent
  file has no marks.
- `update/files.rs::decide` returns `Decided { update, marks }` for every plan; `plan_whole` drops the marks, as
  `UpdatePlan` has no field for them yet.

## Limits
- A draft without one of the project's templates drops that template's files as an update drops them
  (`../plans/dropped-files.md`), not as an unapply gives them back: applying a draft is TSK-167's.
- A file only the own layer writes would be recorded with no template, which the lock refuses; the preview does not
  record, TSK-167 settles how the lock keeps the own layer.

Tests: `crates/core/src/draft/tests/preview.rs`, `preview_marks.rs`, `start.rs`, fixtures in `preview_library.rs`.
