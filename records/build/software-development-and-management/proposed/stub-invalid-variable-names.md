---
id:
title: "Web stub: refuse an invalid variable name in a template save or check, as the server does"
status: done in TSK-096
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-086]
scope: [web/stub/author-checks.ts, web/stub/author-request.ts, wiki/pages/server/template-editor-api.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-086 worker]
approved_by:
---
## Goal
The contract stub answers a template save or check with an invalid variable name (`1st`, `a-b`, `project`, `true`)
as the server does, so tests and the Vite dev server see the server's refusal. Today `saveTemplate`,
`createTemplate` and `checkTemplate` on the stub refuse only a name given twice (`bad-request`) and store any other
name, while the server's core refuses it (`AuthorError::Library(LibraryError::InvalidVariable)`, `422
library-error`, `crates/core/src/library/variables.rs`). The template editor (TSK-086) now refuses such names itself
before a save, so the gap no longer shows there, but the stub's answer still differs from the contract's.

## Acceptance criteria
```gherkin
Scenario: the stub refuses an invalid variable name
  Given the contract stub
  When a template save or check sends a variable named "1st" or "project"
  Then it answers the server's word and status, and nothing is stored
```

## Out of scope
- The web UI's own check of names (TSK-086).

## Release notes
- None (test support).
