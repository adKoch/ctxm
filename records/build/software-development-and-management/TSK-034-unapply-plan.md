---
id: TSK-034
title: Plan an unapply — give the user back their original files, keeping local edits that merge
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-034-unapply-plan
depends_on: [TSK-015]
scope: [crates/core/src/unapply/** (new), crates/core/src/lib.rs (one line `pub mod unapply;`, shared with TSK-039), crates/core/src/history/** (only what unapply needs to save; TSK-039 changes nothing there), crates/core/src/update/** and crates/core/src/apply/** (only to share code, behaviour unchanged), wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/history/apply-plan.md   # the review content, code-running marks and identifier the unapply plan repeats
  - wiki/pages/core/history/write-refusals.md   # what a write refuses, rollback, release of stored copies
  - wiki/pages/core/formats/handler-pitfalls.md   # 3-way merge edge cases (CRLF, BOM, conflict shapes) of the restore merge
  - wiki/pages/core/formats/markdown/update.md   # how Markdown merges per section in a 3-way merge
  - wiki/pages/core/history/status-and-diff.md   # file states; a conflicted file is refused
  - wiki/pages/testing/probes/history-lock-probes.md   # hostile and old locks
  - wiki/pages/security/README.md   # code-running marks
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014; re-cut by the Leader)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/history/update-plan.md   # closest model: the plan of the other direction, per-file merge, Keep/Drop, identifier
- wiki/pages/core/history/update-and-unapply.md   # the unapply rule (ADR-004) and the review step (ADR-014)
- wiki/pages/core/history/ctxm-folder.md   # base, rendered, `base = false`, `conflicted` in the lock

`[worker]`
- wiki/pages/core/history/project-files.md   # the write plan and how stored copies are released

`[reviewer]`
- wiki/pages/testing/probes/update-probes.md   # check every branch for the user's original in `.ctxm/base`

## Goal
The core can say exactly what removing a template from a project will do: every file ctxm changed goes back to what
it was before the first apply, the user's later edits are kept where they merge cleanly, and anything that cannot be
given back cleanly is reported and stays recoverable — with the same review content and plan identity as an apply
(ADR-004, ADR-008, REQ-001 §6 "unapply restores the original files").

## Acceptance criteria
```gherkin
Scenario: an unapply restores the originals
  Given a project with an existing CLAUDE.md, applied with a template that also created .claude/settings.json
  When the unapply is planned and nothing was edited since
  Then CLAUDE.md is planned back to its base byte for byte (executable flag included), settings.json is removed,
    and `.ctxm/` is removed with nothing of the history left

Scenario: local edits survive where they merge cleanly
  Given a user edit in a part of CLAUDE.md the template did not touch
  When the unapply is planned
  Then the planned CLAUDE.md is the base with the user's edit

Scenario: nothing that cannot be given back cleanly is lost
  Given an edit that conflicts with removing the template's part, a file the apply created and the user edited, and
    a file the user deleted
  When the unapply is planned
  Then each is left as it is on disk and reported, no conflict markers are written, and every original that could
    not be restored stays recoverable in `.ctxm/` while the rest of the history is removed

Scenario: one file at a time
  Given a project with three managed files
  When the unapply of one file is planned
  Then only that file is restored and leaves the history; the others stay managed, as before

Scenario: an unapply has a review and an identity, and respects conflicts
  Given any unapply plan, or a project with a file an update left conflicted
  When it is planned
  Then the plan has the same per-file review content, code-running marks and identifier rules as an apply and writes
    nothing; a conflicted file is refused with a named error that points to `ctxm resolve`
```

## Constraints
- Pure core (ADR-002); reads through the ports, output is a write plan built with the history.
- Restoring uses the handlers' 3-way `merge` (base `rendered`, ours the file on disk, theirs the stored base).
- Dependencies per ADR-012.

## Out of scope
- The `unapply` command (TSK-036); the registry (TSK-016).

## Testing notes
Plan against in-memory projects applied (and updated) with `MemoryStore` libraries; check plans byte for byte, that
planning writes nothing, and that every original is either restored or still stored.

## Release notes
(internal) ctxm can work out how to give a project back its original files.

## Log
- 2026-10-11: created by the Leader from the milestone 3 re-cut. Wave 6, in parallel with TSK-035.
- 2026-10-11: librarian batch b2f4d20 set `wiki:` and Must read. Dispatched to worker (worktree), wave 6.
- 2026-10-12: work interrupted by an abrupt stop; worker resumed. Submission cf08876 on task/TSK-034-unapply-plan
  (`plan_unapply`; conflicted and deleted originals are held with their copies; a restored file keeps its on-disk
  executable flag). Note: with TSK-039's resolve.md, wiki/pages/core/history/ goes to 11 items (limit 10) — librarian
  at the next batch. Worker's lines:
  Wiki: must-read wiki/pages/core/history/update-plan.md — a dropped Keep file that existed before stays in the history with its copies (Record::Held); the unapply holds conflicted and deleted originals the same way
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — ADR-004 unapply rule: restore base, keep edits that merge cleanly, report the rest; ADR-014 review content and plan identifier
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — read_base returns None only when has_base is false; a missing base is MissingCopy, so it is never taken for a file the apply created (tested)
  Wiki: must-read wiki/pages/core/history/project-files.md — compose_update's Release (Remove/Restore/Keep) removes both stored copies; compose_unapply reuses release_changes
  Wiki: also used wiki/pages/core/history/apply-plan.md, write-refusals.md (executable:false never clears a bit), status-and-diff.md, core/formats/handler-pitfalls.md (CRLF and BOM cases tested), core/formats/markdown/update.md, testing/probes/update-probes.md, development/rust-workspace.md, development/working-in-worktrees.md
  Wiki: created wiki/pages/core/history/unapply-plan.md (wiki/pages/core/history/ is now at the 10-item limit)
  Wiki: updated wiki/pages/core/history/README.md, project-files.md, update-and-unapply.md
  Wiki: saved ~15 min (update-plan.md + update-probes.md: the Held pattern for originals, and checking every branch for the base copy)
  Proposed: records/build/software-development-and-management/proposed/empty-ctxm-folder-after-unapply.md
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking, to the owner: Markdown unapply always falls back to the line merge,
  so an edit next to the template's appended section is reported as a conflict; a restored file cannot get back a
  non-executable flag the template changed (the original flag is not stored); for TSK-036: unapplying every file one
  by one leaves an empty template in the lock; no test unapplies after an update). Reviewer's lines:
  Wiki: must-read wiki/pages/testing/probes/update-probes.md — check every branch for the user's `.ctxm/base/<path>` copy (REQ-001 P1). Every unapply branch either restores the original to disk or holds it (`Record::Held`).
  Wiki: read wiki/pages/core/history/update-plan.md, update-and-unapply.md, ctxm-folder.md, core/formats/markdown/update.md, the new core/history/unapply-plan.md, .claude/rules/clean-code.md, wiki/guidelines.md (10-item folder limit; core/history/ is at 10)
  Wiki: saved ~10 min (update-probes.md: knowing to check the held branch for the base copy)
  Wiki: missing — markdown/update.md does not say that a 3-way merge where one side lacks the template's headings (always true for an unapply) never merges per section; I put this in a note at /home/adam/projects/context-manager/agents/reviewer/unapply-restore-merge.md for the librarian
