---
id: TSK-015
title: Plan an update — bring a template's changes into a project, keeping local edits, reporting conflicts
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-015-update-plan
depends_on: [TSK-014, TSK-033]
scope: [crates/core/src/update/** (new), crates/core/src/lib.rs (one line `pub mod update;`), crates/core/src/history/model.rs, crates/core/src/history/lock.rs, crates/core/src/history/validate.rs, crates/core/src/history/save.rs, crates/core/src/history/mod.rs (re-exports only), crates/core/src/history/tests/**, crates/core/src/apply/** (only to share code with the update, behaviour unchanged), crates/core/src/status/tests.rs, tests/e2e/src/managed_project.rs and crates/cli/src/commands/apply/review/tests.rs (the added field in their struct literals only; managed_project.rs and review/tests.rs shared with TSK-037), wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/formats/markdown/update.md   # how the handlers' 3-way merge behaves (TSK-038 fixes the fragment BOM case there)
  - wiki/pages/core/formats/handler-pitfalls.md   # 3-way merge edge cases the update relies on
  - wiki/pages/core/history/project-files.md   # reads and writes through the port, the write plan
  - wiki/pages/core/history/status-and-diff.md   # file states and how a conflicted file would show
  - wiki/pages/core/library/storage-and-pins.md   # reading a template at two commits
  - wiki/pages/core/rendering/README.md   # re-rendering with project values overridden by update values
  - wiki/pages/testing/probes/history-lock-probes.md   # hostile and old locks, timing of checks over all files
  - wiki/pages/security/README.md   # code-running marks the update must carry as an apply does
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-007, ADR-008, ADR-014; re-cut by the Leader)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/apply-plan.md   # closest model: review content, plan identity, write plan, code-running marks
- wiki/pages/core/history/update-and-unapply.md   # the 3-way update rules and the review step an update must match
- wiki/pages/core/history/ctxm-folder.md   # what the lock holds and its format version, which gains a conflicted state

[worker]
- wiki/pages/core/history/project-files.md   # reads and writes through the port, the write plan

[reviewer, tester]
- wiki/pages/testing/probing-refusals.md   # probe one construct per case

## Goal
The core can say exactly what updating a project to a newer library commit will do: every managed file re-rendered
and merged three ways (stored `rendered` as base, the file on disk as ours, the new render as theirs), local edits kept,
conflicts marked and recorded, files the template added or dropped handled — with the same review content and plan
identity as an apply (ADR-004, ADR-008, ADR-014).

## Acceptance criteria
```gherkin
Scenario: a local edit and a template change in different places both survive
  Given a project applied at commit C1 whose CLAUDE.md the user edited in one section
  And the template changed another section at commit C2
  When the update to C2 is planned
  Then the planned CLAUDE.md has both changes, the new history records C2 and the new rendered copy, and no conflict

Scenario: a change to the same place is a conflict, never resolved silently
  Given a local edit and a template change to the same lines
  When the update is planned
  Then the planned file holds both sides marked as a conflict (diff3 style), the history records the file as
    conflicted, and the plan says how many files are conflicted

Scenario: the template adds, drops or keeps files unchanged
  Given the template at C2 adds a target, drops a target the user never edited, and drops one the user edited
  When the update is planned
  Then the new target is planned as in an apply, the unedited dropped file is removed, the edited dropped file is kept
    and reported, and files with nothing new are left unchanged

Scenario: an update has a review and an identity
  Given any update plan
  When it is made twice from the same inputs
  Then it has the same identifier (and a different one if any input changes), the same per-file review content and
    code-running marks as an apply, and planning writes nothing
```

## Constraints
- Pure core (ADR-002); reads through the ports, output is a write plan built with the history (as `compose_save`).
- Merging uses the handlers' 3-way `merge` as they are (per section, per key, line fallback); a handler change is
  out of scope (TSK-038 fixes the fragment BOM case in parallel).
- The lock gains what is needed to record a conflicted file, with a format version that old locks still read.
- Variables: the history's project values, overridden by values given to the update (ADR-007).
- Dependencies per ADR-012.

## Out of scope
- The `update`, `resolve` and `diff --incoming` commands (TSK-035); unapply (TSK-034); `update --all` (TSK-016).

## Testing notes
Plan against in-memory libraries with two commits and projects with local edits; check plans byte for byte and that
planning writes nothing.

## Release notes
(internal) ctxm can work out an update that keeps your edits and marks conflicts.

## Log
- 2026-10-11: created by the Leader (milestone 3 re-cut: TSK-015 core update plan; CLI in TSK-035; unapply TSK-034,
  TSK-036). Folds in proposed `update-merge-fragment-bom`. Wave 5, in parallel with TSK-037.
- 2026-10-11: Leader split on the librarian's flag (5 areas): the fragment BOM case in the handlers' 3-way merge moves to TSK-038 (wave 5, in parallel); TSK-015 keeps the update plan and the lock's conflicted state. Librarian batch 1cda854 set `wiki:` and Must read.
- 2026-10-11: librarian 70cb3f7 set references after the split. Dispatched to worker (worktree), wave 5.
- 2026-10-11: worker Exception (input-required): a conflicted flag in `ManagedFile`/`History` breaks struct literals
  in `status/tests.rs` and `tests/e2e/src/managed_project.rs`, outside scope. Leader: option 1 — scope adds those two
  files for the added field only (managed_project.rs shared with TSK-037; the second to merge brings main in).
- 2026-10-11: Leader: scope adds crates/cli/src/commands/apply/review/tests.rs for the added field only (TSK-037 adds a `ManagedFile` literal there).
- 2026-10-11: submission b5d4993 on task/TSK-015-update-plan (main merged in at 7a9a9c7; worktree
  .claude/worktrees/tsk-015-update-plan, the first one was removed while the worker waited). Lock version 2 with
  `conflicted`. Leader: a dropped, unedited target that existed before the first apply gets its base restored rather
  than removed — accepted (REQ-001 P1; the scenario's "removed" holds for files the apply created). Worker's lines:
  Wiki: must-read wiki/pages/core/history/apply-plan.md — the apply's rendered copy equals what goes on disk, so it is the update's merge base; plan identity is a length-prefixed SHA-256 with a version tag
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — rendered is base, current is ours, new render is theirs; conflicts are marked, never resolved silently; exit 2 needs a conflict count
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock reads its version first and refuses unknown keys, so the conflicted state needed version 2 with version 1 still read
  Wiki: must-read wiki/pages/core/history/project-files.md — `BaseCopy::Keep` for updates; a removed file that is already gone is no error, so released copies can always be removed
  Wiki: also used wiki/pages/core/formats/markdown/update.md, wiki/pages/core/rendering/README.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/testing/probes/history-lock-probes.md
  Wiki: created wiki/pages/core/history/update-plan.md
  Wiki: updated wiki/pages/core/history/README.md, ctxm-folder.md, project-files.md, update-and-unapply.md, apply-plan.md, status-and-diff.md (`--incoming` now points to TSK-035; conflicted flag not shown yet)
  Wiki: saved ~15 min (apply-plan.md) | cost ~5 min (whether diffy's default conflict style is diff3: read diffy 0.4.2 source; now stated in update-plan.md)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (blocking: a dropped target the user edited or deleted that existed
  before the first apply loses its stored base when it is kept and unmanaged — the original becomes unrecoverable;
  non-blocking: a released file drops its `conflicted` state from the count; history/mod.rs outside scope (Leader:
  scope extended for its re-exports); a broken doc comment; cli-binary-probes.md still writes version 1 (librarian)).
  Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/apply-plan.md — the apply's rendered copy equals what went on disk, so it is the update's merge base; plan identity is a tagged, length-prefixed SHA-256
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — conflicts are marked and reported, never resolved silently; unapply restores `base`, which is why dropping a base copy matters
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base` is the file before the first apply; the lock reads its version first and refuses unknown keys
  Wiki: must-read wiki/pages/testing/probing-refusals.md — one construct per refusal case; refusals.rs and the lock tests probe one construct each and check the error names it
  Wiki: read wiki/pages/core/history/update-plan.md (new), project-files.md, status-and-diff.md; also used records/discover/business-analysis/REQ-001-ctxm-mvp.md (P1), .claude/rules/clean-code.md
  Wiki: saved ~10 min (update-and-unapply.md) | cost ~5 min (whether a released file's base copy may be dropped: no wiki rule on releasing managed files)
- 2026-10-11: back to the worker, review round 2/3.
- 2026-10-11: round 2 submission 14beb2b: an edited or deleted dropped file with a base stays managed (`Record::Held`)
  with its copies; a kept conflicted file is still counted. Worker's lines:
  Wiki: must-read wiki/pages/core/history/apply-plan.md — the apply's rendered copy equals what went on disk, so it is the update's merge base
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — unapply restores base, keeping local edits, so a kept file with a base must stay managed for unapply to reach it
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — base copies live only at .ctxm/base/<path>; nothing else keeps the original
  Wiki: must-read wiki/pages/core/history/project-files.md — `Release` removes both copies, so a file whose base must survive cannot be released
  Wiki: updated wiki/pages/core/history/update-plan.md (dropped files: a `Keep` file with a base stays managed with its copies; a conflicted `Keep` file is still counted)
  Wiki: saved ~5 min (update-plan.md, my own page from round 1)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (no new findings). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/apply-plan.md — the apply's rendered copy equals what went on disk, so it is the merge base; plan identity is a tagged SHA-256 (the round 2 refactor keeps the hashed order)
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — unapply restores `base`, so a held file must stay in the history with its copies
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base` is the file before the first apply, stored only at `.ctxm/base/<path>`
  Wiki: must-read wiki/pages/testing/probing-refusals.md — one construct per case; the two new tests each probe one case
  Wiki: read wiki/pages/core/history/update-plan.md (round 2 edit)
  Wiki: saved ~5 min (update-plan.md) | cost ~0 min
