---
id: TSK-156
title: "CLI: status, update, unapply and the registry for a project with several templates"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-156-cli-several
depends_on: [TSK-153, TSK-154, TSK-155]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands/status.rs, crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, crates/cli/src/commands/apply/added.rs, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, crates/cli/src/registry.rs, crates/cli/src/registry/**, tests/e2e/tests/cli_several_templates*.rs, tests/e2e/tests/cli_status.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

## Goal
From the command line, a project with several templates is as easy to read and change as one with a single
template: status lists every template, update brings them all up to date, one template can be taken out, the
registry knows the project under each template, and the user docs say so (REQ-009 §2.1, §2.2, §2a.4, §2a.5).

## Acceptance criteria
```gherkin
Scenario: status shows every template
  Given a project with templates game-code and nix, where CLAUDE.md belongs to both
  When the owner runs ctxm status, and ctxm status --porcelain
  Then both templates are listed in order, CLAUDE.md shows both, and porcelain lines keep their existing fields

Scenario: update brings every template
  Given newer versions of both templates in the library
  When the owner runs ctxm update --dry-run, then ctxm update --yes <id>
  Then the review names both templates at the new commit, and both templates' changes are written

Scenario: one template is taken out
  Given the same project
  When the owner runs ctxm unapply --template nix --dry-run, then with --yes <id>
  Then nix's files get their originals back, CLAUDE.md keeps game-code's parts, and status lists only game-code
  And ctxm unapply with no template or file still takes out everything, as in 0.6

Scenario: the registry reaches the project once per template
  Given the project and another project, both using nix
  When the owner runs ctxm update --all nix --dry-run
  Then each project is planned once, and the project with two templates is planned with both

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md describes adding, updating and taking out templates
```

## Constraints
- ADR-014: existing porcelain record kinds keep their fields; new information goes in new record kinds or trailing
  fields that docs/cli.md describes. Exit codes keep their meaning.
- `ctxm update` takes no template name: every template moves together (whether one template can be updated alone
  waits on the owner's answer, REQ-009 §2a.4; see Log).
- Taking out one template is `--template <name>`: the positional argument stays a file, as in 0.6.
- The conflict-count and resolve-hint lines repeated in apply/added.rs (TSK-154) are shared with update's, not repeated.
- Core behaviour is not changed here (TSK-153–155 hold it); reviews keep marking code-running files.

## Out of scope
- Drafts and the own layer (TSK-161); the server and web UI (TSK-162, TSK-163).

## Testing notes
- E2E tests on temporary projects with a test library of two templates sharing CLAUDE.md, driving the real CLI:
  status (both outputs), update, unapply --template, update --all.

## Release notes
- A project can use several templates: `ctxm apply` adds one, `ctxm update` brings them all, `ctxm unapply
  --template <name>` takes one out, and `ctxm status` lists them.

## Log
- 2026-11-18: written by the Leader. Leader decision within REQ-009 §2.2: `--template <name>` rather than a second
  positional, because `ctxm unapply <file>` already takes a path. Open with the owner: §2a.4 `update <template>`.
  Carries proposed/cli-doc-apply-second-template.md (docs/cli.md for apply) as part of the docs criterion.
  Also carries proposed/apply-added-conflict-lines-repeated.md: apply/added.rs and update/review.rs are both in scope, so the repeated conflict lines can be shared.
