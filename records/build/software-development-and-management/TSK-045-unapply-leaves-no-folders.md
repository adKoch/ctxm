---
id: TSK-045
title: "Fix DEF-002: an unapply removes the folders the apply created; the review names a cleared executable bit"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-045-unapply-leaves-no-folders
depends_on: [TSK-036]
scope: [crates/core/src/history/**, crates/core/src/apply/**, crates/core/src/unapply/**, crates/core/src/update/** (only to keep created folders recorded), crates/project-fs/**, crates/cli/src/commands/apply/**, crates/cli/src/commands/unapply/**, crates/cli/src/porcelain/** (new values only), tests/e2e/src/** (fixtures), tests/e2e/tests/cli_journey.rs (remove the `#[ignore]` and the stale DEFECT comment only), tests/e2e/tests/cli_unapply*.rs, docs/cli.md, wiki/pages/core/history/**, wiki/pages/architecture/project-fs-adapter.md, wiki/pages/cli/**, wiki/pages/testing/probes/cli-binary-probes.md, wiki/pages/testing/probes/unapply-probes.md]
wiki:
  - wiki/pages/core/history/plans/apply-plan.md   # what the apply plan records as created; the lock fields to extend
  - wiki/pages/core/history/ctxm-folder.md   # what the lock holds and how older locks read
  - wiki/pages/core/history/write-refusals.md   # rollback of adapter writes, to keep folder changes all or nothing
  - wiki/pages/cli/porcelain.md   # new review values (the cleared executable bit)
  - wiki/pages/cli/apply-command.md   # where the review says EXECUTABLE; steps shared with unapply
  - wiki/pages/core/history/update-and-unapply.md   # unapply rules and the executable-bit wording
  - wiki/pages/testing/e2e.md   # e2e fixtures and the journey test to un-ignore
  - wiki/pages/testing/probes/project-write-probes.md   # probes of failed writes, for folder rollback
rounds: { review: 2/3, defect: 1/3 }
found_by: [milestone 3 test (tester)]
approved_by: adam koc (release plan 0.1; defect fix under REQ-001 §6)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/unapply-plan.md   # closest model: what an unapply plans and what it releases
- wiki/pages/architecture/project-fs-adapter.md   # how files are written, staged and rolled back; where folders get made

[worker, reviewer]
- wiki/pages/core/history/project-files.md   # the port contract: created vs existing files (`None` means created)

[reviewer, tester]
- wiki/pages/testing/probes/unapply-probes.md   # what to probe after an unapply

## Goal
After a full unapply the project is as it was before the first apply, folders included: folders the apply created
for its files are gone, folders the user had stay (DEF-002, REQ-001 §6). And the unapply review says when a restore
clears an executable bit, so the user sees every change before answering (ADR-008, ADR-016, TSK-040 scenario 1).

## Acceptance criteria
```gherkin
Scenario: folders the apply created go with its files
  Given an empty project, and a template whose entry targets `.claude/hooks/a.sh`
  When the template is applied and then unapplied (answering y both times)
  Then the project is exactly as before the apply: no `.ctxm/`, no `.claude/hooks/a.sh`, no `.claude/hooks/`, no
    `.claude/`; the e2e test `a_full_unapply_leaves_no_empty_folder_the_apply_created` passes without `#[ignore]`

Scenario: folders the user had stay
  Given a project that already had an empty `.claude/` folder, or a `.claude/hooks/` with a file of the user's in it
  When the same apply and unapply run
  Then those folders and files are still there, and only what the apply created is gone

Scenario: a folder the user filled after the apply stays
  Given a folder the apply created, into which the user later put a file of their own
  When the template is unapplied
  Then the folder and the user's file stay

Scenario: the review names a cleared executable bit
  Given an unapply or `--take-original` that restores a plain original over a file the template made executable
  When the review is printed (and in `--porcelain`)
  Then the file's line says the executable bit will be removed, as the review already says `EXECUTABLE` for a file
    left executable
```

## Constraints
- Nothing the user had before the first apply is removed, and every write stays all or nothing with rollback
  (ADR-004, TSK-028). Older locks still read; for them the Submission says what happens to folders.
- Dependencies per ADR-012.

## Out of scope
- Several templates per project.

## Testing notes
DEF-002's steps through the binary; the same with pre-existing empty and non-empty folders; a folder filled after the
apply; older locks; a failed write that must bring the folders back.

## Release notes
Unapply removes the folders a template created; the review shows when an executable bit is removed.

## Log
- 2026-10-12: created by the Leader as the fix task for DEF-002 (milestone 3 test), defect round 1/3, with the
  tester's observation on TSK-040 scenario 1 (Leader decision: the review names a cleared bit, ADR-008).
- 2026-10-12: librarian set `wiki:` and Must read. Dispatched to worker (worktree), defect round 1/3.
- 2026-10-12: work interrupted by a usage-limit stop; worker resumed. Submission 56007d9 on
  task/TSK-045-unapply-leaves-no-folders (lock version 4 with `folders`; `ProjectFiles::is_folder`; the adapter removes
  freed empty folders deepest first after success; review `EXECUTABLE BIT REMOVED`, porcelain mode `cleared`). Leader:
  the one struct-literal line each in core resolve/tests.rs and status/tests.rs (outside scope, needed to compile) is
  accepted. Worker's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — with no template left the history is `None`, `compose_unapply` removes the lock, and the adapter removes the emptied `.ctxm/`; the folder removal follows the same after-success model.
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — `.ctxm` cleanup runs only after success so a rollback finds folders as they were; `make_missing` records created folders as `Undo::RemoveFolder`; I placed `empty_folders` removal after the backups are discarded (backups sit beside their files).
  Wiki: must-read wiki/pages/core/history/project-files.md — `has_base == false` / `BaseCopy::None` means the apply created the file; I used the same "missing before the write" logic for folders, via a new `is_folder` port method.
  Wiki: also used wiki/pages/core/history/ctxm-folder.md (lock versioning: a key only from its version, the version read first)
  Wiki: also used wiki/pages/cli/porcelain.md (classifying fields are fixed words from a `match`: `cleared`)
  Wiki: created wiki/pages/core/history/created-folders.md (record, removal, older histories, tests)
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md (trimmed to 563 words; folder pointer, clears_executable), wiki/pages/architecture/project-fs-adapter.md (trimmed to 547 words), wiki/pages/core/history/{README.md, ctxm-folder.md, project-files.md}, wiki/pages/cli/unapply-command.md, wiki/pages/testing/probes/{cli-binary-probes.md (lock version 4), unapply-probes.md (folder probes)}
  Wiki: saved ~15 min (project-fs-adapter.md: transaction order and the after-success `.ctxm` cleanup told me where folder removal belongs) | cost ~5 min (whether the review should list removed folders; nothing in the wiki says)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: save.rs, unapply/review.rs and transaction.rs over the
  200-line limit without split or exception comment; non-blocking: two probe pages outside scope — Leader: accepted,
  scope extended; a stale DEFECT comment in cli_journey.rs — Leader: scope allows its removal; docs/cli.md misses
  folder removal for a file unapply; a dropped wiki fact; a hand-edited lock can name a user's empty folder — accepted
  trade-off). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — with no template left the history is `None` and `compose_unapply` removes the lock. I checked that `freed_folders` returns every recorded folder in that case and only the folders with no managed file left otherwise.
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — the `.ctxm/` cleanup runs only after success so a rollback finds folders as they were. I checked that `remove_if_empty` runs in `finish` after `discard_backups`, never on the rollback path, and probed it with injected `chmod 555` failures.
  Wiki: must-read wiki/pages/core/history/project-files.md — `None`/`has_base == false` means the apply created the file. I checked that only targets with `before.is_none()` feed `missing_folders`.
  Wiki: must-read wiki/pages/testing/probes/unapply-probes.md — keep a snapshot and list folders (`find`), not only files, after each run. I did this for every probe above.
  Wiki: also used wiki/pages/testing/probes/cli-binary-probes.md (isolated `env -i` runs, `echo y |` answers, the race probe with a delayed answer), wiki/pages/core/history/created-folders.md, .claude/rules/clean-code.md
  Wiki: saved ~15 min (cli-binary-probes.md: the race probe and the `chmod 555` failure injection) | cost ~5 min (NixOS host: no /bin/bash or /usr/bin for an `env -i` probe harness; saved in agents/reviewer/binary-probe-harness-nixos.md)
- 2026-10-12: back to the worker, review round 2/3.
- 2026-10-12: round 2 submission 9337a07 (files split to at most 200 lines; docs for file-unapply folder removal; the
  stale comment removed; the dropped wiki fact restored). Worker's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a selected `conflicted` file is refused while the other files can still be unapplied one by one (the fact restored this round).
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — the folder cleanup runs only after success, so a rollback finds every folder as it was; it now sits in `folders::remove_unneeded_folders`, which `Transaction::finish` calls.
  Wiki: must-read wiki/pages/core/history/project-files.md — `compose_unapply(after, released, freed)` builds the unapply plan, and the `freed` folders are removed after success only when empty.
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/cli/unapply-command.md
  Wiki: saved ~5 min (unapply-command.md: knowing where the summary lives made the split straightforward) | cost ~0 min
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (all round-1 findings fixed; re-probed after the refactor). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a selected `conflicted` file is refused while the other files can still be unapplied one by one. I checked that the restored line says so.
  Wiki: must-read wiki/pages/architecture/project-fs-adapter.md — the folder cleanup runs only after success, so a rollback finds every folder as it was. I checked that `finish` still discards the backups before calling `remove_unneeded_folders`, and that the rollback path never calls it.
  Wiki: must-read wiki/pages/core/history/project-files.md — `compose_unapply(after, released, freed)` builds the unapply plan. Only the doc comment changed this round, and its meaning is the same.
  Wiki: must-read wiki/pages/testing/probes/unapply-probes.md — list the folders (`find`) after a full unapply, not only the files. I did this in the re-probe.
  Wiki: also used wiki/pages/cli/unapply-command.md (where the summary code now lives)
  Wiki: saved ~5 min (the probe harness from round 1, agents/reviewer/binary-probe-harness-nixos.md) | cost ~0 min
