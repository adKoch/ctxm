---
id:
title: An unapply that removes the whole history leaves an empty `.ctxm/` folder on disk
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-034]
scope: [crates/project-fs/src/folders.rs, wiki/pages/core/history/write-refusals.md, wiki/pages/architecture/project-fs-adapter.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-034 worker]
approved_by:
---
## Goal
After an unapply that gives everything back, the project holds nothing of ctxm: TSK-034's first scenario says "`.ctxm/`
is removed with nothing of the history left". The core's unapply plan removes the lock and every stored copy, but
the file-system adapter's `remove_emptied` (`crates/project-fs/src/folders.rs`) removes emptied folders inside
`.ctxm/` and never `.ctxm` itself, so an empty `.ctxm/` folder stays in the user's project after `ctxm unapply`
(TSK-036). It matters because the user expects the project back as it was before the first apply, and a leftover
folder shows up in `ls -a` and may be committed by tools that track empty folders.

## Acceptance criteria
```gherkin
Scenario: a full unapply leaves no .ctxm folder
  Given a project where an unapply plan removes the lock and every stored copy
  When the plan is written by the file-system adapter
  Then the project has no `.ctxm` folder
```

## Constraints
- A `.ctxm/` holding anything else (a file ctxm did not write) stays as it is.

## Out of scope
- The unapply command itself (TSK-036).

## Testing notes
Write a plan with `Remove` for `.ctxm/ctxm.lock` and every copy into a temporary project; list the project folder.

## Release notes
(internal) a full unapply leaves no empty `.ctxm/` folder.
