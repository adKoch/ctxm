---
id:
title: "Server: the template name check is written twice"
status: done in TSK-079
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-078]
scope: [crates/server/src/api/description.rs, crates/server/src/api/template.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-078 worker
approved_by:
---
## Goal
`crates/server/src/api/description.rs` has a private `check_name` (`check_storable` mapped to `invalid-name`). Since
TSK-078 the same function also exists as `template::check_name`, which `getTemplate` and `previewTemplate` use.
With two copies, the rule for a malformed template name can drift between the save and the reads. Behaviour stays
the same: one check serves all three.

## Acceptance criteria
```gherkin
Scenario: one name check for every template operation that takes a name in the query or the body
  Given the server's template operations
  When a name is checked
  Then one function does it, and every refusal stays 400 invalid-name as before
```
