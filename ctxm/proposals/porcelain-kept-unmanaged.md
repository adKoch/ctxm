---
id: TSK-nnn
title: "Correction: one test and one wording for a file kept as it is and no longer managed"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-172]
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/draft.rs, crates/cli/src/commands/status.rs, crates/cli/src/commands/unapply/taking_out/review.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-172 worker
approved_by:
---
## Goal
The rule "a file kept as it is that the lock no longer names" and its words "kept as it is; no longer managed" exist
once in the CLI. Today (after TSK-172) the test `change == Keep && !managed` is written twice:
`commands/status.rs::kept_unmanaged` and a private copy in `porcelain/draft.rs`, because `porcelain.rs` (outside
TSK-172's scope) re-exports `porcelain/draft.rs` and the `commands` modules are private to `porcelain`. And
`commands/unapply/taking_out/review.rs` writes the literal `"kept as it is; no longer managed"` itself instead of
`status::KEPT_UNMANAGED`. A change of the rule or the words could reach one place and miss the other.

## Acceptance criteria
```gherkin
Scenario: one test, one wording
  When the code is read
  Then the kept-and-no-longer-managed test and its words exist once, used by draft show, the draft's apply review,
    their porcelain and unapply --template
```

## Constraints
- Behaviour and output unchanged.

## Out of scope
- New wording.
