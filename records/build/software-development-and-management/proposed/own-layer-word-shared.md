---
id:
title: "CLI: one place for the words of the project's own layer"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-170]
scope: [crates/cli/src/commands/draft/printed.rs, crates/cli/src/commands/draft/lines.rs, crates/cli/src/commands/status.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-170 worker
approved_by:
---
## Goal
The own layer's name for people, "the project's own" (REQ-009 §2a.7), is held twice: `ctxm draft`'s
`printed::OWN` (TSK-161) and `commands/status.rs`'s `OWN` with `writer_named` (TSK-170, used by `status` and the
apply reviews). `draft` was outside TSK-170's scope, so it was not changed (clean-code rule 17). If the wording ever
changes in one place only, `draft show` and `status`/`apply` would name the same layer differently.

## Acceptance criteria
```gherkin
Scenario: one name
  When scripts/check.sh runs
  Then every check passes, and the CLI holds the people's word for the own layer in one place that draft, status
    and apply all use
```

## Constraints
- Behaviour unchanged.
