---
id: TSK-040
title: The history records each original's executable flag, and unapply restores it
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-040-original-executable-flag
depends_on: [TSK-034]
scope: [crates/core/src/history/**, crates/core/src/apply/**, crates/core/src/update/**, crates/core/src/unapply/**, crates/core/src/status/tests.rs, crates/core/src/resolve/tests.rs, tests/e2e/src/managed_project.rs and crates/cli/src/**/tests.rs (struct literals of the history model only), wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/history/project-files.md   # the port that carries the flag; Release of stored copies
  - wiki/pages/core/history/plans/update-plan.md   # the flag in an update; which base survives (the first apply's)
  - wiki/pages/core/history/plans/apply-plan.md   # where the apply records a file that existed before
  - wiki/pages/testing/probes/history-lock-probes.md   # old and hostile locks (versions 1 and 2 must still read)
  - wiki/pages/testing/probes/update-probes.md   # every branch keeps the original's base copy
  - wiki/pages/testing/e2e.md   # managed_project fixture, whose struct literals change
  - wiki/pages/development/golden-vectors.md   # od -c for byte-exact checks
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-034 reviewer]
approved_by: adam koc (ADR-016 decision 2, 2026-10-12)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/history/ctxm-folder.md   # the lock (versions, `executable`, `base`) the flag is added to
- wiki/pages/core/history/plans/unapply-plan.md   # closest model: the restore per file, and its executable-flag note
- wiki/pages/core/history/write-refusals.md   # a write never clears a bit today: the rule this task changes for one case

`[reviewer, tester]`
- wiki/pages/testing/probes/mutation-and-mode-probes.md   # mutation probes and on-disk modes under umasks

## Goal
When ctxm gives a file back, it comes back exactly as it was before the first apply, executable flag included: a
template that made a plain file executable no longer leaves it executable after an unapply (ADR-016, ADR-004).

## Acceptance criteria
```gherkin
Scenario: a plain original made executable comes back plain
  Given a plain file the user had, which an apply made executable
  When the unapply is planned
  Then the restored file is planned not executable, and the review shows the flag change

Scenario: an executable original stays executable
  Given an executable file the user had, which an apply changed
  When the unapply is planned
  Then the restored file is planned executable

Scenario: older histories still read
  Given a lock written before this change (version 1 or 2)
  When it is read and the project is unapplied
  Then nothing is refused; files without a recorded flag behave as today and the review says the flag is unknown

Scenario: the flag survives updates
  Given an applied project that is updated, then unapplied
  When the unapply is planned
  Then the original flag recorded at the first apply is the one restored
```

## Constraints
- Lock change with a format version that older locks still read (ADR-004); the flag is recorded only for files that
  existed before the first apply.
- A write may now clear the executable bit only when an unapply restores an original that was not executable; every
  other write keeps today's rule (an existing bit is never removed). Say in the Submission how the port carries it.
- Dependencies per ADR-012.
- Shared with TSK-016: the history struct literals in tests/e2e/src/managed_project.rs and in crates/cli tests; the
  second to merge brings main in.

## Out of scope
- The Markdown restore (TSK-042); the `unapply` command (TSK-036).

## Testing notes
Plan against in-memory projects; check the lock before and after; mutation probe on the restore of the flag.

## Release notes
Unapply restores a file's original executable flag.

## Log
- 2026-10-12: created by the Leader from ADR-016 decision 2. Milestone 3, wave 7.
- 2026-10-12: librarian batch 8800f28 set `wiki:` and Must read. Dispatched to worker (worktree), wave 7.
- 2026-10-12: submission 8987062 on task/TSK-040-original-executable-flag (lock version 3 with `base_executable`;
  `FileChange::restore_plain` is the only change that may clear a bit; the real adapter does not clear it yet →
  proposed, to land with TSK-036 before unapply is reachable). Leader: the edits to wiki/pages/architecture/* and
  testing/probes/cli-binary-probes.md (outside scope, factual updates for the port and lock version) are accepted.
  Worker's lines:
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — lock is `version = 2` with `[[files]]` path/template/merge_type/executable/base and `conflicted`; version 1 still read, a newer key in an older version refused as unreadable (I followed the same pattern for `base_executable`)
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — restore is merge_file(base=rendered, ours=disk, theirs=stored base) and the flag after a restore was the file's own; held files keep copies
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `executable: false` never removes an existing bit (a local chmod +x is a local edit); now one exception via `restore_plain`
  Wiki: read wiki/pages/core/history/project-files.md, wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/plans/apply-plan.md, wiki/guidelines.md
  Wiki: created wiki/pages/core/history/plans/original-flag.md (where the flag is kept, the unapply, how the port carries it, the adapter gap)
  Wiki: updated wiki/pages/core/history/ctxm-folder.md, plans/unapply-plan.md, plans/update-plan.md, plans/apply-plan.md, plans/README.md, project-files.md, write-refusals.md, architecture/ports-and-adapters.md, architecture/project-fs-adapter.md, testing/probes/cli-binary-probes.md (lock `version = 3`)
  Wiki: saved ~10 min (ctxm-folder.md: the version-key pattern and the validate path) | cost ~5 min (word limits: three plan pages went over 600, so the flag story moved to its own page)
  Proposed: records/build/software-development-and-management/proposed/adapter-clears-executable-on-restore.md
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: the restore always takes the recorded flag, so a user's own chmod
  after the apply is undone — a decision; two names `original_flag` for different things; two long wiki lines; two
  mutation survivors are derived inputs). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — a key in a lock version older than the one that added it is refused as unreadable; the worker follows this for `base_executable` in versions 1 and 2, and I checked it with mutation m6
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — the restore is merge_file(base=rendered, ours=disk, theirs=stored base), which keeps user edits; this is what finding 1 compares the flag handling against
  Wiki: must-read wiki/pages/core/history/write-refusals.md — `executable: false` never removes an existing bit because a local `chmod +x` is a local edit; the basis of finding 1
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — mutation in a `git archive` copy with a `git diff --no-index` guard and a target dir per case; derived-value branches need no test (finding 4)
  Wiki: read wiki/pages/core/history/plans/original-flag.md, project-files.md, update-plan.md, apply-plan.md, architecture/ports-and-adapters.md, architecture/project-fs-adapter.md, testing/probes/cli-binary-probes.md, records/design/architecture-management/ADR-016-unapply-restores-fully.md, .claude/rules/clean-code.md
  Wiki: saved ~10 min (mutation-and-mode-probes.md: ready-made probe script pattern) | cost ~0 min
- 2026-10-12: Leader decision on finding 1 (within REQ-001 P3 and the earlier decision "a local chmod is a local
  edit"): the flag is restored three ways — the recorded original only when the file's flag is still what the apply
  left; a flag the user changed afterwards is kept. Added to TSK-042 (it owns crates/core/src/unapply/** next).
