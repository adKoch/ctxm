---
id: TSK-035
title: "`ctxm update` and `ctxm diff --incoming`"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-035-update-command
depends_on: [TSK-015, TSK-031, TSK-037]
scope: [crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `update` and `diff` lines only; shared with TSK-039), crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/commands/diff.rs, crates/cli/src/commands/apply.rs and crates/cli/src/commands/apply/** (only to share the review and the question, behaviour unchanged), crates/cli/src/porcelain.rs (new record kinds or values only; shared with TSK-039), tests/e2e/src/** (new fixtures only), tests/e2e/tests/cli_update*.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md (text shared with TSK-039), wiki/pages/cli/**, wiki/pages/core/history/plans/update-plan.md]
wiki:
  - wiki/pages/core/history/status-and-diff.md   # file states, local diff; `--incoming` is added here
  - wiki/pages/core/history/ctxm-folder.md   # lock version 2, `conflicted`
  - wiki/pages/core/history/update-and-unapply.md   # the review step and exit code 2 for conflicts
  - wiki/pages/core/history/project-files.md   # the write plan
  - wiki/pages/cli/library-and-config.md   # where the library and history live, `-C`
  - wiki/pages/testing/probes/update-probes.md   # files an update drops, their base copies (reviewer)
  - wiki/pages/testing/probes/history-lock-probes.md   # hand-written locks
  - wiki/pages/testing/probing-refusals.md   # probing each refusal on its own
  - wiki/pages/development/working-in-worktrees.md   # running the binary from a task worktree
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014; re-cut by the Leader)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/cli/apply-command.md   # closest model: the review, question, --dry-run/--yes that `update` shares
- wiki/pages/cli/output-and-exit-codes.md   # colours, --porcelain, escaping, exit codes 0/1/2/3
- wiki/pages/core/history/plans/update-plan.md   # what plan_update gives: conflicts, kept files, identifier

`[worker]`
- wiki/pages/testing/e2e.md   # the ctxm_e2e sandbox and managed_project fixtures to extend

`[reviewer]`
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary: stdin for questions, hand-written locks

## Goal
The user brings a template's newer version into a project with `ctxm update`, reviewing it exactly as an apply, and
sees what an update would bring with `ctxm diff --incoming` (ADR-004, ADR-008, ADR-014, REQ-001 §6).

## Acceptance criteria
```gherkin
Scenario: an update keeps a local edit and brings the template's change
  Given a project applied from the library, a local edit, and a newer library commit that changes another part
  When `ctxm update` runs and the user answers y
  Then the file has both changes, `.ctxm/` records the new commit, and `ctxm status` lists it as modified (the local
    edit); with nothing new in the library the update says the project is up to date and writes nothing

Scenario: the review step and the dry run work as for an apply
  Given an update that changes a script and drops a file
  When `ctxm update` runs, or `ctxm update --dry-run` then `ctxm update --yes <identifier>`
  Then the same per-file review, code-running marks, question, identifier rules and exit codes as `ctxm apply` apply,
    with dropped and kept files listed; `--var k=v` overrides a project value

Scenario: a conflict is written and reported
  Given a local edit and a library change to the same lines
  When `ctxm update` runs and the user answers y
  Then the file holds both sides marked, the review and the summary name the conflicted files, and the exit code is 2

Scenario: what an update would bring
  Given a newer library commit
  When `ctxm diff --incoming` runs (or with a file)
  Then it prints, in the `ctxm diff` format, what the update would change on disk, and writes nothing

Scenario: refusals
  Given a project with no history, or one where the template is not applied
  When `ctxm update` or `ctxm diff --incoming` runs
  Then a named error says why, nothing is written, and the exit code is 1
```

## Constraints
- The plans, conflict counts and identifiers come from the core (`plan_update`, TSK-015); the write goes through
  `crates/project-fs`.
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built; the review and the question are the apply's
  (TSK-031), shared, not copied.
- Dependencies per ADR-012.

## Out of scope
- `resolve` and conflicts in `status` (TSK-039); `unapply` (TSK-034, TSK-036); `update --all` and the registry
  (TSK-016).

## Testing notes
Run the binary on temporary projects and a temporary git library with two commits; answer through stdin; edit files
between steps; check that nothing is written on every path that does not answer y, and the exit codes 0, 1, 2 and 3.

## Release notes
`ctxm update` brings template changes and keeps your edits; `ctxm diff --incoming` shows what an update would bring.

## Log
- 2026-10-11: created by the Leader from the milestone 3 re-cut. Wave 6, in parallel with TSK-034.
- 2026-10-11: librarian batch b2f4d20 set `wiki:` and Must read (flag: wide, 3 areas, three commands). Leader split:
  `resolve` and conflicts in `status` move to TSK-039 (wave 6, in parallel).
- 2026-10-11: references final (librarian 685e9f8). Dispatched to worker (worktree), wave 6.
- 2026-10-12: work interrupted by an abrupt stop; worker resumed. Submission c388240 on task/TSK-035-update-command
  (`ReviewedFile` shared by apply and update; `update` takes no template; "up to date" = same history, every file
  unchanged or skipped; porcelain `drop`, `keep`, `conflict`, `up-to-date`). Leader: the wiki's plan pages moved to
  `core/history/plans/` (librarian, while this task was in review); scope and Must read follow the new path. Worker's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — after `y` the plan is made again and its identifier compared; `--yes` skips that; the update does the same
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — a field that classifies holds a fixed word from a `match` in porcelain.rs, never a Display sentence (drop/keep/conflict follow this)
  Wiki: must-read wiki/pages/core/history/update-plan.md — `conflicted_files` gives the count for exit code 2; `kept_files`/`Keep` and `Drop` (removed or restored) drive the review notes
  Wiki: must-read wiki/pages/testing/e2e.md — fixtures live in the ctxm-e2e library and are never copied into a test file (hence tests/e2e/src/update_sandbox.rs)
  Wiki: also used wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/status-and-diff.md, wiki/guidelines.md (600-word limit)
  Wiki: created wiki/pages/cli/update-command.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/apply-command.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/update-plan.md (577 words), wiki/pages/testing/e2e.md
  Wiki: saved ~15 min (wiki/pages/cli/apply-command.md)
  Proposed: records/build/software-development-and-management/proposed/porcelain-module-size.md
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: three wiki pages edited outside scope — Leader: accepted, needed
  factual updates; porcelain.rs over 200 lines without the exception comment; up-to-date porcelain names no
  conflict records; "them" for one file). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — after `y` the plan is made again and its identifier compared, and `--yes` skips that; update.rs does the same (`check_unchanged_while_asked`), which I probed by hand
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — a field that classifies holds a fixed word from a `match` in porcelain.rs; `update_change_name` adds `drop`/`keep` this way, and the existing record kinds keep their fields
  Wiki: must-read wiki/pages/core/history/update-plan.md — `code_running_changes` counts Create, Modify and Drop; `update_marks` matches it, so the marks and the count agree
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — give stdin to commands that ask; the "changed while the question waited" probe `( sleep …; edit; echo y ) | ctxm …`
  Wiki: read wiki/guidelines.md (600-word limit), .claude/rules/clean-code.md
  Wiki: missing — how to set up a hand-made git library for probing update (saved to agents/reviewer/update-command-probes.md)
  Wiki: saved ~10 min (wiki/pages/testing/probes/cli-binary-probes.md)
- 2026-10-12: merge into main conflicts (cli.rs, commands.rs, porcelain/tests.rs, docs/cli.md, wiki cli/README.md;
  TSK-039 and the wiki plans/ move merged first). Back to the worker to bring main in.
- 2026-10-12: the worker merged main (cd740c5), keeping both tasks' commands, porcelain records, docs and wiki text; minimal tier ok. Merged.
