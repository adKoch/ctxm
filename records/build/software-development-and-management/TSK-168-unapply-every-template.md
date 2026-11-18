---
id: TSK-168
title: "Take every template out of a project in one plan"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-168-unapply-all
depends_on: [TSK-156]
scope: [crates/core/src/unapply/**, crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, tests/e2e/tests/cli_several_templates_update*.rs, docs/cli.md, wiki/pages/cli/unapply-command/**, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/unapply-restore.md]
wiki:
  - wiki/pages/core/history/plans/update-whole.md   # the several-templates whole TSK-153 built; shared files and edits
  - wiki/pages/cli/unapply-command/review.md   # the review, --dry-run, --yes and identifier flow the plan keeps
  - wiki/pages/testing/probes/history/unapply-probes.md   # past unapply edge cases to cover in core tests
  - wiki/pages/core/history/ctxm-folder/lock.md   # templates and files lists the take-out reads
  - wiki/pages/core/history/update-and-unapply.md   # the 3-way merge semantics of a restore
  - wiki/pages/development/scripts.md   # scripts/check.sh and the wiki check
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-156 worker
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/unapply-plan.md   # closest model: the 0.6 plan whose single-template path stays equal
- wiki/pages/cli/unapply-command/taking-out.md   # TSK-156's --template path and the interim refusal this replaces; its run/ask_and_write is shared here

[worker, reviewer]
- wiki/pages/core/history/plans/unapply-restore.md   # per-file restore of shared files, held files and the history after

## Goal
`ctxm unapply` with no template or file takes every template out of a project in one plan, with one review, one
`--dry-run` and one `--yes`, as it does for one template in 0.6: every managed file gets its original back with the
owner's edits kept where they merge cleanly (REQ-009 §2.2, §2a.8).

## Acceptance criteria
```gherkin
Scenario: two templates come out together
  Given a project with templates game-code and nix, both writing CLAUDE.md, and the owner's edit in CLAUDE.md
  When the owner runs ctxm unapply --dry-run, then ctxm unapply --yes <id>
  Then every file of both templates gets its original back (or is removed if created), CLAUDE.md is the original
    with the owner's edit kept, and nothing of ctxm is left in the project

Scenario: a clash is reported, not lost
  Given the owner edited lines inside a template's section of CLAUDE.md
  When everything is unapplied
  Then the file is kept and reported as 0.6 reports a held file, and its template stays listed

Scenario: one template is unchanged
  Given a project with one template
  When ctxm unapply runs
  Then the plan and its identifier equal 0.6's

Scenario: the interim refusal is gone
  Given a project with several templates
  When ctxm unapply runs with no template or file
  Then it plans the whole take-out instead of refusing

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md no longer describes the refusal
```

## Constraints
- No library is needed: taking everything out works from `.ctxm/` alone, as in 0.6.
- `--template <name>` and `<file>` keep their behaviour.

## Out of scope
- The own layer (TSK-167 decides how it leaves a project).

## Testing notes
- Core tests with two templates sharing CLAUDE.md; one CLI e2e test of the dry run and the write.

## Release notes
- `ctxm unapply` takes every template out of a project at once.

## Log
- 2026-11-18: written by the Leader from TSK-156's exception (option 1). Runs after TSK-156 merges.
- 2026-11-18: from TSK-156 review (non-blocking 2): taking_out.rs repeats unapply.rs's run/ask_and_write; this task reworks that path, so share it here.
- 2026-11-18: references set by the librarian; flag: cli/unapply-command/ pages exist after TSK-156 merges. Dispatch after TSK-156 merges.
- 2026-11-18: also: rewrap docs/cli.md:76 (~170 columns; TSK-156 review nitpick).
- 2026-11-18: dispatched to worker (wave 7, parallel with the other wave-7 task).
- 2026-11-18: submission b028043a. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — `plan_unapply(Template)` is the 0.6 path whose plan and identifier (`ctxm unapply plan 2`, hashing request kind and name) must stay equal for one template
  Wiki: must-read wiki/pages/cli/unapply-command/taking-out.md — `TakingOut::run/ask_and_write` repeated 0.6's steps; I moved them into a shared trait-driven session
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — a held file (Keep Conflict/Deleted) stays in the history with its templates, so it keeps them listed
  Wiki: read wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/review.md
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/review.md, wiki/pages/cli/unapply-command/taking-out.md
  Wiki: saved ~10 min (unapply-plan.md: knowing `remaining.rs`/`touched_templates` decides which templates leave)
- 2026-11-18: review round 1 PASS (non-blocking: CLI trait `Unapplying` shares the core enum's name; an import out of place; no unit test of the several-templates summary wording; two facts dropped from unapply-plan.md for the word limit). Merged 244aa401; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — `plan_unapply(Template)` hashes request kind and name under `ctxm unapply plan 2`; I checked that `Everything` adds a new kind ("everything") and that the CLI sends `Template` on one template, so 0.6's identifier holds
  Wiki: must-read wiki/pages/cli/unapply-command/taking-out.md — TakingOut repeated run/ask_and_write and exits 2 on conflicts; I checked that the shared `session.rs` keeps `written_status` per kind (TakingOut exit 2, Unapply exit 0) and the registry-before-question order
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — a held file stays in the history with its templates, so they stay listed and registered; I checked `remaining.rs` and `registered.rs::gone` for the multi-template case
  Wiki: read wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/review.md (as diffs)
  Wiki: saved ~5 min (unapply-plan.md: where the identifier and touched templates live)
