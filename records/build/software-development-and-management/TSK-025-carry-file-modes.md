---
id: TSK-025
title: Carry the executable bit of library files through reading and join by copy
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-025-carry-file-modes
depends_on: [TSK-022]
scope: [crates/core/src/library/** (store and writer ports, copy plan, test store), crates/library-git/**, tests/fixtures/library/**, wiki/pages/core/library/**, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/testing/git-writer-probes.md]
wiki:
  - wiki/pages/core/library/joining.md   # join by copy as decided; the copy plan the mode must travel through
  - wiki/pages/testing/git-adapter-probes.md   # trees with symlink and submodule entries, git-less runs: build 100755 trees with the treebuilder
  - wiki/pages/testing/library-path-probes.md   # fragment paths the copy plan still checks
  - wiki/pages/development/working-in-worktrees.md   # probe crates and Cargo.lock merges with parallel tasks
  - wiki/pages/testing/e2e.md   # the e2e test that documents the old mode limitation
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-022 reviewer]
approved_by: adam koc (release plan 0.1; REQ-001 P1; Leader: required before apply)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model for the write side (TSK-022): store_copy, working tree and index; holds the 100644 limitation to remove
- wiki/pages/architecture/ports-and-adapters.md   # ADR-002: the port carries a format-neutral notion, not git modes
- wiki/pages/core/library/storage-and-pins.md   # closest model for the read side (TSK-012): tree-only reads, refused entry kinds
[reviewer, tester]
- wiki/pages/testing/git-writer-probes.md   # copy-in-place probes the new mode must not break

## Goal
A fragment's executable bit is part of the fragment: reading the library reports it, and join by copy keeps it, so a
hook script or a skill's helper stays executable (REQ-001 P1). The apply task (TSK-013) then has the mode to write
into projects and to mark as code-running in the review step (ADR-008).

## Acceptance criteria
```gherkin
Scenario: reading reports the executable bit
  Given a library commit where fragment "hooks/check.sh" is mode 100755 and "notes.md" is 100644
  When the fragments are read through the git adapter
  Then "hooks/check.sh" is reported executable and "notes.md" is not

Scenario: a copy keeps the executable bit
  Given a template whose fragments include an executable script and a skill directory with an executable helper
  When it is composed by copy and stored in the library
  Then the copies of both are mode 100755 in the new commit and on disk in the working tree, and other files 100644

Scenario: a mode the library cannot hold is refused, never changed
  Given a library entry that is a symlink, a submodule or another non-file mode inside a fragment directory
  When it is read or copied
  Then it is refused with a named error, as today, and nothing is written

Scenario: existing behaviour is unchanged otherwise
  When the existing library, copy and adapter tests run
  Then they pass, with only the expectations about mode 100644 for executable sources updated
```

## Constraints
- The core stays free of git: the port carries a format-neutral notion (e.g. "executable or not"), not git mode
  numbers (ADR-002). The in-memory test store follows.
- Working-tree files of a copy get the executable permission where the platform has one; document what happens
  where it has none.
- Update `core/library/writing-copies.md` and remove the "always mode 100644" limitation.

## Out of scope
- Writing files into projects (TSK-013 uses this); other permission bits, ownership, timestamps.

## Testing notes
Build repositories with `git2` that hold 100755 entries; check modes with `git2` and the file system; the e2e test in
`tests/e2e` that documents the old limitation may need its expectation changed — say which.

## Release notes
Executable fragments (hook scripts, skill helpers) stay executable when templates are copied.

## Log
- 2026-10-11: created by the Leader from proposed/library-file-mode-not-carried.md (required before apply; P1).
  Milestone 3, wave 1.
- 2026-10-11: librarian batch ffbfadb set `wiki:` and Must read. Dispatched to worker (worktree).
- 2026-10-11: submission 408f41d on task/TSK-025-carry-file-modes. Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — store_copy builds the tree from the plan's fragments, then writes the working-tree files, the index and the commit. The index is read fresh each time, and its 100644 limitation is now removed.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — ADR-002: the core knows no adapters, so the port carries a bool, not git modes.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — reads come from the pinned commit's tree only. A symlink or submodule is a `StoreError` or is missing, and the executable bit now comes from the tree entry.
  Wiki: also used wiki/pages/core/library/joining.md, wiki/pages/testing/git-adapter-probes.md (treebuilder for git-less trees), wiki/pages/testing/git-writer-probes.md, wiki/pages/development/working-in-worktrees.md (shell limits: one command per call, no heredoc plus another command)
  Wiki: updated core/library/writing-copies.md, joining.md, storage-and-pins.md, architecture/ports-and-adapters.md, testing/git-writer-probes.md, testing/git-adapter-probes.md
  Wiki: saved ~10 min (git-adapter-probes: treebuilder approach) | cost ~3 min (worktree shell refused chained commands and heredocs)
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (2 blocking: a test asserts exact 0o644 so it depends on the umask — fails at 002 and 077; `new_fragment` takes 4 arguments. Non-blocking: chmod 755 overrides a restrictive umask; mode constant defined twice; port doc; long wiki line. Mutation probes M1–M4 each fail a new test). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — store_copy writes working-tree files, index entries (read fresh) and the commit from the same placements; the 100644 limit line is the one this task removes.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — ADR-002: core ports carry format-neutral notions, so `is_executable` returns a bool, never a git mode.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — reads come only from the pinned tree; symlinks are a StoreError and never followed.
  Wiki: must-read wiki/pages/testing/git-writer-probes.md — probes compare HEAD, statuses and the working tree, and re-check the cached-index case after a copy.
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/probing-refusals.md, wiki/pages/testing/git-adapter-probes.md (git-less test run)
  Wiki: missing umask dependence of on-disk mode assertions, and mutation probes when the base commit cannot compile the new tests (note left in agents/reviewer/file-modes-umask-and-mutation-probes.md)
  Wiki: saved ~5 min (git-adapter-probes: git-less PATH recipe) | cost ~3 min (how to show "fails on base" when the tests do not compile there)
- 2026-10-11: Leader decision: item 3 adopted — executables get x bits only where r is set (as git does), so the umask is respected; tests assert x-bit presence/absence only. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission f5b0a98 (2 blocking fixed; umask respected; 4–6 done; tests pass under umask 022, 002, 077). Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — the 100644 limitation is removed. Files go to the working tree and index with the commit's content, and the executable bit is now carried with the umask respected.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — ADR-002: the port carries a bool (`is_executable`), not git mode numbers.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — reads come from the pinned tree only. A symlink is a `StoreError` and the executable bit comes from the tree entry (100755).
  Wiki: also used wiki/pages/testing/git-writer-probes.md, wiki/pages/development/working-in-worktrees.md (shell limits: one command per call, no heredoc plus another command; a command naming `ctxm-library-git` was refused by the worktree guard, so I ran the umask loop from a script file in `agents/worker/tmp-task/`)
  Wiki: updated core/library/writing-copies.md, architecture/ports-and-adapters.md, testing/git-writer-probes.md
  Wiki: saved ~5 min (git-writer-probes: umask caveat now recorded for the next tester) | cost ~4 min (a umask loop and a crate name in a command line were refused by the worktree guard)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (tests pass under umask 022/002/077; mutations M1–M4 each caught. Non-blocking: the disk test cannot tell a forced 0o755 from the umask formula → proposed; read side imports the write side's mode constant). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — on disk every file follows the umask, and an executable also gets x wherever r is set; commit and index carry 100755/100644, `template.toml` 100644.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — ADR-002: the port's `is_executable` is a bool; git mode numbers stay in the adapter.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — the executable bit comes from the pinned tree entry (100755 only); a symlink is a StoreError.
  Wiki: must-read wiki/pages/testing/git-writer-probes.md — on-disk modes are checked by execute bits under umask 022, 002 and 077, with `status` clean.
  Wiki: read wiki/pages/testing/git-adapter-probes.md (git-less run), wiki/pages/development/working-in-worktrees.md
  Wiki: missing mutation probes that share a target dir with `git archive` copies reuse stale crates (mtimes); added to agents/reviewer/file-modes-umask-and-mutation-probes.md
  Wiki: saved ~5 min (git-adapter-probes: git-less PATH recipe) | cost ~3 min (a stale crate from the shared target dir in the mutation run)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
