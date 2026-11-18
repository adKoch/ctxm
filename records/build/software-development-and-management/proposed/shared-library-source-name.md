---
id:
title: "CLI: one name for the library section templates are taken from"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-161]
scope: [crates/cli/src/commands/apply.rs, crates/cli/src/commands/draft.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-161 worker, TSK-161 reviewer
approved_by:
---
## Goal
`ctxm apply` and `ctxm draft` each hold their own `SOURCE = "local"` (the library section a template is taken from,
ADR-005): `apply.rs`'s is private, so TSK-161 repeated it (clean-code rule 17). If the section a command uses ever
changes, one of the two could be missed and a draft would be planned from another section than an apply.

## Acceptance criteria
```gherkin
Scenario: one name
  When scripts/check.sh runs
  Then every check passes, and the CLI names the library section in one place that apply and draft both use
```

## Constraints
- Behaviour unchanged.
