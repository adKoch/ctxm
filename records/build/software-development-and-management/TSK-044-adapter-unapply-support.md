---
id: TSK-044
title: The file-system adapter clears the executable bit on a plain restore and leaves no empty `.ctxm/`
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-044-adapter-unapply-support
depends_on: [TSK-040, TSK-034]
scope: [crates/project-fs/**, wiki/pages/architecture/project-fs-adapter.md, wiki/pages/core/history/write-refusals.md, wiki/pages/core/history/plans/original-flag.md (the adapter-gap lines only; shared with TSK-042), wiki/pages/testing/probes/project-write-probes.md]
wiki:
  - wiki/pages/core/history/plans/original-flag.md   # the adapter-gap lines to correct; what the core plans
  - wiki/pages/core/history/plans/unapply-plan.md   # the plan that removes the lock and copies
  - wiki/pages/core/history/project-files.md   # the ProjectFiles contract
  - wiki/pages/core/history/ctxm-folder.md   # what .ctxm/ holds
  - wiki/pages/testing/probing-refusals.md   # one construct per case
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-040 worker, TSK-034 worker]
approved_by: adam koc (ADR-016; standing approval for corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/architecture/project-fs-adapter.md   # closest model: the adapter as built, its modes, rollback and tests
- wiki/pages/core/history/write-refusals.md   # clears_executable and restore_plain, the executable rules to keep

[reviewer, tester]
- wiki/pages/testing/probes/project-write-probes.md   # probing the adapter, injected failures, one construct per case
- wiki/pages/testing/probes/mutation-and-mode-probes.md   # umask and mode probes

## Goal
On a real project, an unapply gives everything back as the core plans it: a plain original made executable by a
template comes back plain (ADR-016 decision 2), and after a full unapply nothing of ctxm is left — no empty `.ctxm/`
folder (TSK-034's first scenario, REQ-001 §6).

## Acceptance criteria
```gherkin
Scenario: a change that clears the executable bit leaves the file plain
  Given an executable file in a project
  When a plan with a change whose clears_executable() is true is written by the file-system adapter
  Then the file has no execute bit, and its other permission bits are as before

Scenario: every other write keeps an existing bit
  Given an executable file in a project
  When a plan with a plain write (executable false, not clearing) is written
  Then the file is still executable

Scenario: a rollback gives the bit back
  Given a plan that clears the bit of one file and then fails on another
  When it is written
  Then the first file is executable again, byte for byte as before

Scenario: a plan that empties the history removes `.ctxm/`
  Given a plan that removes the lock and every stored copy
  When it is written
  Then no `.ctxm/` folder is left; a `.ctxm/` that still holds any file the plan did not remove stays, and a
    rollback brings the folder back
```

## Constraints
- All-or-nothing writes and the symlink refusals stay as they are (TSK-028); umask rules for the bits as before.
- Shared with TSK-042: only the adapter-gap lines of wiki/pages/core/history/plans/original-flag.md.
- Dependencies per ADR-012.

## Out of scope
- The `unapply` command (TSK-036); the core plans.

## Testing notes
Temporary projects, umask 022/002/077; injected failures for the rollback; mutation probes, one construct per case.

## Release notes
(internal) Unapply's file writes restore plain files and leave no `.ctxm/` behind.

## Log
- 2026-10-12: created by the Leader from proposed `adapter-clears-executable-on-restore` (TSK-040 worker) and
  `empty-ctxm-folder-after-unapply` (TSK-034 worker), split out of TSK-036 so it can run with TSK-042. Wave 8.
- 2026-10-12: librarian d6005dd set `wiki:` and Must read. Dispatched to worker (worktree), wave 8.
- 2026-10-12: submission 32829c0 on task/TSK-044-adapter-unapply-support (`ExecuteBit { Add, Keep, Clear }`;
  `.ctxm` itself removed when a plan empties it; test `removing_the_last_history_file_keeps_the_history_folder`
  replaced). Leader: the one description line in plans/unapply-plan.md (outside scope, now true; text shared with
  TSK-042) is accepted. Worker's lines:
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — success deletes backups first, then climbs emptied folders inside `.ctxm/`; a rollback restores hard-link backups (the old inode, bits included)
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `executable: false` never strips an existing x; only `restore_plain` (`clears_executable()` true) may
  Wiki: read wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/project-files.md, wiki/pages/core/history/ctxm-folder.md, wiki/pages/testing/probes/project-write-probes.md
  Wiki: updated wiki/pages/architecture/project-fs-adapter.md, wiki/pages/core/history/write-refusals.md, wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/testing/probes/project-write-probes.md
  Wiki: saved ~10 min (project-write-probes.md: the read-only-folder failure injection and the snapshot compare used for both rollback tests)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: transaction.rs 207 lines without an exception comment; the doc
  comment in core history/plan.rs does not say `.ctxm` itself goes). Reviewer's lines:
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — success deletes the backups, then climbs the emptied folders; I used this to confirm that `.ctxm` removal happens only after success.
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `executable: false` never strips an existing x; only `restore_plain` (`clears_executable()` true) may.
  Wiki: must-read wiki/pages/testing/probes/project-write-probes.md — the read-only-folder failure injection plus a snapshot compare is the rollback test shape; both new rollback tests use it.
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — assert only the bits the code sets, or use fixed starting modes with `set_mode`, so tests pass under umask 022/002/077. The clearing tests set the mode explicitly, so they do not depend on the umask.
  Wiki: read wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/history/plans/unapply-plan.md, .claude/rules/clean-code.md
  Wiki: saved ~5 min (project-write-probes.md: the snapshot-compare rollback pattern)
