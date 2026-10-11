---
id: TSK-035
title: "`ctxm update`, `ctxm resolve` and `ctxm diff --incoming`; status shows conflicts"
status: submitted
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-035-update-command
depends_on: [TSK-015, TSK-031, TSK-037]
scope: [crates/core/src/resolve/** (new), crates/core/src/lib.rs (one line `pub mod resolve;`, shared with TSK-034), crates/core/src/status/**, crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `update`, `resolve` and `diff` lines only), crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/commands/resolve.rs, crates/cli/src/commands/diff.rs, crates/cli/src/commands/status.rs, crates/cli/src/commands/apply.rs and crates/cli/src/commands/apply/** (only to share the review and the question, behaviour unchanged), crates/cli/src/porcelain.rs (new record kinds or values only), tests/e2e/src/** (new fixtures only), tests/e2e/tests/cli_update*.rs, tests/e2e/tests/cli_resolve.rs, tests/e2e/tests/cli_status.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/update-plan.md]
wiki:
  - wiki/pages/core/history/status-and-diff.md   # file states, local diff; the conflicted state and `--incoming` are added here
  - wiki/pages/core/history/ctxm-folder.md   # lock version 2, `conflicted`, what `resolve` changes
  - wiki/pages/core/history/update-and-unapply.md   # the review step and exit code 2 for conflicts
  - wiki/pages/core/history/project-files.md   # the write plan and the save functions `resolve` uses
  - wiki/pages/cli/library-and-config.md   # where the library and history live, `-C`
  - wiki/pages/testing/probes/update-probes.md   # files an update drops, their base copies (reviewer)
  - wiki/pages/testing/probes/history-lock-probes.md   # hand-written locks
  - wiki/pages/testing/probing-refusals.md   # probing each refusal on its own
  - wiki/pages/development/working-in-worktrees.md   # running the binary from a task worktree
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014; re-cut by the Leader)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/cli/apply-command.md   # closest model: the review, question, --dry-run/--yes that `update` shares
- wiki/pages/cli/output-and-exit-codes.md   # colours, --porcelain, escaping, exit codes 0/1/2/3
- wiki/pages/core/history/update-plan.md   # what plan_update gives: conflicts, kept files, identifier

`[worker]`
- wiki/pages/testing/e2e.md   # the ctxm_e2e sandbox and managed_project fixtures to extend

`[reviewer]`
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary: stdin for questions, hand-written locks

## Goal
The user brings a template's newer version into a project with `ctxm update`, reviewing it exactly as an apply; sees
what an update would bring with `ctxm diff --incoming`; sees conflicted files in `ctxm status`; and marks a conflict
done with `ctxm resolve <file>` after fixing it (ADR-004, ADR-008, ADR-014, REQ-001 §6).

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

Scenario: a conflict is written, reported and resolved
  Given a local edit and a library change to the same lines
  When `ctxm update` runs and the user answers y
  Then the file holds both sides marked, the exit code is 2, `ctxm status` lists it as conflicted; `ctxm resolve
    <file>` is refused while the conflict markers ctxm wrote are still in the file, and after the user removes them it
    marks the file resolved and `ctxm status` lists it as modified

Scenario: what an update would bring
  Given a newer library commit
  When `ctxm diff --incoming` runs (or with a file)
  Then it prints, in the `ctxm diff` format, what the update would change on disk, and writes nothing

Scenario: refusals
  Given a project with no history, a `resolve` of a file that is not conflicted, or an unknown file
  When `ctxm update` or `ctxm resolve` runs
  Then a named error says why, nothing is written, and the exit code is 1
```

## Constraints
- The plans, conflict counts and identifiers come from the core (`plan_update`, TSK-015); the write goes through
  `crates/project-fs`. `resolve` records its change through the history's existing save functions (TSK-034 owns
  changes to `crates/core/src/history/**`).
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built; the review and the question are the apply's
  (TSK-031), shared, not copied.
- Dependencies per ADR-012.

## Out of scope
- `unapply` (TSK-034, TSK-036); `update --all` and the registry (TSK-016).

## Testing notes
Run the binary on temporary projects and a temporary git library with two commits; answer through stdin; edit files
between steps; check that nothing is written on every path that does not answer y, and the exit codes 0, 1, 2 and 3.

## Release notes
`ctxm update` brings template changes and keeps your edits; `ctxm resolve` marks a conflict done; `ctxm diff
--incoming` shows what an update would bring.

## Log
- 2026-10-11: created by the Leader from the milestone 3 re-cut. Wave 6, in parallel with TSK-034.
