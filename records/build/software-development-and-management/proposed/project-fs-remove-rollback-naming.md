---
id: TSK-nnn
title: A failed removal followed by a failed rollback can name an unchanged file
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-028]
scope: [crates/project-fs/src/transaction.rs, crates/project-fs/src/tests/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-028 reviewer]
approved_by:
---
## Goal
Filed by the Leader from the TSK-028 review round 2, suggestion 1 (verbatim):

crates/project-fs/src/transaction.rs `remove` — the same kind of bug as round-1 finding 1, on the `Remove` path.
- `back_up` pushes a `Restore` step. If `remove_file` then fails with an error other than NotFound, the target is
  unchanged but the step stays.
- If the rollback's rename also fails, `RollbackFailed` can name that unchanged file.
- It needs two failures in a row (the removal and the rollback's rename), so it is rarer than round 1's case.

The outcome wanted: `RollbackFailed` always names a file left changed, on the `Remove` path as on the write path
(`wiki/pages/core/history/project-files.md`). Also from the same review (note 3): the test
`a_stray_file_at_the_backup_name_is_never_replaced` hard-codes serial 2 in the backup name, so a change in the order of
`next_sibling` calls would make it pass without testing a stray file.
