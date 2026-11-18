---
id:
title: "Core: the UpdateError to ApplyError mapping is written three times"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-160]
scope: [crates/core/src/apply/mod.rs, crates/core/src/unapply/template.rs, crates/core/src/update/mod.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-160 reviewer
  - TSK-160 worker
approved_by:
---
## Goal
TSK-160 added `update::planning_failure`, which turns an `UpdateError` from a plan that looks up no applied template
into its `ApplyError` (the `NotApplied` arm is `unreachable!`). The same mapping is still written by hand in
`apply/mod.rs` (`added_error`) and in `unapply/template.rs` (`planning_error`, wrapped in `UnapplyError::Plan`).
`.claude/rules/clean-code.md` rule 17 says not to repeat logic, so one shared copy should serve all three callers.
Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: one mapping
  Given the core's apply, unapply and draft preview
  When a plan that looks up no applied template fails
  Then each turns the failure into its error through the one shared mapping, and every core test passes unchanged
```

## Out of scope
- What any plan does or which errors it reports.

## Release notes
- None (internal clean-up).
