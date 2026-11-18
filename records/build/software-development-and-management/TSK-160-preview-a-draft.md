---
id: TSK-160
title: "Core: preview a draft — every resulting file, with its marks and its difference to the disk"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-160-draft-preview
depends_on: [TSK-155, TSK-158, TSK-159]
scope: [crates/core/src/draft/mod.rs, crates/core/src/draft/preview*.rs, crates/core/src/draft/preview/**, crates/core/src/draft/start*.rs, crates/core/src/draft/tests/mod.rs, crates/core/src/draft/tests/preview*.rs, crates/core/src/draft/tests/start*.rs, crates/core/src/update/mod.rs, crates/core/src/update/files.rs, crates/core/src/update/whole.rs, crates/core/src/update/whole/**, crates/core/src/apply/targets.rs, wiki/pages/core/history/ctxm-folder/draft.md, wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/core/history/ctxm-folder/README.md, wiki/pages/core/history/plans/attribution.md, wiki/pages/core/history/plans/update-whole.md]
wiki:
  - wiki/pages/core/history/plans/update-plan.md   # the 3-way merge per file and the update steps the preview shares
  - wiki/pages/core/history/plans/apply-plan.md   # planning an apply: fragments, targets, combine, risks; a new folder's plan
  - wiki/pages/core/history/ctxm-folder/lock.md   # templates and values the draft starts from, and the pin
  - wiki/pages/core/history/plans/unapply-restore.md   # how the merge with the disk is worded, for the marks of merged files
  - wiki/pages/core/rendering/README.md   # render of fragments and values when a draft renders
  - wiki/pages/core/history/project-files.md   # the read-only project port, to show nothing is written
  - wiki/pages/core/history/status-and-diff.md   # the difference to the disk, if it is shown the way status does
  - wiki/pages/testing/tiers.md   # in-memory library and project doubles of the core tests
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/update-whole.md   # closest model: the whole of a project's templates planned with plan_update's steps (plan_whole, plan_added)
- wiki/pages/core/history/plans/attribution.md   # the marks, and the open gap: the 3-way merge with the disk carries no marks yet
- wiki/pages/core/history/ctxm-folder/draft.md   # the draft this task starts and previews, and its page to extend (draft-preview.md is new)
- wiki/pages/core/library/flattening.md   # flatten_with_own: the own layer after the templates, source `.`

## Goal
Core can start a draft from a project (its templates, values and pin, or nothing for a new folder) and preview it:
every file the draft would write, with its full content, each line's mark (a template, the project's own layer, or
already in the file) and its difference to the file on disk, planned exactly as applying it would plan, without
writing anything (REQ-009 §2.4–2.6, §2a.1–2a.3; ADR-022 §2, §4, §5).

## Acceptance criteria
```gherkin
Scenario: a new project's draft
  Given an empty folder and a draft of [game-code, nix] with an own fragment adding a Project section to CLAUDE.md
  When the draft is previewed
  Then every file game-code and nix write is listed with its content, CLAUDE.md's lines are marked by template and
    its Project section as the project's own

Scenario: a draft that adds to an applied project
  Given a project with game-code applied and edited by the owner, and a draft started from it that adds nix
  When the draft is previewed
  Then each file's content equals what applying nix would write today, the owner's lines are marked as already in
    the file, and each file shows its difference to the file on disk

Scenario: the library moved on
  Given a draft made at one library commit, and a later commit changing game-code
  When the draft is previewed
  Then it is planned at the current commit and says the library changed since the draft

Scenario: a preview writes nothing
  Given any draft
  When it is previewed
  Then no file in the project or in .ctxm/ changes

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- One planning path: the preview uses the same planning as apply, update and unapply (with the own layer passed in),
  so what it shows is byte for byte what an apply of the draft writes at that commit (REQ-009 §3).
- Marks for a file that goes through the three-way merge with the disk follow the lines of the merged result; lines
  the owner wrote are marked as already in the file. The rule is written in the wiki.
- No CLI or server change (TSK-161, TSK-162); applying a draft and keeping the own layer is TSK-167.

## Out of scope
- Writing a draft's result, the own layer after apply, removing the draft (TSK-167).

## Testing notes
- Core tests on an in-memory library and project: new folder with own fragment, applied project plus a template,
  library moved on, nothing written.

## Release notes
- (with TSK-161) A draft can be previewed before anything is written.

## Log
- 2026-11-18: written by the Leader; the draft's core was split into preview (this task) and apply (TSK-167).
- 2026-11-18: references set by the librarian (72028952). Leader: attribution.md and plans/update-whole.md join scope (their lines on marks through the merge go stale with this task). Dispatched to worker (wave 6, parallel with TSK-156).
- 2026-11-18: submission 664264cb. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — plan_added/plan_whole plan a list of templates with update's steps; I reused plan_whole's steps (split into plan_files) for the draft's whole
  Wiki: must-read wiki/pages/core/history/plans/attribution.md — the open gap "the 3-way merge with the disk carries no marks yet"; closed by aligning the merged result with the combined content's marks
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — Draft { templates, values, commit, own }, Draft::validate; the preview validates the draft first
  Wiki: must-read wiki/pages/core/library/flattening.md — flatten_with_own appends own entries last in draft order with fragment = own_fragment_path (read it from the draft, not the store); I zip own entries with draft.own
  Wiki: also used wiki/pages/core/history/status-and-diff.md (ChangeSides for the diff), wiki/pages/core/history/plans/update-plan.md
  Wiki: created wiki/pages/core/history/ctxm-folder/draft-preview.md
  Wiki: updated wiki/pages/core/history/ctxm-folder/README.md, wiki/pages/core/history/ctxm-folder/draft.md, wiki/pages/core/history/plans/attribution.md, wiki/pages/core/history/plans/update-whole.md
  Wiki: saved ~15 min (flattening.md: an own entry's fragment path must be read from the draft, not the store)
  Proposed: records/build/software-development-and-management/proposed/update-whole-planning-file.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: `preview_draft`, `plan_files` and a test helper take 4 arguments; clean-code rule 4). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — plan_added plans the whole with plan_update's steps (plan_whole), every template at the request's commit; checked that plan_drafted runs the same plan_files
  Wiki: must-read wiki/pages/core/history/plans/attribution.md — the 3-way merge with the disk carried no marks (the gap TSK-160 closes); checked after_merge aligns with the combined content's marks
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — Draft { templates, values, commit, own }, OwnFragment has no executable flag; checked own fragments are planned non-executable
  Wiki: must-read wiki/pages/core/library/flattening.md — an own entry's fragment is own_fragment_path, not a library path, appended last in the draft's order; checked the partition/zip in read_fragments
  Wiki: also used wiki/pages/development/rust-workspace.md (clippy's 4-argument threshold, review catches free functions with 4), .claude/rules/clean-code.md
  Wiki: saved ~5 min (rust-workspace.md: why clippy passed the 4-argument functions)
  Leader decision: proposed/update-whole-planning-file.md triaged into this task (correction, standing approval): crates/core/src/update/whole.rs and update/whole/** join scope so the planning code can leave update/mod.rs.
- 2026-11-18: round-2 submission 892db2ef. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — plan_whole's steps are what the draft runs; they now live in update/whole.rs
  Wiki: must-read wiki/pages/core/history/plans/attribution.md — marks follow lines via the diffy alignment; reused unchanged for the merged result
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — Draft::validate runs before planning (PreviewError::Draft)
  Wiki: must-read wiki/pages/core/library/flattening.md — own entries come last in draft order, bytes read from the draft
  Wiki: also used wiki/pages/development/rust-workspace.md (cited by the reviewer: clippy's argument threshold is 4, so review catches 4-argument functions)
  Wiki: updated wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/core/history/plans/update-whole.md, wiki/pages/core/history/created-folders.md
  Wiki: saved ~0 min | cost ~0 min (round 2 needed no lookups)
  Proposed: records/build/software-development-and-management/proposed/update-error-mapping-repeated.md
- 2026-11-18: review round 2 PASS. Merged 06d82d48; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — plan_added plans the whole with plan_whole's steps; checked plan_drafted still runs the same plan_files, now in update/whole.rs
  Wiki: must-read wiki/pages/core/history/plans/attribution.md — after the 3-way merge, lines the combined content lacks are Existing; unchanged in this round
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — Draft::validate runs before planning; still the first step of preview_draft
  Wiki: must-read wiki/pages/core/library/flattening.md — own entries come last in the draft's order with fragment = own_fragment_path; read_fragments moved unchanged
  Wiki: also used wiki/pages/development/rust-workspace.md (rule 4: review checks free functions for 4 arguments), wiki/pages/core/history/created-folders.md
  Wiki: saved ~0 min | cost ~0 min (round 2 needed no lookups)
  Proposed: records/build/software-development-and-management/proposed/update-error-mapping-repeated.md (joined as finder; filed by the worker)
