---
id:
title: "Core: one name check for every template the library stores"
status: done in TSK-089
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: []
scope: [crates/core/src/library/copy/mod.rs, crates/core/src/library/author/mod.rs, crates/core/src/library/paths.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-081 reviewer, TSK-081 worker
approved_by:
---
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
```

## Constraints
- Behaviour unchanged.

## Out of scope
- Any change to the name rules.

## Testing notes
- The existing compose and authoring refusal tests.

## Release notes
- None.
