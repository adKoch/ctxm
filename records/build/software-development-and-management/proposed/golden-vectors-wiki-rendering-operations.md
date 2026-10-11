---
id: TSK-xxx
title: Document the rendering vector operations in the golden vectors wiki page
status: proposed
requirement: REQ-001
release: 0.1
milestone: 2
branch:
depends_on: [TSK-011]
scope: [wiki/pages/development/golden-vectors.md, crates/core/src/library/mod.rs, crates/core/src/lib.rs (module doc comment)]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-011 worker
approved_by:
---
## Goal
`wiki/pages/development/golden-vectors.md` lists the operations of `operations.rs` and the case folders but does not
yet name `render-opted-in` and `render-not-opted-in` (inputs `fragment`, optional `variables` and `project-values`
as `name=value` lines; folder `tests/vectors/rendering/`). Also the doc comments of `crates/core/src/lib.rs` and
`crates/core/src/library/mod.rs` still say rendering is a later task.

## Acceptance criteria
```gherkin
Scenario: the pages match the code
  Given rendering exists in crates/core/src/rendering
  When a reader opens the golden vectors page and the crate docs
  Then they name the rendering operations and no longer call rendering future work
```
