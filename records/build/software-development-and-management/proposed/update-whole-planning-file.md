---
id:
title: "Core: crates/core/src/update/mod.rs is over the 200-line limit"
status: done in TSK-160
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-160]
scope: [crates/core/src/update/mod.rs, crates/core/src/update/whole.rs, wiki/pages/core/history/plans/update-whole.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-160 worker
approved_by:
---
## Goal
`crates/core/src/update/mod.rs` has about 280 lines since TSK-160 (199 before), over the 200 lines of
`.claude/rules/clean-code.md` rule 11. TSK-160 planned a draft's whole with the own layer through the update's steps
(`plan_drafted`, the own fragments read from the draft) and its scope held no new file under `update/`, so it went
there with an exception comment. The module holds the public entry points (update, add, take out, draft) and the
planning of a whole (render, the own layer's fragments, combine, decide), two reasons to change. Behaviour stays the
same.

## Acceptance criteria
```gherkin
Scenario: the update module stays within the file limit
  Given the core's update module
  When its files' lines are counted
  Then each has at most 200 lines, no exception comment is left for it, and every core test passes unchanged
```

## Out of scope
- What any plan does.

## Release notes
- None (internal clean-up).
