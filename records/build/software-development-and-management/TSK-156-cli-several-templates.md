---
id: TSK-156
title: "CLI: update and unapply for a project with several templates"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-156-cli-update-unapply
depends_on: [TSK-153, TSK-154, TSK-155]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands/update.rs, crates/cli/src/commands/update/planner.rs, crates/cli/src/commands/update/review.rs, crates/cli/src/commands/update/review/**, crates/cli/src/commands/update/outcome.rs, crates/cli/src/commands/update/outcome/**, crates/cli/src/commands/update/working_tree.rs, crates/cli/src/commands/update/working_tree/**, crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, crates/cli/src/commands/apply/added.rs, tests/e2e/tests/cli_several_templates_update*.rs, docs/cli.md, wiki/pages/cli/update-command.md, wiki/pages/cli/unapply-command.md, wiki/pages/cli/unapply*/**, wiki/pages/cli/apply-command.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/cli/unapply-command.md                 # flow of unapply to extend with --template (564 words: trim or split before editing)
  - wiki/pages/core/history/plans/unapply-plan.md       # plan_unapplying (TSK-155) and the plan unapply shows
  - wiki/pages/cli/apply-review.md                      # review words and marks shared by apply and update
  - wiki/pages/core/history/update-and-unapply.md       # review step and merge semantics
  - wiki/pages/testing/e2e.md                           # e2e approach and cli_sandbox for the new tests
  - wiki/pages/cli/output-and-exit-codes.md             # exit codes that keep their meaning
  - wiki/pages/development/wiki-pages.md                # form of the wiki pages this task edits
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/apply-command.md   # closest model: TSK-154 made apply add a template (added.rs, the conflict lines to share, cli_apply_adds.rs)
- wiki/pages/cli/update-command.md   # the update flow and review this task changes for several templates

[worker, reviewer]
- wiki/pages/core/history/plans/update-whole.md   # core update over several templates; names TSK-156 as the lifting of the single-template refusal

## Goal
From the command line, `ctxm update` brings every template of a project up to date together, and one template can be
taken out while the others stay, each with the review, `--dry-run` and `--yes` flow of 0.6 (REQ-009 §2.1, §2.2,
§2a.4).

## Acceptance criteria
```gherkin
Scenario: update brings every template
  Given a project with templates game-code and nix, where CLAUDE.md belongs to both, and newer versions of both
  When the owner runs ctxm update --dry-run, then ctxm update --yes <id>
  Then the review names both templates at the new commit, and both templates' changes are written

Scenario: one template is taken out
  Given the same project
  When the owner runs ctxm unapply --template nix --dry-run, then with --yes <id>
  Then nix's files get their originals back, CLAUDE.md keeps game-code's parts, and the lock lists only game-code

Scenario: everything still comes out, and one file still comes out
  Given the same project
  When the owner runs ctxm unapply <file>, or ctxm unapply (no template or file) on a project with one template
  Then they behave as in 0.6; plain ctxm unapply on a project with several templates is refused, naming them and
    pointing to --template, until TSK-168

Scenario: a template the project does not have
  When the owner runs ctxm unapply --template rust
  Then it is refused naming rust, exit 1, and nothing is written

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md describes adding, updating and taking out templates
```

## Constraints
- ADR-014: existing porcelain record kinds keep their fields; exit codes keep their meaning.
- `ctxm update` takes no template name: every template moves together (REQ-009 §2a.4 waits on the owner; see Log).
- Taking out one template is `--template <name>`: the positional argument stays a file, as in 0.6.
- The conflict-count and resolve-hint lines repeated in apply/added.rs (TSK-154) are shared with update's, not repeated.
- Unapplying one of several templates opens the library at the project's pin (TSK-155 `pin_after`).
- Core behaviour is not changed here; reviews keep marking code-running files.

## Out of scope
- `ctxm status`, porcelain of status, the registry and `ctxm update --all` (TSK-166); drafts (TSK-161); server and
  web UI (TSK-162, TSK-163).

## Testing notes
- E2E tests on temporary projects with a test library of two templates sharing CLAUDE.md, driving the real CLI:
  update, unapply --template, unapply of everything and of one file, an unknown template.

## Release notes
- `ctxm update` brings every template of a project up to date, and `ctxm unapply --template <name>` takes one out.

