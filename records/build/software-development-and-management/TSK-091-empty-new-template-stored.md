---
id: TSK-091
title: "Fix: a new template with nothing in it is stored"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-091-empty-new-template-stored
depends_on: [TSK-083]
scope: [crates/core/src/library/author/**, crates/core/src/library/tests/author*.rs, crates/cli/src/commands/template.rs, tests/e2e/tests/cli_template.rs, tests/e2e/tests/cli_template_refusals.rs, docs/cli.md, wiki/pages/core/authoring.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/cli/README.md   # the `template new` paragraph says an empty new template is refused: change it when the fix lands
  - wiki/pages/core/library/editing-descriptions.md   # the description save the authored store copies; how an unchanged save makes no commit
  - wiki/pages/testing/e2e.md   # the CLI e2e sandbox for the `template new` tests
  - wiki/pages/cli/output-and-exit-codes.md   # the line and exit code `Created template … at commit …` must keep
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-083 worker
approved_by: within REQ-004 (owner, 2026-11-01: "approved"; `ctxm template new <name> [--description …]`), decided by the Leader 2026-11-02
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/authoring.md   # the plan, `manifest_changed` and `changes_nothing()` this task fixes (594 words: trim while editing)
- wiki/pages/core/storing-authored-templates.md   # how the git library treats a plan that changes nothing (writes nothing, returns the tip)

## Goal
`plan_new_template` with no description, no variables and no entries plans the `template.toml` text `""`. Its
`manifest_changed` is `checked.manifest != stored.text` (`author/mod.rs`), and a new template's stored text is also
`""`, so the plan `changes_nothing()`; the git library then writes nothing and returns the tip as if it had stored
it. `AuthorPlan::manifest_changed` documents "always for a new template". A front end that reports the returned
commit says the template was created when it was not. TSK-083 works around it: `ctxm template new <name>` without
`--description` is refused ("an empty template cannot be stored yet"). REQ-004 §3.1 makes the description optional,
so `ctxm template new <name>` alone must create the template.

## Acceptance criteria
```gherkin
Scenario: an empty new template is stored
  Given a library without the template "empty"
  When a new template "empty" with no description, variables or entries is planned and stored
  Then the library has one more commit holding local/templates/empty/template.toml, and ctxm templates lists it

Scenario: the CLI creates it
  When I run ctxm template new empty
  Then it prints Created template empty at commit <c> and exits 0

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and an edit that changes nothing still makes no commit
```

## Constraints
- ADR-019; the core does no IO (ADR-002).

## Out of scope
- Any other authoring behaviour. The API's create (TSK-084).

## Testing notes
- Core unit tests; the CLI e2e tests for `template new`.

## Release notes
- `ctxm template new <name>` works without `--description`.

## Log
- 2026-11-02: triaged by the Leader from proposed/empty-new-template-not-stored.md (TSK-083 worker). A defect against
  REQ-004 §3.1 (the description is optional), so a fix task within the approved requirement, not a correction.
  Milestone 1, wave 4, before the milestone 1 test. Librarian references before dispatch.
- 2026-11-02: librarian batch d73b2df set wiki: and Must read. Dispatched to worker (worktree), milestone 1 wave 4.
- 2026-11-02: submitted b38cdc0 (build, lint, test, check-wiki ok; CLI template e2e 5 + 7).
- Wiki: must-read wiki/pages/core/authoring.md — `changes_nothing()` is `!manifest_changed && writes and removals empty`, and an unchanged request gives the stored text byte for byte, which is why `""` == `""` hid the new template
- Wiki: must-read wiki/pages/core/storing-authored-templates.md — a plan that `changes_nothing()` writes nothing and returns the tip, so fixing the plan alone is enough
- Wiki: updated wiki/pages/core/authoring.md — added a `manifest_changed` bullet (always for New, even empty) and trimmed it from 594 to 569 words
- Wiki: updated wiki/pages/cli/README.md — `new` without a description now stores an empty template.toml (552 words)
- Wiki: read wiki/pages/cli/README.md
- Wiki: saved ~10 min (storing-authored-templates.md)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3 (resumed after a usage limit): PASS on b38cdc0 (one nitpick: authoring.md lost the `claude/CLAUDE.md` example in the trim).
- Wiki: must-read wiki/pages/core/authoring.md — `changes_nothing()` is `!manifest_changed && writes and removals empty`; an unchanged edit gives the stored text byte for byte
- Wiki: must-read wiki/pages/core/storing-authored-templates.md — a plan that `changes_nothing()` writes nothing and returns the tip (line 12), so a `New` plan that is never "nothing" gets committed
- Wiki: read wiki/pages/cli/README.md
- Wiki: saved ~5 min (storing-authored-templates.md)
