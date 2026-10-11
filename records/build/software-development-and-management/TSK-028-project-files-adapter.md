---
id: TSK-028
title: Project files adapter — all-or-nothing writes on disk that never leave the project
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-028-project-files-adapter
depends_on: [TSK-013]
scope: [Cargo.toml (members, dependency lines), Cargo.lock, crates/project-fs/**, wiki/pages/core/history/project-files.md, wiki/pages/architecture/**, wiki/pages/security/**, wiki/pages/testing/probes/** (a new probe page for project writes), wiki/pages/testing/README.md]
wiki:
  - wiki/pages/architecture/ports-and-adapters.md   # the ProjectFiles signatures and the dependency rule for adapter crates
  - wiki/pages/core/history/ctxm-folder.md   # what the lock and the stored copies are: the files the adapter carries
  - wiki/pages/testing/git-writer-probes.md   # modes under umasks, index races: probing a write adapter
  - wiki/pages/testing/probing-refusals.md   # probe one refused construct per case, named error
  - wiki/pages/testing/library-path-probes.md   # path shapes to feed the adapter beside the symlink cases
  - wiki/pages/security/README.md   # project folder boundary (ADR-008)
  - wiki/pages/development/rust-workspace.md   # adding a crate to the workspace
  - wiki/pages/development/working-in-worktrees.md   # probe crates and temporary projects
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008; split out of TSK-013)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/project-files.md   # the port contract as built (TSK-013): what the adapter must do and refuse
- wiki/pages/core/library/writing-copies.md   # closest model: the git writer (TSK-022/025), order, rollback, symlinks, modes
[reviewer, tester]
- wiki/pages/testing/probes/mutation-and-mode-probes.md   # modes under umask 022/002/077, mutation probes, stale-crate pitfall
- wiki/pages/testing/probes/history-lock-probes.md   # questions to ask of any write port; symlink cases

## Goal
ctxm writes a project's files through the `ProjectFiles` port (TSK-013) on the real file system so that a plan of
writes changes all of its files and `.ctxm/` or none of them, and never anything outside the project folder
(ADR-004, ADR-008).

## Acceptance criteria
```gherkin
Scenario: a plan's files are written all or nothing
  Given a plan that writes three files and `.ctxm/`, and the third write fails (a read-only file, a folder where a file goes)
  When the plan is written
  Then the project's files and `.ctxm/` are byte-identical to before, and the error names the file and the reason

Scenario: nothing is written outside the project
  Given a plan whose target passes through a symlink that leads outside the project, or a symlinked `.ctxm/`
  When it is written
  Then it is refused with a named error and nothing is written anywhere

Scenario: executable files are written executable
  Given a plan with an executable script and a plain file
  When it is written on a system with permissions
  Then the script is executable and the plain file is not, regardless of the umask

Scenario: an existing file's other attributes are kept
  Given an existing file that is executable, and a plan that changes its content only
  When it is written
  Then it stays executable

Scenario: unrelated files are untouched
  Given a project with other files, untracked files and a `.git` folder
  When a plan is written
  Then only the plan's paths and `.ctxm/` change
```

## Constraints
- A new adapter crate implementing the core port; writes go through temporary files in the same folder and renames,
  with a rollback that restores every touched file; temporary files never survive a failure.
- Canonical paths only (TSK-010); refuse instead of following symlinks out of the project.
- Tests use temporary project folders and inject failures; no test touches the owner's real files.
- Dependencies per ADR-012.

## Out of scope
- The commands (TSK-014..016); Windows-specific permission handling beyond documenting it.

## Testing notes
Probe crash-like failures between renames (e.g. a failing rename on the second file) and check the rollback.

## Release notes
(internal) Writes to your project are all or nothing and stay inside it.

## Log
- 2026-10-11: created by the Leader (split out of TSK-013 after the librarian flagged its size). Milestone 3, wave 2.
- 2026-10-11: librarian batch 8a6d850 set `wiki:` and Must read. Dispatched to worker (worktree), wave 2 in parallel.
- 2026-10-11: work interrupted by the owner's quota stop; worker resumed. Submission 6e272a2 on
  task/TSK-028-project-files-adapter (decisions for the reviewer: read-only file refused up front; `executable: false`
  never strips an existing x bit; `wiki/pages/development/rust-workspace.md` needs a `crates/project-fs` line — out of
  scope, for the librarian's maintenance batch). Worker's lines:
  Wiki: must-read wiki/pages/core/history/project-files.md — the adapter must refuse any path through a symlink including the last component, return NotAFile for a folder where a file goes, RollbackFailed when the restore fails, and clean emptied folders inside `.ctxm/` only
  Wiki: must-read wiki/pages/core/library/writing-copies.md — executable files get x wherever r is set (umask respected, as in TSK-025), and nothing is written through a symlink
  Wiki: read architecture/ports-and-adapters.md, development/working-in-worktrees.md, testing/probes/mutation-and-mode-probes.md, testing/probes/history-lock-probes.md, security/README.md
  Wiki: created wiki/pages/architecture/project-fs-adapter.md, wiki/pages/testing/probes/project-write-probes.md
  Wiki: updated architecture/{README,workspace,ports-and-adapters}.md, core/history/project-files.md, testing/probes/README.md
  Wiki: saved ~15 min (mutation-and-mode-probes.md, the umask/x-bit rule) | cost ~10 min (a quota stop mid-task; the "one command per call" shell limit)
  Dependency: none (std and ctxm-core only; tempfile is a workspace dev-dependency that already exists)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (blocking: when the rollback fails, `RollbackFailed` can name an
  untouched file and hide the changed one — a `Restore` step is pushed before the rename into place, and a test pins
  the wrong path; non-blocking: `Remove ".ctxm"` on a `.ctxm` file climbs to the project folder and removes it;
  contract page still says the bit is set from `executable`; `back_up` falls back to rename on `AlreadyExists`;
  tests use `std::os::unix` without a cfg gate). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/project-files.md — `RollbackFailed` must name a file left changed (finding 1); emptied folders are removed inside `.ctxm/` only (finding 2)
  Wiki: must-read wiki/pages/core/library/writing-copies.md — x wherever r is set, so the umask is kept; I checked this against mode.rs:33-36
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — compare the executable with a plain sibling written in the same run to catch a forced 0o755; tests/modes.rs:18 does this
  Wiki: must-read wiki/pages/testing/probes/history-lock-probes.md — question for a write port: "what the error says when the rollback itself fails"; probing it found finding 1
  Wiki: read architecture/project-fs-adapter.md (new), testing/probes/project-write-probes.md (new), architecture/ports-and-adapters.md, architecture/workspace.md, .claude/rules/clean-code.md
  Wiki: missing — how to run a probe from a `git archive` copy inside a worktree (`nix develop` refuses the copy's untracked flake.nix); noted in agents/reviewer/
  Wiki: saved ~10 min (history-lock-probes.md, the question list for write ports) | cost ~3 min (nix develop refusing the archived copy)
- 2026-10-11: Leader decisions on the worker's two questions: (a) a read-only file refused up front — accepted (AC 1).
  (b) `executable: false` never removes an existing x bit — accepted for this adapter: a user's local `chmod +x` is a
  local edit (REQ-001 P1, P3) and AC 4 asks the bit to be kept. The contract page must say so (finding 3). A library
  change from executable to plain reaching the project is left to TSK-015's 3-way update. Back to the worker,
  round 2/3.
- 2026-10-11: round 2 submission 024d5f5 (all five findings fixed; a staged temp file left when `back_up` failed was
  found and fixed too). Worker's lines:
  Wiki: must-read wiki/pages/core/history/project-files.md — RollbackFailed must name a file left changed; fixed to match
  Wiki: must-read wiki/pages/core/library/writing-copies.md — a rollback never removes a symlink and only deletes what it placed
  Wiki: updated wiki/pages/core/history/project-files.md
  Wiki: saved ~5 min (project-write-probes.md, the mutation recipe) | cost ~5 min (word limit on the contract page)
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: the `Remove` path has the same naming bug after two failures in a
  row → proposed `project-fs-remove-rollback-naming`, filed by the Leader; two long wiki lines; the stray-backup test
  hard-codes serial 2). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/project-files.md — `RollbackFailed` names a file left changed; I checked the fixed test asserts `a.md` and an unchanged `sub/b.md`
  Wiki: must-read wiki/pages/core/library/writing-copies.md — no temporary file or write survives a failure; I checked `back_up_or_discard` removes the staged file
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — on a resubmission, diff against the previous round, not only the base; I reviewed 6e272a2..024d5f5
  Wiki: must-read wiki/pages/testing/probes/history-lock-probes.md — "what the error says when the rollback itself fails"; I applied the same question to the `Remove` path (suggestion 1)
  Wiki: read architecture/project-fs-adapter.md
  Wiki: saved ~5 min (mutation-and-mode-probes.md, resubmission diffing) | cost ~0 min
