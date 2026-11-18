---
id: TSK-167
title: "Core: apply a draft and keep the project's own layer"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-167-draft-apply
depends_on: [TSK-160, TSK-168]
scope: [crates/core/src/draft/**, crates/core/src/update/whole.rs, crates/core/src/update/whole/**, crates/core/src/update/mod.rs, crates/core/src/update/plan.rs, crates/core/src/update/files.rs, crates/core/src/history/**, crates/core/src/unapply/given_back.rs, crates/core/src/unapply/mod.rs, crates/core/src/status/**, wiki/pages/core/history/ctxm-folder/**, wiki/pages/core/history/plans/update-whole.md, wiki/pages/core/history/status-and-diff.md]
wiki:
  - wiki/pages/core/history/plans/unapply-plan.md   # how a template a draft drops is given back (unapply --template)
  - wiki/pages/core/history/plans/unapply-restore.md   # restore of a dropped template's files
  - wiki/pages/core/history/plans/update-plan.md   # the update plan and identifier the own layer must keep through
  - wiki/pages/core/history/status-and-diff.md   # status must report own files as unchanged
  - wiki/pages/core/history/plans/attribution.md   # which template or layer owns each part of a file
  - wiki/pages/core/history/plans/apply-identifier.md   # identifier must differ when library or project moved
  - wiki/pages/core/library/flattening.md   # template order and own layer in the flattening
  - wiki/pages/core/history/created-folders.md   # folders a draft apply creates and unapply removes
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/draft-preview.md   # closest model: TSK-160's planning path that apply must follow byte for byte
- wiki/pages/core/history/ctxm-folder/draft.md   # the Draft type, its own layer and its stored form (TSK-157)
- wiki/pages/core/history/ctxm-folder/lock.md   # the lock format and version the own layer's mark extends
- wiki/pages/core/history/plans/update-whole.md   # the whole an applied draft is later updated through

## Goal
Applying a draft writes exactly what its preview showed, makes the draft the project's setup (its templates in their
order, its values, its own layer), keeps the own layer's fragments in `.ctxm/` as a managed part of the project, and
removes the draft (REQ-009 §2.6, §2a.2–2a.3, §2a.8; ADR-022 §2, §4).

## Acceptance criteria
```gherkin
Scenario: a new project from a draft
  Given an empty folder with a draft of [game-code, nix] and an own fragment for CLAUDE.md and one for
    .claude/rules/project.md
  When the draft is applied
  Then the written files equal the preview's files, the lock lists game-code and nix and the own layer, and the
    draft is gone

Scenario: the own layer stays managed
  Given that project, and a newer game-code in the library
  When the project is updated, and when its status is read
  Then the own parts stay on top of game-code's in CLAUDE.md, .claude/rules/project.md is unchanged, and status
    reports the own files as unchanged

Scenario: a draft that changes an applied project
  Given a project with [game-code, nix] applied, and a draft started from it that removes nix and changes a value
  When the draft is applied
  Then nix's files are given back as unapply --template gives them back, the value is the draft's, and the lock
    lists only game-code

Scenario: the library moved on, or the project changed
  Given a draft previewed at one library commit or one state of the project
  When the draft is applied after either changed
  Then the plan says so and its identifier differs from the preview's, so nothing is written without a new review

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- The draft is the whole setup: values the draft does not have are not kept (Leader decision within REQ-009, Log).
- A file only the own layer writes is managed like any other; the lock records the own layer by its mark, which no
  template can be named (TSK-158). A lock with the own layer may need a new format version; older locks read as
  before.
- Same planning path as the preview (TSK-160), so applying writes byte for byte what the preview showed.
- No CLI change (TSK-161).

## Out of scope
- Commands and the web UI (TSK-161–163).

## Testing notes
- Core tests on an in-memory library and project: new folder, update after apply with the own layer, applied
  project changed by a draft, moved library and moved project.

## Release notes
- (with TSK-161) `ctxm apply` writes a draft into the project; the project's own parts stay managed.

## Log
- 2026-11-18: written in full by the Leader after TSK-160. Leader decisions within REQ-009: a draft is the whole
  setup, so applying it sets the project's values to the draft's; a template a draft drops is given back as
  `unapply --template` does (not dropped as an update drops files). Runs after TSK-168 (both touch core unapply).
- 2026-11-18: references set by the librarian; flag: draft-preview.md, update-whole.md, lock.md, status-and-diff.md near the word limit. Dispatch after TSK-168 merges.
- 2026-11-18: dispatched to worker (wave 8).
- 2026-11-18: submission 6e7c82c8. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — preview runs `plan_drafted` through `plan_whole`'s steps and only skipped recording; apply had to keep that path, so the preview now is the recorded plan.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — own fragments are stored as `[[own]]` entries plus byte-for-byte contents with lenient target listing; I reused that form for `.ctxm/own.toml`.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — the version is read first and each key only from the version that added it (`check_added_keys`); the own mark follows that pattern as format 6.
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a file keeps the templates it had that still write it, then gains new ones (`Writers::templates_of`); the own mark is added last on top of that.
  Wiki: read wiki/pages/core/library/flattening.md, wiki/pages/core/history/plans/unapply-plan.md
  Wiki: created wiki/pages/core/history/ctxm-folder/draft-apply.md
  Wiki: updated wiki/pages/core/history/ctxm-folder/README.md, draft.md, draft-preview.md, lock.md, wiki/pages/core/history/plans/update-whole.md
  Wiki: saved ~15 min (draft-preview.md, update-whole.md)
  Proposed: records/build/software-development-and-management/proposed/own-layer-on-unapply.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: a draft with no templates writes a lock that other paths treat as unmanaged). Leader decisions: (1) a draft with no templates is refused; (2) finding 2 is fixed in this round too: a lock that marks `.` with no `.ctxm/own.toml` is a broken history, as a missing content is; (3) REQ-009 §2a.8 is read as: unapplying every template leaves the own parts in the files as plain text and ctxm leaves the project (TSK-169), so a project with only the own layer never exists. Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — the preview must run the same `plan_drafted` path; I confirmed `preview_draft` is now `plan_draft`'s files and `DraftPreview.id == DraftPlan.plan().id()`, and a test covers it
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — `compose_draft_removal` removes `draft.toml` and its contents while the lock and copies stay; checked that the apply's write plan adds it after the own layer's changes with no path collision
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a key is read only from the version that added it (`check_added_keys`); verified `.` is gated to version 6 and refused before it
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a file keeps its templates that still write it (`Writers::templates_of`); checked `.` is appended last by `Before::templates_of` and that `Before::left_out` decides give-back versus drop
  Wiki: read wiki/pages/core/history/ctxm-folder/draft-apply.md (new), records/discover/business-analysis/REQ-009 (§2.5, §2a.7–2a.8, §6.2)
  Wiki: missing — what a lock with files but no templates means (only own-layer files), and which paths treat "no templates" as "unmanaged"
  Wiki: saved ~10 min (lock.md, update-whole.md) | cost ~15 min (how `apply::plan_applying` and `unapply::remaining` treat a lock without templates)
- 2026-11-18: round-2 submission b4ad0e98. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — the preview runs through `plan_draft`, so the no-template refusal applies to the preview as well
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — a stored draft may have no templates (`start_draft` on a new folder), so the refusal belongs in `plan_draft`, not `Draft::validate`
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a copy the lock promises but `.ctxm/` lacks is `MissingCopy` and never read as absent; the own layer's mark now follows the same rule
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — every whole reads the own layer, so the broken-history check sits in `read_own_layer` and covers every plan
  Wiki: updated wiki/pages/core/history/ctxm-folder/draft-apply.md (now 566 words)
  Wiki: saved ~5 min (draft-apply.md)
- 2026-11-18: review round 2 PASS. Merged 0311f2f5; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — the preview is `plan_draft`'s files, so the no-template refusal covers the preview too; confirmed in `preview.rs`
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — a stored draft is held only to `Draft::validate`, so it may stay empty while it is made; that is why the refusal sits in `plan_draft`
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a copy the lock promises but `.ctxm/` lacks is `MissingCopy`, never read as absent; the `.` mark now follows that rule
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — every whole reads the own layer (update, adding, taking out), so the check in `read_own_layer` covers every plan
  Wiki: read wiki/pages/core/history/ctxm-folder/draft-apply.md
  Wiki: saved ~10 min (draft-apply.md, my round-1 probes)
