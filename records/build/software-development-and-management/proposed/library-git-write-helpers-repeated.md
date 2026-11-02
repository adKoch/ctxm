---
id:
title: "library-git: the authored-template save repeats three helpers of the other writes"
status: done in TSK-090
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-082]
scope: [crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs, crates/library-git/src/write/**, crates/library-git/src/tests/describe.rs, crates/library-git/src/tests/author_support.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-082 reviewer
approved_by:
---
## Goal
TSK-082 repeats logic that the copy and the description save already have, because the originals were private or
outside its scope (clean-code rule 17, "Don't repeat logic"):
- `write/author/tip.rs` `placement()` is a copy of the private `placement()` in `placement.rs` (hash the bytes,
  build a `Placement`).
- `write/author/worktree.rs` `apply_mode()` repeats the execute-bit rule of `workdir.rs` `make_executable()`
  (`mode | (mode & 0o444) >> 2`).
- `write/author/worktree.rs` `refuse_if_changed()` repeats the "index entry and disk bytes are the committed
  version" check of `write/description.rs` `refuse_if_unsaved()` (the author one also checks the execute bit).
- `tests/author_support.rs` `changed_paths()` repeats the private helper in `tests/describe.rs`.
One rule kept in two places can drift apart (for example the execute-bit rule, or what counts as unsaved).

## Acceptance criteria
```gherkin
Scenario: each rule lives once
  When a reader looks for how a git write hashes a placement, sets the execute bit, decides that a path is unsaved, or lists a commit's changed paths
  Then each is in one place, used by every write and test that needs it
  And the copy, description and authored-template writes behave as before
```

## Constraints
- No change in behaviour; the existing tests pass unchanged. Whether the description save should also check the
  execute bit is a behaviour change and not part of this item.

## Out of scope
- New refusals.

## Testing notes
- `scripts/check.sh`; the mode tests under umask 022, 002 and 077.

## Release notes
- None (internal).
