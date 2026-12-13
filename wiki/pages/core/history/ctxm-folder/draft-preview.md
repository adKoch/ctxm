---
covers: [crates/core/src/draft/start.rs, crates/core/src/draft/preview.rs, crates/core/src/update/mod.rs, crates/core/src/update/whole.rs, crates/core/src/update/files.rs]
reviewed: 2026-12-13
---
# Starting and previewing a draft

Core starts a draft from a project and previews it: every file applying it would write, with each line's mark and
its difference to the file on disk, written nowhere (TSK-160; REQ-009 §2.4–2.6, §2a.1–2a.3; ADR-022 §2, §4, §5).

## Starting
`start_draft(project, library_commit)` returns a `Draft` (`draft.md`) and writes nothing; the caller stores it with
`compose_draft`.
- A project with templates: its templates in the history's order (`update::template_names`), its values, and the commit
  its templates are pinned to (the first's), and each template at the pin the project has it, a commit pin too: applying
  a draft moves none (`../plans/apply/pins.md`).
- A new folder, or a lock without templates: no templates, the lock's values if any, `library_commit`.
- The project's own layer (`read_own_layer`, `draft-apply.md`), so an own part changes through a draft.

## Previewing
`preview_draft(library, project, &PreviewRequest { draft, source, commit, project })` is `plan_draft`'s files and
marks (`draft-apply.md`): it checks the draft (`Draft::validate`, `PreviewError::Draft`), then plans it with
`update::plan_drafted` (`PreviewError::Plan`, an `ApplyError`). `DraftPreview.id` is the apply plan's identifier.
- **One planning path (REQ-009 §3, REQ-014 §3):** `plan_drafted` runs the steps of `plan_whole`
  (`../plans/update/whole.md`): each draft instance is flattened and rendered on its own walk and 5-layer
  `RenderContext` (`../instances.md`), identical shared targets are deduplicated across instances, differing shared
  targets combine in project order with per-instance `LineMark` attribution, and the own layer renders on top with
  project-wide values and accumulated template defaults. The history before is the project's, or an empty one for a new
  folder, which plans every target as a first apply does.
- An own entry's bytes come from the draft (`OwnFragment::content`), never from the library; an own fragment is
  never executable.
- The draft's values replace the history's: the draft is the whole setup (`draft-apply.md`).
- `DraftPreview { draft_commit, commit, changed_templates, id, files, clashes }` (`clashes`: the plan's,
  `../plans/update/clashes.md`): the request's commit is the one planned at, each
  template with no pin in the draft; one with a pin is read at it. `changed_templates` names those planned at a commit
  other than the draft's, and `library_changed()` says there are any (REQ-009 §2a.2, REQ-010 D8). The library store
  must be opened at the request's commit.
- Each `PreviewFile` holds the `UpdatedFile` an update reports (`change`, `before` = the file on disk, `content`,
  `conflicted`, risks, warnings), `marks`, one `LineMark` per content line, and `managed`: whether the lock names
  the file after the apply (a left-out file is released, never held; `draft-apply.md`). `diff()` is `ChangeSides`'s
  diff (`../status-and-diff/local-diff.md`).
- So the preview of a draft that adds a template equals `plan_applying_to`'s `Added` plan file for file.

## Marks of a merged file
- **Rule (REQ-009 §2.4, TSK-160 task item):** a file merged three ways with the disk is marked along the merged
  result's lines; lines the owner wrote are marked as already in the file.
- How: `targets::MarkedLines::after_merge` aligns the merged content with the combined content
  (`../plans/apply/attribution.md`'s alignment, new lines `LineMark::Existing`). A conflict's markers and the owner's
  side are `Existing`; the template's side keeps its mark.
- A managed file no template writes any more (dropped, kept, given back) is marked `Existing` throughout; an absent
  file has no marks.
- `update/files.rs::decide` returns `Decided { update, marks }` for every plan; `plan_marked` keeps the marks by
  path (`MarkedPlan`), `plan_whole` drops them, as `UpdatePlan` has no field for them.

Tests: `crates/core/src/draft/tests/preview.rs`, `preview_marks.rs`, `start.rs`, fixtures in `preview_library.rs`;
applying: `draft-apply.md`.
