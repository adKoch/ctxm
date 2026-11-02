---
id: TSK-092
title: "CLI: the template commands' records and code mark built where every other record is"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-092-template-records-in-porcelain
depends_on: [TSK-083]
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, crates/cli/src/commands/template/stored.rs, crates/cli/src/commands/template/stored/tests.rs, crates/cli/src/commands/apply/review.rs, wiki/pages/cli/porcelain.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/cli/README.md   # the `template new`/`add` paragraph (says records are built in `template/stored.rs`): update it when moved
  - wiki/pages/cli/output-and-exit-codes.md   # the porcelain rules (ADR-014) the records follow
  - wiki/pages/testing/e2e.md   # the CLI e2e sandbox for the unchanged tests
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-083 worker
  - TSK-083 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/porcelain.md   # the record grammar: every field goes through `record`; modules and kinds; the page to update
- wiki/pages/cli/apply-review.md   # the review's marks and the `!! CAN RUN CODE` line that apply and template add must share

## Goal
TSK-083's scope held `crates/cli/src/porcelain/**` but not `crates/cli/src/porcelain.rs`, which declares the
porcelain modules and keeps `record` private. So the `added` and `stored` records of `ctxm template add` and
`template new` (and their `mark`) are built in `commands/template/stored.rs` with its own copy of `record`. Every
other record is built in the porcelain module, and the porcelain page says every field goes through its `record`:
two copies of the record grammar can drift. The same file also copies the review's `INDENT` and the
`!! CAN RUN CODE: <reasons>` line from `commands/apply/review.rs` (TSK-083 review), a second copy that could drift
from apply's wording. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: one record grammar
  Given the CLI's porcelain records
  When the code that builds them is read
  Then every record, the template commands' included, is built by the porcelain module's record function, and the
    template commands print the same lines as before

Scenario: one code-mark line
  When the code that prints the CAN RUN CODE line under a file is read
  Then apply and template add use the same one, and both print the same lines as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the existing CLI tests pass unchanged
```

## Constraints
- Behaviour unchanged.

## Out of scope
- New records or fields.

## Testing notes
- The existing CLI unit and e2e tests.

## Release notes
- None (internal).

## Log
- 2026-11-02: triaged by the Leader from proposed/template-records-outside-porcelain.md (TSK-083 worker and
  reviewer): a correction (behaviour unchanged, one worker session, serves 0.4). Standing approval. Milestone 1,
  wave 4, beside TSK-091 (no shared code). Librarian references before dispatch.
- 2026-11-02: librarian batch d73b2df set wiki: and Must read. Dispatched to worker (worktree), milestone 1 wave 4.
