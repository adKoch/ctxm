---
id:
title: "Core: one rule for a commit id, shared by the lock and the draft"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-157]
scope: [crates/core/src/history/validate.rs, crates/core/src/draft/validate.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-157 reviewer
approved_by:
---
## Goal
The rule "a commit id is printable ASCII without spaces, not empty" lives in one place. Today it is written twice:
`check_field` in `crates/core/src/history/validate.rs` (lock source and commit) and `check_commit` in
`crates/core/src/draft/validate.rs` (draft commit, TSK-157, which could not reach the history file within its scope).
Two copies can drift, so a commit the lock accepts could be refused in a draft or the other way round
(clean-code rule 17).

## Acceptance criteria
```gherkin
Scenario: one rule for both
  Given a commit id the lock accepts or refuses
  When the same id is the commit of a draft
  Then the draft accepts or refuses it the same way, by the same check

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Behaviour unchanged: the same ids are accepted and refused, with the same error variants and messages.

## Out of scope
- Any change to what a commit id may contain.

## Testing notes
- The existing lock and draft refusal tests keep passing.

## Release notes
- (internal) none.
