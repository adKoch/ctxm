---
id:
title: "CLI: the template commands' porcelain records live outside crates/cli/src/porcelain"
status: done in TSK-092
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-083]
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, crates/cli/src/commands/template/stored.rs, crates/cli/src/commands/template/stored/tests.rs, wiki/pages/cli/porcelain.md, wiki/pages/cli/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-083 worker
approved_by:
---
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
```

## Out of scope
- New records or fields.
