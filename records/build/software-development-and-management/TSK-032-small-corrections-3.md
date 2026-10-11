---
id: TSK-032
title: Small corrections — library error messages use the one escaping function; failed removals name the right file
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-032-small-corrections-3
depends_on: [TSK-028, TSK-029]
scope: [crates/library-git/src/error.rs, crates/library-git/src/create.rs, crates/library-git/src/tree.rs, crates/library-git/src/library.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs, crates/library-git/src/tests/**, crates/core/src/library/copy/fragments.rs, crates/core/src/library/tests/**, crates/project-fs/src/transaction.rs, crates/project-fs/src/tests/**, wiki/pages/architecture/project-fs-adapter.md, wiki/pages/core/history/project-files.md, wiki/pages/core/history/write-refusals.md, wiki/pages/cli/output-and-exit-codes.md]
wiki:
  - wiki/pages/architecture/ports-and-adapters.md   # the ports the corrected code sits behind
  - wiki/pages/core/library/writing-copies.md   # the fragments copy code and its error names
  - wiki/pages/core/history/ctxm-folder.md   # history side of the rollback naming
  - wiki/pages/testing/probes/project-write-probes.md   # reviewer: rollback naming and stray-backup probes
  - wiki/pages/testing/git-adapter-probes.md   # reviewer: git library error probes
  - wiki/pages/testing/probing-refusals.md   # reviewer: one construct per case
  - wiki/pages/testing/probes/mutation-and-mode-probes.md   # reviewer: mutation probes in a copy
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-029 reviewer, TSK-028 reviewer]
approved_by: adam koc (standing approval for corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/output-and-exit-codes.md   # closest model: the one escaping function and its grammar (to be edited here)
- wiki/pages/core/history/write-refusals.md   # rollback, `RollbackFailed`, `Remove` (to be edited here)
- wiki/pages/architecture/project-fs-adapter.md   # order of steps, backup names (to be edited here)

## Goal
Two corrections from reviews: every error message that prints a library-supplied name or path uses the core's one
escaping function (ADR-014 §4, TSK-029), and a failed write that cannot be rolled back always names a file that was
left changed, on the removal path as on the write path (ADR-004).

## Acceptance criteria
```gherkin
Scenario: library error messages escape like the preview
  Given a library name or path holding a quote, an apostrophe, a control or an invisible character, or a path that is
    not UTF-8
  When an error message of the git library or of join by copy names it
  Then it is printed with the core's escaping grammar, as `ctxm show` would print it

Scenario: a failed removal followed by a failed rollback names a changed file
  Given a plan that changes one file and removes another, where the removal fails and the rollback's restore fails too
  When the plan is written
  Then `RollbackFailed` names the file that was left changed, never the file whose removal failed and is unchanged

Scenario: the stray-backup test proves what it says
  Given the test that a stray file at a backup name is never replaced
  When the order in which backup names are taken changes
  Then the test still puts the stray file at the name the backup would take
```

## Constraints
- Correction: no other behaviour change; every existing test and vector passes unchanged (a test that pins a wrong
  name is corrected, and the Submission says which).
- Non-UTF-8 paths: the Submission says how they are shown and the docs say the same.

## Out of scope
- New error kinds; rendering limits.

## Testing notes
Mutation probes: each new or corrected test fails on the old code (one construct per case).

## Release notes
(internal) Library errors print names the same way as the preview; failed writes name the right file.

## Log
- 2026-10-11: created by the Leader from proposed `library-git-debug-escaping` (TSK-029 reviewer) and
  `project-fs-remove-rollback-naming` (TSK-028 reviewer). Milestone 3, wave 3.
- 2026-10-11: librarian batch 3a68df1 set `wiki:` and Must read. Dispatched to worker (worktree), wave 3 in parallel.
- 2026-10-11: Leader: scope adds `wiki/pages/core/history/write-refusals.md` (librarian flag: the rollback text moved there).
- 2026-10-11: submission 0cd684b (+ d4727e5, a proposed item) on task/TSK-032-small-corrections-3 (non-UTF-8 paths
  shown lossily, U+FFFD then escaped; double-escaped `WriteError::Failed` reasons now carry the raw name in
  backticks). Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — `ctxm_core::library::escaped` is the only escaping function, and the apostrophe stays unescaped
  Wiki: must-read wiki/pages/core/history/write-refusals.md — RollbackFailed must name a file left changed; the rollback is decided with lstat
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — backups are hard links `.<name>.ctxm-bak-<pid>-<n>`; tests inject a failing step via `with_rename`
  Wiki: updated wiki/pages/cli/output-and-exit-codes.md (errors use the escaping function; non-UTF-8 paths shown lossily; escape once: which error types escape when printed)
  Wiki: updated wiki/pages/core/history/write-refusals.md (a failed Remove with the file unchanged drops its step)
  Wiki: updated wiki/pages/architecture/project-fs-adapter.md (drop_unneeded_backup on removal; test patterns for sibling names and for a failing removal)
  Wiki: saved ~5 min (project-fs-adapter.md) | cost ~10 min (how to make remove_file fail after a successful hard link on Linux: no page covers it; it is now in project-fs-adapter.md)
  Proposed: records/build/software-development-and-management/proposed/docs-cli-non-utf8-paths.md
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: git2/io reasons still unescaped → proposed
  `library-error-reasons-unescaped`, filed by the Leader; transaction.rs grew to 206 lines; output-and-exit-codes.md
  `covers:` lacks library-git/src/error.rs (librarian); docs/cli.md non-UTF-8 note → proposed `docs-cli-non-utf8-paths`;
  three tests can only catch a grammar change — accepted). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — `ctxm_core::library::escaped` is the only escaping function and the apostrophe stays unescaped; used to check that `quoted`/`quoted_path` match the CLI's `shown`
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `RollbackFailed` must name a file left changed; used to judge that dropping the step of a removal that failed with its file unchanged is right
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — the backup is a hard link, or a rename where hard links fail; used to check both outcomes of `remove_file` after `back_up`
  Wiki: read wiki/pages/testing/probes/project-write-probes.md (size only), .claude/rules/clean-code.md
  Wiki: missing — how to run a mutation probe in a `git archive` copy under Nix (the flake in an untracked path is refused); written to agents/reviewer/mutation-probe-copy-nix.md
  Wiki: saved ~5 min (output-and-exit-codes.md) | cost ~5 min (running cargo in a probe copy through the worktree's dev shell)
