---
id: TSK-nnn
title: git2 and io reasons in library error messages are printed unescaped
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-032]
scope: [crates/library-git/src/tree.rs, crates/library-git/src/create.rs, crates/library-git/src/error.rs, crates/library-git/src/tests/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-032 reviewer]
approved_by:
---
## Goal
Filed by the Leader from the TSK-032 review, suggestion 1 (verbatim):

crates/library-git/src/tree.rs:144, crates/library-git/src/create.rs:155 (`failed(path, error.message())`), and the
`reason` that `CreateError::Failed` prints — git2 and io messages are still put into messages unescaped.
- A git2 message can quote the path it failed on, so a hostile library location could still reach the terminal raw
  through `CreateError::Failed` or a `StoreError` from `failure()`.
- This was already so before the change, and the worker named it. Escaping the reason is a small follow-up that fits
  the task's goal ("every error message that prints a library-supplied name or path"). Worth a proposed correction.

The outcome wanted: every error message that can carry a library-supplied path reaches the terminal escaped once.
