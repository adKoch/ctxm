---
id: TSK-034
title: Plan an unapply — give the user back their original files, keeping local edits that merge
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-034-unapply-plan
depends_on: [TSK-015]
scope: [crates/core/src/unapply/** (new), crates/core/src/lib.rs (one line `pub mod unapply;`, shared with TSK-035), crates/core/src/history/** (only what unapply needs to save; TSK-035 changes nothing there), crates/core/src/update/** and crates/core/src/apply/** (only to share code, behaviour unchanged), wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/history/apply-plan.md   # the review content, code-running marks and identifier the unapply plan repeats
  - wiki/pages/core/history/write-refusals.md   # what a write refuses, rollback, release of stored copies
  - wiki/pages/core/formats/handler-pitfalls.md   # 3-way merge edge cases (CRLF, BOM, conflict shapes) of the restore merge
  - wiki/pages/core/formats/markdown/update.md   # how Markdown merges per section in a 3-way merge
  - wiki/pages/core/history/status-and-diff.md   # file states; a conflicted file is refused
  - wiki/pages/testing/probes/history-lock-probes.md   # hostile and old locks
  - wiki/pages/security/README.md   # code-running marks
rounds: { review: 0/3, defect: 0/3 }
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
