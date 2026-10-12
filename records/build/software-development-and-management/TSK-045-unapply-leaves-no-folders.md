---
id: TSK-045
title: "Fix DEF-002: an unapply removes the folders the apply created; the review names a cleared executable bit"
status: submitted
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-045-unapply-leaves-no-folders
depends_on: [TSK-036]
scope: [crates/core/src/history/**, crates/core/src/apply/**, crates/core/src/unapply/**, crates/core/src/update/** (only to keep created folders recorded), crates/project-fs/**, crates/cli/src/commands/apply/**, crates/cli/src/commands/unapply/**, crates/cli/src/porcelain/** (new values only), tests/e2e/src/** (fixtures), tests/e2e/tests/cli_journey.rs (remove the `#[ignore]` only), tests/e2e/tests/cli_unapply*.rs, docs/cli.md, wiki/pages/core/history/**, wiki/pages/architecture/project-fs-adapter.md, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 1/3 }
found_by: [milestone 3 test (tester)]
approved_by: adam koc (release plan 0.1; defect fix under REQ-001 §6)
---
## Must read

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
