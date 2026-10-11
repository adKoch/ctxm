---
id: TSK-nnn
title: A failed read of a project file is reported as a failed write
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-028, TSK-030]
scope: [crates/core/src/history/port.rs, crates/project-fs/src/error.rs, crates/project-fs/src/lib.rs, wiki/pages/core/history/write-refusals.md, wiki/pages/architecture/project-fs-adapter.md]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-030 reviewer]
approved_by:
---
## Must read

## Goal
`ProjectDir::read` turns every I/O failure into `ProjectError::Failed`, whose message is always
"could not write `<path>`, nothing was changed: ...". Reads now reach the user through the read-only commands
(TSK-030), so they print a false statement. Probed on commit 5503bb9 (`chmod 000` on the file):
- `ctxm status` with an unreadable lock: `error: could not write `.ctxm/ctxm.lock`, nothing was changed: Permission denied (os error 13)`
- with an unreadable rendered copy: `error: could not write `.ctxm/rendered/a.md`, nothing was changed: ...`
- with an unreadable managed file: `unreadable b.md: could not write `b.md`, nothing was changed: ...`; `ctxm diff`
  fails with the same text.

The outcome wanted: a failed read says it could not read the file; write failures keep their message.

## Acceptance criteria
```gherkin
Scenario: a read failure says read
  Given a managed file, a rendered copy or the lock that the user cannot read
  When `ctxm status` or `ctxm diff` runs
  Then the message says the file could not be read and names it, and does not mention writing
```

## Constraints
- Write failures and rollback messages keep their current wording.

## Out of scope
- Other error texts.

## Testing notes
`chmod 000` on a managed file, `.ctxm/ctxm.lock` and a `.ctxm/rendered/` copy, one at a time; run both commands.

## Release notes
A file ctxm cannot read is reported as unreadable, not as a failed write.

## Log
