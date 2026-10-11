---
id: TSK-037
title: Small corrections — one shared CLI e2e sandbox, stable porcelain warnings, review follow-ups
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-037-small-corrections-5
depends_on: [TSK-031, TSK-033]
scope: [tests/e2e/src/** (managed_project.rs shared with TSK-015: one added field in its struct literals), tests/e2e/tests/cli*.rs, crates/cli/src/commands/apply/review.rs, crates/cli/src/commands/apply/review/tests.rs, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/tests.rs, crates/cli/src/commands/diff.rs (one comment), crates/library-git/src/create.rs, crates/library-git/src/tests/**, docs/cli.md, wiki/pages/cli/**, wiki/pages/testing/**]
wiki:
  - wiki/pages/core/history/apply-plan.md   # where "nothing will be managed" comes from (history, Skip entries)
  - wiki/pages/cli/README.md   # crate layout and the e2e test files
  - wiki/pages/testing/tiers.md   # shared test support, no #[path] loading
  - wiki/pages/testing/probes/cli-binary-probes.md   # isolated runs, piped stdin
  - wiki/pages/testing/probes/mutation-and-mode-probes.md   # mutation script with a no-op guard
  - wiki/pages/testing/git-writer-probes.md   # library creation checks (create.rs)
  - wiki/pages/testing/probing-refusals.md   # one construct per probe case
  - wiki/pages/development/working-in-worktrees.md   # shell limits, temp files
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-033 worker, TSK-031 reviewer, TSK-033 reviewer]
approved_by: adam koc (standing approval for corrections)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/apply-command.md   # closest model: the review, the porcelain records and the e2e support it uses
- wiki/pages/cli/output-and-exit-codes.md   # porcelain kinds, escape-once convention, stable words
- wiki/pages/testing/e2e.md   # the shared sandbox and fixtures the CLI tests move onto
## Goal
Corrections from wave 4: the CLI e2e tests share one sandbox like the other fixtures; porcelain `warning` records
carry a stable word per warning kind, as `mark` records do; the apply review takes "nothing will be managed" from the
core's history; a comment says what the code does; and the one untested escaping path in library creation is covered.

## Acceptance criteria
```gherkin
Scenario: the CLI e2e tests share one sandbox
  Given the CLI e2e test files
  When they run the real binary in a throwaway home
  Then they use one shared sandbox with no `#[path]` include and no lint allowance, and every test asserts what it
    asserted before

Scenario: porcelain warnings are stable for scripts
  Given an apply whose plan has a warning
  When `ctxm --porcelain apply --dry-run` prints it
  Then the warning record names its kind with a fixed word documented in docs/cli.md, and the human sentence stays in
    the human output

Scenario: review follow-ups
  Given the apply review and the library creation code
  When their tests run
  Then "nothing will be managed" comes from the plan's history, the `check_all_readable` comment names permission
    failures too, and a test fails if `not_opened` escapes an already escaped message a second time
```

## Constraints
- Correction: no other behaviour change; a porcelain record changes only as the scenario says and docs/cli.md says
  so.

## Out of scope
- New commands; the update work (TSK-015).

## Testing notes
Mutation probes for the porcelain word, the nothing-managed source and `not_opened` (one construct per case).

## Release notes
`--porcelain` warnings name their kind with a fixed word.

## Log
- 2026-10-11: created by the Leader from proposed `e2e-cli-sandbox-path-include` (TSK-033 worker) and
  `cli-apply-review-followups` (TSK-031 and TSK-033 reviewers). Milestone 3, wave 5, in parallel with TSK-015.
- 2026-10-11: librarian batch 1cda854 set `wiki:` and Must read. Dispatched to worker (worktree), wave 5.
- 2026-10-11: Leader: tests/e2e/src/managed_project.rs is shared with TSK-015 (one added `conflicted` field line).
- 2026-10-11: submission 2e8183e on task/TSK-037-small-corrections-5 (new `ManagedFile` literal in
  crates/cli/src/commands/apply/review/tests.rs — shared with TSK-015's added field). Worker's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — the review reuses porcelain's `change_name`/`marks` so both outputs agree; I added the warning word to the same place and recorded the history-based "nothing managed" decision.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — existing porcelain kinds keep their fields and escape once; this guided both the warning field (same position, fixed word) and the `not_opened` escape-once test.
  Wiki: must-read wiki/pages/testing/e2e.md — fixtures live in the `ctxm-e2e` library as `ctxm_e2e::<module>`; the CLI sandbox now follows that.
  Wiki: also used wiki/pages/testing/tiers.md (no `#[path]` loading), wiki/pages/core/history/apply-plan.md (Skip targets are left out of the history)
  Wiki: updated wiki/pages/testing/e2e.md, wiki/pages/cli/README.md, wiki/pages/cli/apply-command.md, wiki/pages/cli/output-and-exit-codes.md
  Wiki: saved ~10 min (wiki/pages/core/history/apply-plan.md)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (note: `history_with_file_of` literal shared with TSK-015, as decided). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — the review reuses porcelain's `change_name`/`marks` so both outputs agree; I checked that the warning word follows the same pattern in `porcelain.rs`.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — existing porcelain kinds keep their fields and escape once; I checked that the warning record keeps its field count and that the `not_opened` reason is escaped once.
  Wiki: must-read wiki/pages/testing/e2e.md — fixtures live in the `ctxm-e2e` library, used as `ctxm_e2e::<module>`, and a test file never copies one; I checked that the CLI sandbox moved there and that `cli.rs`'s duplicate helpers were removed.
  Wiki: also used wiki/pages/core/history/apply-plan.md (skipped targets are not in the history; one template per project), wiki/pages/testing/tiers.md (no `#[path]` loading)
  Wiki: saved ~10 min (wiki/pages/core/history/apply-plan.md)
