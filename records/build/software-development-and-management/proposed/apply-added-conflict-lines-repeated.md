---
id:
title: "The conflict-count and resolve-hint lines are written twice in the CLI"
status: proposed
requirement: REQ-009
release:
milestone:
branch:
depends_on: []
scope: [crates/cli/src/commands/apply/added.rs, crates/cli/src/commands/update.rs, crates/cli/src/commands/update/review.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-154 reviewer
approved_by:
---
## Goal
`crates/cli/src/commands/apply/added.rs` (TSK-154) repeats `conflict_count` and `resolve_hint` of
`crates/cli/src/commands/update/review.rs`: the line naming the conflicted files and the "Edit it/them, then run
`ctxm resolve <file>`" hint. TSK-154 could not share them, as `update/review.rs` is private to `update.rs` and outside
its scope. Two copies of a user-facing sentence drift apart (clean-code rule 17); the apply and the update should
name conflicts with one piece of code, with output unchanged.

## Acceptance criteria
```gherkin
Scenario: one source for the conflict lines
  Given an apply that adds a template and an update, each leaving conflicts
  When their reviews and written summaries are printed
  Then the conflict lines are as today and come from one function
```
