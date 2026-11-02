---
id: TSK-090
title: "library-git: each write rule in one place; GitLibrary's doc comment names every write"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-090-library-git-write-helpers
depends_on: [TSK-082]
scope: [crates/library-git/src/library.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs, crates/library-git/src/write/**, crates/library-git/src/tests/describe.rs, crates/library-git/src/tests/author_support.rs, wiki/pages/core/storing-authored-templates.md, wiki/pages/core/library/writing-copies.md, wiki/pages/core/library/editing-descriptions.md, wiki/pages/testing/git-writer-probes.md]
wiki:
  - wiki/pages/core/library/editing-descriptions.md   # the description save and its refuse_if_unsaved check
  - wiki/pages/core/library/writing-copies.md   # the copy write and the placement it builds
  - wiki/pages/testing/probes/mutation-and-mode-probes.md   # execute-bit rule and umask 022/002/077 mode tests
  - wiki/pages/development/rust-workspace.md   # crate layout and clean-code rules for the refactor
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-082 reviewer
approved_by: standing approval (corrections)
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/core/storing-authored-templates.md   # closest model: the authored-template write whose copies are removed
- wiki/pages/testing/git-writer-probes.md   # what to re-probe on any git write change (behaviour must not change)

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

Also, the doc comment of `GitLibrary` (`crates/library-git/src/library.rs`, lines 17-18) says "Only the two writes
touch them" (the working tree and the index), naming `store_copy` and `store_description`. Since TSK-082,
`store_template` (`write/author.rs`) writes the working tree and the index too. A reader misses the third write.

## Acceptance criteria
```gherkin
Scenario: each rule lives once
  When a reader looks for how a git write hashes a placement, sets the execute bit, decides that a path is unsaved, or lists a commit's changed paths
  Then each is in one place, used by every write and test that needs it
  And the copy, description and authored-template writes behave as before

Scenario: the doc comment names every write
  When a reader opens GitLibrary's doc comment
  Then it names every LibraryWriter method that touches the working tree and the index

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the existing tests pass unchanged
```

## Constraints
- No change in behaviour; the existing tests pass unchanged. Whether the description save should also check the
  execute bit is a behaviour change and not part of this item.

## Out of scope
- New refusals. Other docs.

## Testing notes
- `scripts/check.sh`; the mode tests under umask 022, 002 and 077.

## Release notes
- None (internal).

## Log
- 2026-11-02: triaged by the Leader from proposed/library-git-write-helpers-repeated.md and
  proposed/git-library-doc-two-writes.md (TSK-082 review): a correction (behaviour unchanged, one worker session,
  serves 0.4). Standing approval. Milestone 1, wave 3, beside TSK-083 and TSK-084 (no shared code). Librarian
  references before dispatch.
- 2026-11-02: librarian batch 3a9a02e set wiki: and Must read. Scope extended by the Leader with the four pages that describe the write helpers (librarian gap). Dispatched to worker (worktree), milestone 1 wave 3.
- 2026-11-02: submitted 9979166 (build, lint, test, check-wiki ok; library-git tests under umask 022/002/077).
- Wiki: must-read wiki/pages/core/storing-authored-templates.md — an executable gets an execute bit wherever it has the read bit, "as for a copy", and a file that turns plain loses all execute bits; this is why one shared rule plus a separate clear step fits
- Wiki: must-read wiki/pages/testing/git-writer-probes.md — the disk is checked by execute bits only and the tests must run under umask 022, 002 and 077; I ran all three
- Wiki: read wiki/pages/testing/probes/mutation-and-mode-probes.md, wiki/pages/core/library/editing-descriptions.md, wiki/pages/core/library/writing-copies.md
- Wiki: updated wiki/pages/core/library/editing-descriptions.md (holds_committed is shared; only the author save also compares the execute bit), wiki/pages/core/library/writing-copies.md (the execute-bit rule lives once, in make_executable), wiki/pages/core/storing-authored-templates.md (Code: the helpers shared with the other writes), wiki/pages/testing/git-writer-probes.md (a change to a shared helper re-probes every write)
- Wiki: saved ~5 min (testing/probes/mutation-and-mode-probes.md: how to run the umask tests)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on 9979166 (2 non-blocking: writing-copies.md:30 "once" holds only in this crate, project-fs/src/mode.rs has the same rule; make_not_executable has no doc comment). The wording goes to the milestone 1 maintenance batch.
- Wiki: must-read wiki/pages/core/storing-authored-templates.md — an executable gets an execute bit wherever it has the read bit, as for a copy, and a file that turns plain loses all execute bits; I used this to confirm that make_executable plus make_not_executable equals the old apply_mode.
- Wiki: must-read wiki/pages/testing/git-writer-probes.md — the disk is checked by execute bits only, under umask 022/002/077; a change to a shared helper re-probes every write.
- Wiki: read wiki/guidelines.md (page front matter, rule lines, word limit), wiki/pages/core/library/editing-descriptions.md, wiki/pages/core/library/writing-copies.md
- Wiki: saved ~3 min (testing/git-writer-probes.md: what counts as an unchanged mode result)
