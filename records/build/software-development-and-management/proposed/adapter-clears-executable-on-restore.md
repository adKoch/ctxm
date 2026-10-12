---
id:
title: The file-system adapter clears the executable bit when a change says so
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-040]
scope: [crates/project-fs/src/mode.rs, crates/project-fs/src/stage.rs, crates/project-fs/src/transaction.rs, crates/project-fs/src/tests/modes.rs, wiki/pages/core/history/write-refusals.md, wiki/pages/architecture/project-fs-adapter.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-040 worker]
approved_by:
---
## Goal
TSK-040 (ADR-016 decision 2) records each original's executable flag and plans an unapply that gives a plain
original back plain: the write plan carries the change as `FileChange::restore_plain`, whose
`clears_executable()` is true. The core's `MemoryProject` honours it, but the file-system adapter
(`crates/project-fs`, outside TSK-040's scope) still never strips an existing execute bit, so on a real project a
file the template made executable stays executable after `ctxm unapply` (TSK-036). It matters because ADR-016 says
the original comes back in full, flag included; the plan's review already says "not executable".

## Acceptance criteria
```gherkin
Scenario: a change that clears the executable bit leaves the file plain
  Given an executable file in a project
  When a plan with a change whose clears_executable() is true is written by the file-system adapter
  Then the file has no execute bit, and its other permission bits are as before

Scenario: every other write keeps an existing bit
  Given an executable file in a project
  When a plan with a plain write (FileChange::write, executable false) is written
  Then the file is still executable

Scenario: a rollback gives the bit back
  Given a plan that clears the bit of one file and then fails on another
  When it is written
  Then the first file is executable again
```

## Constraints
- The umask is never widened; only execute bits are removed.

## Out of scope
- The unapply command itself (TSK-036).

## Testing notes
Write the plans into a temporary project under umasks 022, 002 and 077 and compare modes (`mutation-and-mode-probes.md`).

## Release notes
(internal) the file-system adapter carries out an unapply's restore of a plain original.
