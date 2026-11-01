---
id: TSK-081
title: "Core: plan a template written from scratch"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-081-author-plan-core
depends_on: []
scope: [crates/core/src/library/author/**, crates/core/src/library/mod.rs, crates/core/src/library/writer.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/memory_store.rs, crates/core/src/library/tests/author*.rs, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/editing-descriptions.md   # the refusals and the read-at commit of the description save
  - wiki/pages/core/library/following-and-copying.md   # fragments a composed template owns; who else uses them
  - wiki/pages/core/library/templates.md   # merge types, entries, targets
  - wiki/pages/testing/library-path-probes.md   # hostile names and targets to try
  - wiki/pages/architecture/ports-and-adapters.md   # a new port method and its adapter
  - wiki/pages/development/rust-workspace.md   # crate layout, running one crate's tests
  - wiki/pages/core/library/README.md   # the area's overview
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model: the LibraryWriter port, store_copy, what a write plan holds
- wiki/pages/core/library/template-toml.md   # the template.toml the plan must produce and read back
- wiki/pages/core/history/plans/apply-plan.md   # the code marks (risks) this plan must carry as apply does

## Goal
The core can turn a template written from scratch, or an edit of a local template, into a checked plan: its name,
description, variables, and entries with each entry's target, merge type, `render` and fragment content. A
library writer can store that plan as one change. Each file that can run code is marked, so every front end can show
the mark before saving (REQ-004; ADR-019 §1–4).

## Acceptance criteria
```gherkin
Scenario: a new template is planned
  Given a name, a description, variables and two entries with content, targets and merge types
  When I plan a new template
  Then the plan holds a template.toml and the fragment files under local/fragments/<name>/, and reading the planned template.toml gives back what I gave

Scenario: an edit of a local template is planned
  Given a local template made by hand, by compose or by this planner
  When I plan an edit that changes one entry, adds one and drops one
  Then the plan changes only those, keeps the files of hand-made templates where they are, and lists for removal only own fragments no other template uses

Scenario: bad input is refused with a reason
  Given a taken or malformed name, a target inside .git or outside the project, an unknown merge type, two entries with the same target and fragment, or an invalid variable name
  When I plan
  Then nothing is planned and the refusal names the problem

Scenario: files that can run code are marked
  Given entries whose targets are hooks or settings, .mcp.json, an executable file, .envrc or a script
  When I plan
  Then each such entry carries a can-run-code mark with its reason, as apply marks it (ADR-008)

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and compose, flatten and the description save behave as before
```

## Constraints
- The core does no IO (ADR-002). ADR-003, ADR-015 (targets) and ADR-019 apply. The port method is added to
  `LibraryWriter`; the git adapter implements it in TSK-082 (until then it may answer "not supported", if the
  workspace must build).

## Out of scope
- The git write (TSK-082), the CLI (TSK-083), the API and the screens.

## Testing notes
- Core unit tests on the in-memory store; hostile names, targets and content.

## Release notes
- None (internal; the feature is visible with TSK-083 and TSK-085).

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-01: dispatched to worker (worktree), milestone 1 wave 1.
