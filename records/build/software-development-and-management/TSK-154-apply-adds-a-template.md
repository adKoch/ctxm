---
id: TSK-154
title: "Core: apply adds a template to a project that already has one"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-154-apply-adds
depends_on: [TSK-153, TSK-165]
scope: [crates/core/src/apply/mod.rs, crates/core/src/apply/error.rs, crates/core/src/apply/plan.rs, crates/core/src/apply/identity.rs, crates/core/src/apply/tests/**, crates/core/src/update/mod.rs, crates/core/src/update/plan.rs, crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/plans/apply-identifier.md, wiki/pages/core/history/plans/update-whole.md, wiki/pages/cli/apply-command.md, tests/e2e/tests/cli_apply_refusals.rs, tests/e2e/tests/cli_apply_adds.rs]
wiki:
  - wiki/pages/core/history/plans/apply-identifier.md   # the plan identifier and its version tag (first apply differs only by the tag)
  - wiki/pages/core/library/flattening.md   # flatten_list: one whole, a shared layer planned once
  - wiki/pages/core/history/plans/update-plan.md   # the 3-way merge the new whole is planned with
  - wiki/pages/core/history/plans/dropped-files.md   # files the whole no longer writes
  - wiki/pages/core/history/update-and-unapply.md   # review and --yes rules the plan keeps
  - wiki/pages/cli/apply-review.md   # code-running marks in the review
  - wiki/pages/testing/tiers.md   # in-memory doubles for the core tests
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/plans/update-whole.md   # closest model: planning all templates of a project as one whole; TSK-153's tests
- wiki/pages/core/history/plans/apply-plan.md   # the apply plan this task changes (its refusals, steps)

[worker, reviewer]
- wiki/pages/core/history/ctxm-folder/lock.md   # ManagedFile.templates order, kept as added, not sorted
- wiki/pages/cli/apply-command.md   # the CLI flow whose refusal handling changes

## Goal
Applying a template to a project that already has templates adds it at the end of the project's list and plans the
new whole like an update: every template at the given library commit, onto each file's stored original, merged three
ways with the file on disk, so the owner's edits and the other templates' parts are kept (REQ-009 §2.1, §2.6;
ADR-022 §1–2).

## Acceptance criteria
```gherkin
Scenario: a second template joins
  Given a project with template A applied, and a template B that adds a section to CLAUDE.md and a rule file
  When B is applied
  Then the project's templates are [A, B], CLAUDE.md has A's and B's sections and the owner's edits, and B's rule
    file is created

Scenario: a shared layer is written once
  Given A and B both link coding
  When B is applied to a project with A
  Then coding's files are planned once and list the templates that write them

Scenario: applying a template already in the list
  Given a project with A and B applied
  When A is applied again
  Then it is refused, pointing to ctxm update, as in 0.6

Scenario: a first apply is unchanged
  Given a project with no template
  When a template is applied
  Then the plan and its files equal 0.6's (the identifier differs only by its version tag)

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- The refusal of a second, different template is gone; the refusal of a template already applied stays.
- The CLI's apply keeps its review, confirmation and `--dry-run` / `--yes` flow; only its handling of the removed
  refusal changes. Status, update, unapply and the registry for several templates are TSK-156's.
- Code-running files of the added template are marked in the review as for any apply.

## Out of scope
- Unapplying one template (TSK-155); drafts and the own layer (TSK-160); attribution inside files (TSK-159).

## Testing notes
- Core tests on an in-memory library and project: second template, shared layer, already applied, first apply.
- One CLI test that applies a second template to a temporary project.

## Release notes
- (with TSK-156) `ctxm apply <template>` adds a template to a project that already has one.

## Log
- 2026-11-18: written by the Leader.
- 2026-11-18: references set by the librarian (1efcee86); gap: the project-level template order is undocumented until TSK-165 merges. Dispatch after TSK-165 merges.
- 2026-11-18: dispatched to worker (wave 4).
- 2026-11-18: exception (input-required): e2e test cli_apply_refusals.rs asserts the removed refusal, and the required CLI test needs an e2e file; both outside scope. Work committed at 17bdb989, f7c889a4. Leader decision (within the requirement; scoping slip): option 1, `tests/e2e/tests/cli_apply_refusals.rs` (the "another one is refused" part only) and a new `tests/e2e/tests/cli_apply_adds.rs` join `scope:`, plus wiki/pages/cli/apply-command.md (already edited). Design (`plan_applying`, `Applying::{First, Added}`) left to the worker and review. Sent back.
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a file keeps its templates in their order and gains new ones in project order (`[a]` + b → `[a, b]` for the shared coding file)
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — refusals come first; `AlreadyApplied` points to `ctxm update`, and that stays
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — `[[templates]]` keep the order they were added, so appending B keeps [A, B]
  Wiki: must-read wiki/pages/cli/apply-command.md — steps 3, 6 and 7 are shared in `apply/session.rs` (`ReviewedPlan`), which made one generic flow for both plan kinds possible
  Wiki: updated wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/plans/update-whole.md (new "Adding a template" section; fixed the stale "lock sorts templates by name"), wiki/pages/core/history/plans/apply-identifier.md, wiki/pages/cli/apply-command.md
  Wiki: also used wiki/pages/core/history/plans/apply-identifier.md (old-tag comparison method), wiki/pages/core/library/flattening.md
  Wiki: saved ~10 min (apply-identifier.md, old-tag id comparison) | cost ~10 min (no page says which e2e tests assert apply refusals; found by grep)
- 2026-11-18: submission 5814b07e (with 17bdb989, f7c889a4). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a managed file keeps its templates in order and gains new ones in project order, so the shared coding file becomes [a, b]
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — refusals come first; `AlreadyApplied` points to `ctxm update`, and that refusal stays
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — `[[templates]]` keep the order they were added, so appending B keeps [A, B]
  Wiki: must-read wiki/pages/cli/apply-command.md — steps 3, 6 and 7 are shared in `apply/session.rs` (`ReviewedPlan`), which made one generic flow possible
  Wiki: updated wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/plans/update-whole.md (new "Adding a template" section; fixed the stale "lock sorts templates by name"), wiki/pages/core/history/plans/apply-identifier.md, wiki/pages/cli/apply-command.md
  Wiki: also used wiki/pages/core/history/plans/apply-identifier.md (comparing ids with the old tag), wiki/pages/core/library/flattening.md
  Wiki: saved ~10 min (apply-identifier.md, comparing ids with the old tag) | cost ~10 min (no page lists which e2e tests assert apply refusals; found by grep)
  Proposed: records/build/software-development-and-management/proposed/added-section-after-owners-last-line.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: repeated conflict-count/resolve-hint lines in apply/added.rs lack the clean-code rule 17 exception comment). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a managed file keeps the templates it had, then gains new ones in project order; I used this to check `Writers::read` over the appended list, which gives `[a, b]` for the shared coding file
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — refusals come first, and `AlreadyApplied` points to `ctxm update`; checked that `plan_applying` refuses a listed template before planning anything
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — `[[templates]]` keep the order they were added, never sorted; checked against the e2e lock assertion (a before b)
  Wiki: must-read wiki/pages/cli/apply-command.md — step 6, the plan is made again after `y` and compared; checked that `Planner::first`/`added` refuse a plan of the other kind
  Wiki: also used wiki/pages/core/history/plans/apply-identifier.md, crates/core/src/update/identity.rs (what the update id hashes)
  Wiki: missing — no page says which user doc (docs/cli.md) describes apply's refusals, so a task changing them can leave it out of scope
  Wiki: saved ~5 min (update-whole.md) | cost ~5 min (searched for where the user-facing text of the removed refusal lives)
  Proposed: records/build/software-development-and-management/proposed/apply-added-conflict-lines-repeated.md
  Proposed: records/build/software-development-and-management/proposed/cli-doc-apply-second-template.md
- 2026-11-18: round-2 submission ebfbb56d. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a managed file keeps its templates in their order and gains new ones in project order, so the shared coding file lists [a, b]
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — refusals come first; `AlreadyApplied` points to `ctxm update` and stays
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — `[[templates]]` keep the order they were added, so appending B keeps [A, B]
  Wiki: must-read wiki/pages/cli/apply-command.md — steps 3, 6 and 7 are shared in `apply/session.rs`, which made one generic flow possible
  Wiki: read .claude/rules/clean-code.md (the Exceptions section's one-line comment for a broken limit)
  Wiki: saved ~0 min | cost ~0 min (no lookups needed this round)
- 2026-11-18: review round 2 PASS. Merged 90317288; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — a managed file keeps its templates in order and gains new ones in project order (checked in round 1; nothing that depends on it changed this round)
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — refusals come first, and `AlreadyApplied` points to `ctxm update`; the round-2 diff leaves that untouched
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — `[[templates]]` keep the order they were added; no change this round
  Wiki: must-read wiki/pages/cli/apply-command.md — step 4 says `Session::run` is the same for both plan kinds, which is still true after the split
  Wiki: also used .claude/rules/clean-code.md (Exceptions: a one-line comment saying why)
  Wiki: saved ~0 min | cost ~0 min (nothing looked up this round)
  Proposed: records/build/software-development-and-management/proposed/apply-added-conflict-lines-repeated.md
  Proposed: records/build/software-development-and-management/proposed/cli-doc-apply-second-template.md
