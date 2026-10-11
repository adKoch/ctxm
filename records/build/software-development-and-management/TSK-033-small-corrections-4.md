---
id: TSK-033
title: Small corrections — read errors say read, raw library reasons escaped, shared test doubles and e2e fixture
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-033-small-corrections-4
depends_on: [TSK-014, TSK-030, TSK-032]
scope: [crates/core/src/history/port.rs, crates/project-fs/src/error.rs, crates/project-fs/src/lib.rs, crates/project-fs/src/tests/**, crates/library-git/src/tree.rs, crates/library-git/src/create.rs, crates/library-git/src/error.rs, crates/library-git/src/tests/**, crates/core/src/history/tests/**, crates/core/src/library/tests/**, crates/core/src/apply/tests/**, crates/core/src/status/**/tests.rs, crates/core/src/lib.rs and crates/core/src/*/mod.rs (test-support module lines only), tests/e2e/src/**, tests/e2e/tests/cli_status.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md (text shared with TSK-031), wiki/pages/core/history/write-refusals.md, wiki/pages/core/history/apply-plan.md and wiki/pages/core/history/status-and-diff.md (test-support lines; text shared with TSK-031), wiki/pages/architecture/project-fs-adapter.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/testing/**]
wiki:
  - wiki/pages/core/history/apply-plan.md   # worker: its tests load the doubles by `#[path]`; page not in scope, report
  - wiki/pages/testing/e2e.md   # the e2e fixture and temporary projects
  - wiki/pages/testing/probes/cli-binary-probes.md   # reviewer, tester: binary probes; the managed project by hand
  - wiki/pages/testing/probes/project-write-probes.md   # reviewer, tester: write and read failures of the adapter
  - wiki/pages/testing/git-adapter-probes.md   # reviewer, tester: library errors with odd paths
  - wiki/pages/testing/probes/mutation-and-mode-probes.md   # reviewer: mutation probes, `{:?}` against `escaped`
  - wiki/pages/core/library/storage-and-pins.md   # the library read side the errors come from
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-030 reviewer, TSK-030 worker, TSK-032 reviewer, TSK-032 worker, TSK-014 worker]
approved_by: adam koc (standing approval for corrections)
---
## Must read
[worker, reviewer]
- wiki/pages/cli/output-and-exit-codes.md   # escaping once, the git library errors, non-UTF-8 paths
- wiki/pages/core/history/write-refusals.md   # write and rollback wording that must stay

[worker]
- wiki/pages/architecture/project-fs-adapter.md   # `ProjectError` and the read paths
- wiki/pages/core/history/status-and-diff.md   # the read side of status and diff, shared doubles

[reviewer]
- wiki/pages/testing/probing-refusals.md   # one construct per mutation case

## Goal
Five corrections from wave 3: a failed read of a project file says it could not be read, not written; git and
operating-system reasons in library errors reach the terminal escaped once (ADR-014 §4); `docs/cli.md` says how a path
that is not UTF-8 is shown; and the test doubles of the ports and the e2e managed-project builder are shared instead of
loaded or copied twice.

## Acceptance criteria
```gherkin
Scenario: a read failure says read
  Given a managed file, a rendered copy or the lock that the user cannot read
  When `ctxm status` or `ctxm diff` runs
  Then the message says the file could not be read and names it, and does not mention writing; write failures and
    rollback messages keep their wording

Scenario: reasons from git and the operating system are escaped
  Given a library location whose path holds a control or an invisible character, and a git or io failure that quotes it
  When the error is printed
  Then the whole message is escaped exactly once with the core's grammar

Scenario: the docs say how a path that is not UTF-8 is shown
  Given docs/cli.md, section Output
  When a reader looks up how an error names a path that is not UTF-8
  Then it says each invalid byte sequence is shown as U+FFFD before escaping, in the same words as the wiki

Scenario: test support is shared
  Given the core test modules of history, library, apply and status, and the e2e tests of status and diff
  When they need the port doubles or a project with a ctxm history
  Then they use one shared copy each, with no `#[path]` include and no lint allowance, test support stays out of
    product code, and every test asserts what it asserted before
```

## Constraints
- Correction: no other behaviour change; every existing test and vector passes unchanged in what it asserts.

## Out of scope
- Other error texts; targets inside `.git/` (owner decision pending).

## Testing notes
Mutation probes for the two message changes (one construct per case); for the shared support, the test count and
assertions are unchanged.

## Release notes
(internal) Read errors say read; library errors are always escaped.

## Log
- 2026-10-11: created by the Leader from proposed `project-read-error-says-write` (TSK-030 reviewer),
  `library-error-reasons-unescaped` (TSK-032 reviewer), `docs-cli-non-utf8-paths` (TSK-032 worker),
  `shared-test-doubles` (TSK-014 worker) and `e2e-managed-project-fixture` (TSK-030 worker). Milestone 3, wave 4, in
  parallel with TSK-031.
- 2026-10-11: librarian batch 06eb527 set `wiki:` and Must read. Dispatched to worker (worktree), wave 4 in parallel.
- 2026-10-11: Leader: scope adds the test-support lines of core/history/apply-plan.md and status-and-diff.md (librarian flag).
- 2026-10-11: submission cb38449 on task/TSK-033-small-corrections-4 (new `ProjectError::ReadFailed`; CreateError
  reasons escaped when built). Leader: the one module line in `crates/core/src/library/tests.rs` (the library's
  test-module root) is accepted as a "test-support module line" within scope. Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — StoreError/OpenError/CreateError are printed as they are, so escaping belongs where the message is made (why the CreateError reason is escaped at construction and the OpenError text is not escaped again)
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `Failed` vs `RollbackFailed` and their meaning, kept word for word; read failures added alongside
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — validate's walk (`lstat` per component) is shared by read and write, hence `as_read` at the read call site
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — status/diff tests reused memory_files by `#[path]`; e2e built histories with `compose_save`
  Wiki: updated wiki/pages/cli/output-and-exit-codes.md (git/io reasons escaped once; docs/cli.md matches)
  Wiki: updated wiki/pages/core/history/write-refusals.md (ReadFailed wording next to Failed/RollbackFailed)
  Wiki: updated wiki/pages/architecture/project-fs-adapter.md (errors of `read`)
  Wiki: updated wiki/pages/core/history/apply-plan.md and wiki/pages/core/history/status-and-diff.md (test-support lines)
  Wiki: updated wiki/pages/testing/e2e.md (shared support section, write_managed_project; removed the stale "Nothing exists yet.")
  Wiki: updated wiki/pages/testing/tiers.md (shared unit-test doubles: import path, never `#[path]`; the testing folder is at its 10-item limit, so no new page)
  Wiki: updated wiki/pages/testing/probes/apply-plan-probes.md (where the doubles are reachable from)
  Wiki: saved ~10 min (output-and-exit-codes.md: the escape-once convention showed that the CreateError reason must not escape the OpenError text again)
  Proposed: records/build/software-development-and-management/proposed/e2e-cli-sandbox-path-include.md
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: `not_opened` untested; a stale comment in cli diff.rs (out of
  scope); long wiki lines; note that TSK-031 must use the shared double paths after this merge). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — StoreError/OpenError/CreateError are printed as they are, so names are escaped where the message is made, while WriteError::Failed and ProjectError escape when printed; I used this to check that each git/io reason is escaped exactly once (CreateError at construction, not_opened passes OpenError through)
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `Failed` ("could not write `p`, nothing was changed") vs `RollbackFailed` wording; checked it is unchanged and now pinned by history/tests/messages.rs
  Wiki: must-read wiki/pages/testing/probing-refusals.md — one construct per case; every mutation probe above changed exactly one construct and was matched to the one test that failed
  Wiki: read wiki/pages/testing/probes/mutation-and-mode-probes.md, wiki/pages/development/working-in-worktrees.md, wiki/guidelines.md
  Wiki: saved ~10 min (mutation-and-mode-probes.md: archive copy plus a target dir per mutation; the warning that `{:?}` vs `escaped` only differs with quotes or double escaping shaped the `display_read` probe)
