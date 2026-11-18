---
id:
title: "CLI: porcelain::up_to_date takes conflicted paths that no product code passes any more"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-156]
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/tests.rs, crates/cli/src/commands/update.rs, wiki/pages/cli/porcelain.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-156 reviewer, TSK-156 worker
approved_by:
---
## Goal
Since TSK-156, `ctxm update` prints one `up-to-date` record per template of the project and then the `conflict`
records. `commands/update.rs` (`up_to_date_records`) calls `porcelain::up_to_date(template, std::iter::empty())` and
adds the `conflict` records itself. So the `conflicted` parameter of `porcelain::up_to_date` (`crates/cli/src/porcelain.rs`,
outside TSK-156's scope) is dead in product code, and only `porcelain/tests.rs` uses it. Its doc comment says the
function also prints the conflicts, which misleads the next reader.

Behaviour stays the same: the porcelain output of `ctxm update` does not change.

## Acceptance criteria
```gherkin
Scenario: one up-to-date record per call
  When ctxm update --porcelain finds nothing new on a project with conflicted files
  Then the output is unchanged, the porcelain function for up-to-date gives only its own record, and scripts/check.sh passes
```

## Out of scope
- Any change to record kinds or fields (ADR-014).

## Release notes
- None (internal clean-up).
