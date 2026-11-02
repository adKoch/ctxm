---
id:
title: "Core: the author module's doc comment names a wiki page that moved"
status: done in TSK-095
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: []
scope: [crates/core/src/library/author/mod.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - librarian (0.4 milestone 1 maintenance batch)
approved_by:
---
## Goal
The module comment of `crates/core/src/library/author/mod.rs` says the page is `wiki/pages/core/authoring.md`. The page
now lives at `wiki/pages/core/library/writes/authoring.md` (the library folder was regrouped so the three writes sit
together). The comment must name the page that exists.

## Acceptance criteria
```gherkin
Scenario: the comment names an existing page
  When the module comment's wiki path is looked up
  Then the file exists
```
## Constraints
- Comment only; behaviour unchanged.
## Out of scope
- Any other change to the module.
## Testing notes
- `scripts/check.sh`.
## Release notes
- None (internal).
## Log
