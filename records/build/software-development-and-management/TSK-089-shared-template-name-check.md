---
id: TSK-089
title: "Core: one name check for every template the library stores"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-089-shared-template-name-check
depends_on: [TSK-081]
scope: [crates/core/src/library/copy/mod.rs, crates/core/src/library/author/mod.rs, crates/core/src/library/paths.rs, wiki/pages/core/authoring.md, wiki/pages/core/library/joining.md]
wiki:
  - wiki/pages/testing/library-path-probes.md   # hostile names the shared check must keep refusing
  - wiki/pages/server/api-contract.md   # which operations check names (api::template::check_name stays as is)
  - wiki/pages/core/library/template-toml.md   # name rules of a stored template
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-081 reviewer
  - TSK-081 worker
approved_by: standing approval (corrections)
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/core/authoring.md   # the planner's name refusals (`check_name`), one copy to merge
- wiki/pages/core/library/joining.md   # compose's name check (`check_storable` to `InvalidName`), the other copy

## Goal
`check_name` in `crates/core/src/library/author/mod.rs` (TSK-081) has the same body as the name check in
`crates/core/src/library/copy/mod.rs` (`check_storable` mapped to `LibraryError::InvalidName`). Two copies of one
rule can drift, so a composed and an authored template could someday accept different names (clean-code rule 17).
`copy/mod.rs` was outside TSK-081's scope.

## Acceptance criteria
```gherkin
Scenario: one rule for new template names
  Given a name refused by compose
  When it is given to the authoring planner
  Then it is refused with the same error, from one shared check

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the compose and authoring refusal tests pass unchanged
```

## Constraints
- Behaviour unchanged.

## Out of scope
- Any change to the name rules.

## Testing notes
- The existing compose and authoring refusal tests.

## Release notes
- None.

## Log
- 2026-11-02: triaged by the Leader from proposed/shared-template-name-check.md (TSK-081 review finding 5): a
  correction (behaviour unchanged, one worker session, serves 0.4). Standing approval. Milestone 1, wave 2, beside
  TSK-082 (no shared code). Librarian references before dispatch.
- 2026-11-02: librarian references batch a2bff21: wiki and Must read set; scope extended by the Leader with wiki/pages/core/authoring.md and wiki/pages/core/library/joining.md (librarian gap). Dispatched to worker (worktree), milestone 1 wave 2.
- 2026-11-02: submitted 29458f5 (build, lint, test, check-wiki ok; format no changes).
- Wiki: must-read wiki/pages/core/authoring.md — the planner refuses a bad name as `Library(InvalidName)` through `check_storable`, before the `TemplateExists` / `UnknownTemplate` checks
- Wiki: must-read wiki/pages/core/library/joining.md — both joins check the new name with `check_storable` (canonical form, no `.git` segment in any case) and report `InvalidName`
- Wiki: updated wiki/pages/core/authoring.md, wiki/pages/core/library/joining.md (both now name the shared `check_template_name`)
- Wiki: saved ~5 min (core/library/joining.md)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on 29458f5 (one nitpick: reflow joining.md:38-39 at its next edit).
- Wiki: must-read wiki/pages/core/authoring.md — the planner refuses a bad name as `Library(InvalidName)` before the `TemplateExists` / `UnknownTemplate` checks; the diff keeps that order
- Wiki: must-read wiki/pages/core/library/joining.md — both joins check the new name with `check_storable` mapped to `InvalidName`, while targets keep `check_relative`; confirmed unchanged
- Wiki: also used .claude/rules/clean-code.md (rule 17)
- Wiki: saved ~3 min (core/library/joining.md)
