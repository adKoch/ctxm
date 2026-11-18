---
id: TSK-166
title: "CLI: status, the registry and update --all for projects with several templates"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-166-cli-status-registry
depends_on: [TSK-156]
scope: [crates/cli/src/commands/status.rs, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, crates/cli/src/registry.rs, crates/cli/src/registry/**, crates/cli/src/commands/update/all.rs, crates/cli/src/commands/update/all/**, crates/cli/src/commands/update/planner.rs, crates/cli/src/commands/update.rs, tests/e2e/tests/cli_status.rs, tests/e2e/tests/cli_several_templates_status*.rs, docs/cli.md, wiki/pages/cli/porcelain.md, wiki/pages/cli/update-all/**, wiki/pages/cli/status*.md, wiki/pages/core/history/registry.md, wiki/pages/core/history/status-and-diff.md]
wiki:
  - wiki/pages/cli/porcelain.md                         # existing record kinds and how new fields are added (ADR-014)
  - wiki/pages/cli/update-all/README.md                 # update --all flow to plan a project once per template
  - wiki/pages/core/history/registry.md                 # registry keyed by template: one project under several
  - wiki/pages/core/history/status-and-diff.md          # status core and CLI side, per-template listing
  - wiki/pages/testing/e2e.md                           # e2e approach and cli_sandbox for the new tests
  - wiki/pages/cli/output-and-exit-codes.md             # exit codes that keep their meaning
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/update-command.md   # the update flow (after TSK-156) that update --all runs per project
- wiki/pages/core/history/status-and-diff.md   # status as built: what it lists per file and template

## Goal
`ctxm status` shows every template of a project and which templates each file belongs to, the registry knows a
project under each of its templates, and `ctxm update --all <template>` reaches each project once (REQ-009 §2a.4,
§2a.5).

## Acceptance criteria
```gherkin
Scenario: status shows every template
  Given a project with templates game-code and nix, where CLAUDE.md belongs to both
  When the owner runs ctxm status, and ctxm status --porcelain
  Then both templates are listed in order, CLAUDE.md shows both, and porcelain lines keep their existing fields

Scenario: the registry knows the project under each template
  Given a project to which nix was added after game-code
  When the registry is read
  Then the project is listed under both templates, and taking nix out removes it from nix's list only

Scenario: update --all reaches each project once
  Given the project and another project using only nix
  When the owner runs ctxm update --all nix --dry-run
  Then each project is planned once, and the project with two templates is planned with both

Scenario: a project with one template looks as before
  Given a project with one template
  When the owner runs ctxm status and ctxm status --porcelain
  Then the output equals 0.6's

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md describes status and update --all for several templates
```

## Constraints
- ADR-014: existing porcelain record kinds keep their fields; new information goes in new record kinds or trailing
  fields that docs/cli.md describes. Exit codes keep their meaning.
- Core behaviour is not changed here.

## Out of scope
- `ctxm update` and `ctxm unapply` of one project (TSK-156); drafts (TSK-161); server and web UI.

## Testing notes
- E2E tests on temporary projects: status (both outputs) with two templates and with one, the registry after
  apply and unapply --template, update --all over two projects.

## Release notes
- `ctxm status` lists a project's templates, and `ctxm update --all` reaches projects with several templates.

## Log
- 2026-11-18: split from TSK-156 by the Leader (librarian's flag: 4 areas); references taken over from TSK-156's
  batch (231d34ce).
- 2026-11-18: dispatched to worker (wave 7, parallel with the other wave-7 task).
- 2026-11-18: exception (input-required): update --all's refusal of several templates lives in update/planner.rs (outside scope); partial work committed 19e73e2a. Leader decision (scoping slip; no task in flight touches them): option 3, crates/cli/src/commands/update/planner.rs and crates/cli/src/commands/update.rs join `scope:`, and proposed/porcelain-up-to-date-conflicted-unused.md is folded in. Sent back to the worker.
  Wiki: must-read wiki/pages/cli/update-command.md — `applied_named` (`update --all`) still refuses a project with several templates, waiting for TSK-166; that is the blocker.
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — `status` prints `template ...` lines, then `<state padded> <path>`; porcelain gives `applied` and `file` records. I extended both.
  Wiki: read wiki/pages/cli/porcelain.md, wiki/pages/cli/update-all/README.md, wiki/pages/core/history/registry.md, wiki/pages/testing/e2e.md
  Wiki: updated wiki/pages/core/history/status-and-diff.md, wiki/pages/cli/porcelain.md, wiki/pages/core/history/registry.md
  Wiki: saved ~10 min (update-all/README.md and registry.md: the flow and where the registry is read and written)
- 2026-11-18: submission 3d8f09d7 (on 19e73e2a). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/cli/update-command.md — `applied_named` (`update --all`) refused a project with several templates until TSK-166; `Run::update` is the shared per-project flow update --all calls
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — `status` prints `template ...` lines, then `<state padded> <path>`; porcelain gives `applied` and `file` records
  Wiki: read wiki/pages/cli/porcelain.md, wiki/pages/cli/update-all/README.md, wiki/pages/core/history/registry.md, wiki/pages/testing/e2e.md
  Wiki: updated wiki/pages/core/history/status-and-diff.md, wiki/pages/cli/porcelain.md, wiki/pages/core/history/registry.md, wiki/pages/cli/update-all/README.md, wiki/pages/cli/update-command.md
  Wiki: saved ~10 min (update-all/README.md and registry.md: the flow and where the registry is read and written)
- 2026-11-18: review round 1 PASS (non-blocking: e2e order equals name order; two lines over 120 columns; server incoming.rs comment stale, filed as proposed). Merged e3eab153; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/cli/update-command.md — `Run::update` is the shared per-project flow that `update --all` calls, and `applied_named` refused a project with several templates until this task.
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — `status` prints `template ...` lines and then `<state padded> <path>`; porcelain gives `applied` and `file` records.
  Wiki: read wiki/pages/cli/porcelain.md, wiki/pages/cli/update-all/README.md, wiki/pages/core/history/registry.md, wiki/guidelines.md
  Wiki: also used crates/core/src/history/model.rs doc comments (the template order)
  Wiki: saved ~5 min (update-all/README.md: where `applied_named` sits in a turn)
  Proposed: records/build/software-development-and-management/proposed/server-incoming-comment-says-update-refuses.md