## Log
- 2026-11-18: written by the Leader. Leader decision within REQ-009 §2.2: `--template <name>` rather than a second
  positional, because `ctxm unapply <file>` already takes a path. Open with the owner: §2a.4 `update <template>`.
  Carries proposed/cli-doc-apply-second-template.md (docs/cli.md for apply) as part of the docs criterion.
  Also carries proposed/apply-added-conflict-lines-repeated.md.
- 2026-11-18: references set by the librarian (231d34ce). Split by the Leader on the librarian's flag (4 areas):
  this task keeps update and unapply; status, porcelain, the registry and update --all go to TSK-166 (after this
  one: update --all needs this task's planner). Note from TSK-155's review: an UpdatePlan drops the 0.6 `Keep`
  reasons for files only the removed template wrote; the review text may only say they are kept.
- 2026-11-18: dispatched to worker (wave 6).
- 2026-11-18: exception (input-required): the core has no plan taking out every template at once, so plain `ctxm unapply` on several templates cannot meet scenario 3 within scope; work committed d5502e09 with an interim refusal. Leader decision (within REQ-009 §2.2, §2a.8): option 1 as a separate core task, TSK-168 (take out every template in one plan, and wire plain `ctxm unapply` to it); scenario 3 of this task amended to the interim refusal. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/cli/apply-command.md — added.rs repeated update's conflict lines; they now live in update/review/conflicts.rs and both use them
  Wiki: must-read wiki/pages/cli/update-command.md — Session/Run flow and `ReviewedFile` sharing; the porcelain `update_plan` record kinds keep their fields
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — `UpdateRequest.template` only picks the project and every template moves to the request's pin, so the CLI passes the first template
  Wiki: read wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/development/wiki-pages.md
  Wiki: updated wiki/pages/cli/unapply-command.md, split into the folder wiki/pages/cli/unapply-command/ (README.md, review.md, and the new taking-out.md)
  Wiki: updated wiki/pages/cli/update-command.md, wiki/pages/cli/apply-command.md, wiki/pages/cli/README.md, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/update-whole.md
  Wiki: updated links only: wiki/pages/testing/e2e.md, wiki/pages/core/history/update-and-unapply.md (they pointed to unapply-command.md)
  Wiki: missing — no page says the core lacks a plan that takes every template out at once; I noted it in unapply-plan.md
  Wiki: saved ~15 min (update-whole.md, unapply-plan.md: request semantics and `pin_after`)
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: no e2e test of the amended scenario 3 refusal). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/cli/apply-command.md — TSK-154's `added.rs` repeated update's conflict lines; I checked that they now come from `update/review/conflicts.rs`
  Wiki: must-read wiki/pages/cli/update-command.md — the porcelain `update_plan` reuses `plan`/`change`/`mark`/`warning` through `FileFacts`; I checked that the several-template change adds records and no fields
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — `UpdateRequest.template` only picks the project and every template moves to the request's pin, so passing the first template is correct
  Wiki: read wiki/pages/cli/unapply-command/taking-out.md, wiki/pages/core/history/plans/unapply-plan.md, .claude/rules/clean-code.md
  Wiki: saved ~10 min (update-whole.md: request semantics, no need to read crates/core/src/update)
- 2026-11-18: round-2 submission 577eda80. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/cli/apply-command.md — added.rs takes its conflict lines from update/review/conflicts.rs
  Wiki: must-read wiki/pages/cli/update-command.md — porcelain record kinds keep their fields; `up-to-date` is printed once per template
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — every template moves to the request's pin, so the CLI passes the first template
  Wiki: updated wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/taking-out.md
  Wiki: saved ~5 min (unapply-command/taking-out.md: test layout to extend)
  Proposed: records/build/software-development-and-management/proposed/porcelain-up-to-date-conflicted-unused.md
- 2026-11-18: review round 2 PASS (nitpick: docs/cli.md:76 still ~170 columns). Merged 3c2f7565; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/cli/apply-command.md — added.rs takes its conflict lines from update/review/conflicts.rs (unchanged this round)
  Wiki: must-read wiki/pages/cli/update-command.md — porcelain record kinds keep their fields; this round changes only the update.rs module doc
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — the CLI passes the first template and the core moves all; TSK-160's edit to this page merges cleanly with this branch
  Wiki: read wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/taking-out.md (round-2 edits)
  Wiki: saved ~3 min (taking-out.md: test list to compare with the e2e file)
  Proposed: records/build/software-development-and-management/proposed/porcelain-up-to-date-conflicted-unused.md (joined: filed by the worker from my round-1 finding 3)
