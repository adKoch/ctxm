---
id: TSK-157
title: "Core: a project's draft, stored in .ctxm/"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-157-draft-store
depends_on: [TSK-152]
scope: [crates/core/src/draft/**, crates/core/src/history/layout.rs, crates/core/src/history/mod.rs, crates/core/src/lib.rs, crates/project-fs/src/folders.rs, wiki/pages/core/history/ctxm-folder/draft.md, wiki/pages/core/history/ctxm-folder/README.md]
wiki:
  - wiki/pages/core/history/write-refusals.md   # what a write inside .ctxm/ refuses and how it rolls back
  - wiki/pages/core/history/plans/apply-plan.md   # the target path rules own fragments must follow
  - wiki/pages/core/history/created-folders.md   # folders under .ctxm/ the draft may create and remove
  - wiki/pages/architecture/project-fs-adapter.md   # the real adapter behind the project files port
  - wiki/pages/testing/probes/history/project-write-probes.md   # reviewer and tester: write cases already probed
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/lock.md   # closest model: a stored TOML file, its reads and checks
- wiki/pages/core/history/ctxm-folder/README.md   # what .ctxm/ holds; this task adds the draft page and a row here
- wiki/pages/core/history/project-files.md   # the port every .ctxm/ read and write goes through

## Goal
A project can hold one draft in its `.ctxm/` folder: the ordered templates, the variables, the library commit it was
made at, and the project's own fragments (target, merge type, render flag, content). Core reads, writes and removes
it, so later tasks can preview and apply it (REQ-009 §2.3, §2.5, §2a.2–2a.3, §2a.7; ADR-022 §4).

## Acceptance criteria
```gherkin
Scenario: a draft survives a round trip
  Given a draft with templates [game-code, nix], one variable, a library commit, and an own fragment for CLAUDE.md
  When it is written and read back
  Then every part equals what was written, templates in the same order, the fragment byte for byte

Scenario: no draft
  Given a project with no draft
  When core reads its draft
  Then it is told there is none, and nothing is written

Scenario: removing a draft
  Given a project with a draft
  When the draft is removed
  Then nothing of it is left in .ctxm/, and the lock and stored copies are untouched

Scenario: a broken draft is refused clearly
  Given a draft whose own fragment targets a path outside the project or inside .ctxm/, or names a template twice
  When core reads it
  Then it is refused with an error naming the part

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Writes only inside `.ctxm/`, through the project files port, with the same safety as history writes.
- Path rules for own fragments' targets are the ones apply already enforces for template targets.
- A project without a draft, and every existing lock, behave exactly as before.

## Out of scope
- Planning, previewing or applying a draft (TSK-160); the own layer in flattening (TSK-158); commands (TSK-161).

## Testing notes
- Round trips, absence, removal, refusals, on the in-memory project files.

## Release notes
- (with TSK-161) A project can keep a draft of its setup in `.ctxm/`.

## Log
- 2026-11-18: written by the Leader.
- 2026-11-18: references set by the librarian (c748011c); dispatch after TSK-152 merges. Librarian flag: lock.md says version 4 until TSK-152 merges.
- 2026-11-18: dispatched to worker (wave 2, parallel with the other wave-2 task).
- 2026-11-18: exception (input-required): `history/layout.rs` is private to `history/`, so the draft cannot reach the inside-.ctxm/ check or new paths without a re-export in `history/mod.rs` (outside scope). Leader decision (within the requirement; scoping slip): option 1, `crates/core/src/history/mod.rs` joins `scope:` for the existing `pub use layout::{...}` line only. Sent back to the worker.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a committed lock is outside input and is checked on read like template.toml (canonical paths, none inside .ctxm/, no duplicates); the planned draft read was going to follow this model
  Wiki: must-read wiki/pages/core/history/ctxm-folder/README.md — .ctxm/ holds ctxm.lock and the base/rendered copies; the README's table is where the draft page's row goes
  Wiki: must-read wiki/pages/core/history/project-files.md — every .ctxm/ read and write goes through ProjectFiles, writes are all or nothing via WritePlan, and WritePlan::new refuses non-canonical and colliding paths
  Wiki: read wiki/pages/core/history/write-refusals.md, wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/created-folders.md
  Wiki: cost ~5 min (checking whether any public core API exposes the inside-.ctxm/ check: none does)
- 2026-11-18: submission 8be21b7c. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a committed lock is outside input, checked on read like template.toml (canonical paths, none inside .ctxm/ in any case, no duplicates, newer version read first); the draft's read follows that model
  Wiki: must-read wiki/pages/core/history/ctxm-folder/README.md — .ctxm/ holds the lock and the base/rendered copies; I added the draft's line and table row
  Wiki: must-read wiki/pages/core/history/project-files.md — every .ctxm/ write is a WritePlan applied all or nothing by write_all, and WritePlan::new refuses non-canonical and colliding paths before any file system access (reused for the target checks)
  Wiki: read wiki/pages/core/history/write-refusals.md, wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/created-folders.md
  Wiki: created wiki/pages/core/history/ctxm-folder/draft.md
  Wiki: updated wiki/pages/core/history/ctxm-folder/README.md
  Wiki: saved ~10 min (ctxm-folder/lock.md and project-files.md: the shape of the format and port code to copy)
- 2026-11-18: review round 1 PASS (non-blocking: a draft.toml that no longer parses leaves own/ files behind on removal or replace; a case-only rename of an own target leaves an orphan on Linux; Overlap both ways; `check_commit` repeats the lock's rule). Merged a775aeb5; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a committed lock is outside input: the version is read first so a newer one with extra keys is UnsupportedVersion, paths are canonical and none is inside .ctxm/ in any case; the draft's read was checked against this
  Wiki: must-read wiki/pages/core/history/ctxm-folder/README.md — .ctxm/ holds the lock and base/rendered copies; checked the new draft/ line and table row
  Wiki: must-read wiki/pages/core/history/project-files.md — every .ctxm/ write is a WritePlan applied all or nothing by write_all; used to confirm the compose_draft pattern matches compose_save
  Wiki: read wiki/pages/core/history/write-refusals.md (Remove empties folders inside .ctxm/ only, .ctxm itself included), wiki/pages/core/history/created-folders.md
  Wiki: also used .claude/rules/clean-code.md
  Wiki: saved ~5 min (write-refusals.md: why folders.rs needed no change)
  Proposed: commit-id-rule-repeated.md
