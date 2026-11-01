---
id:
title: "Web stub: web/stub/library.ts is over the 200-line limit"
status: done in TSK-079
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-078]
scope: [web/stub/library.ts, web/stub/*.ts, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-078 reviewer
approved_by:
---
## Goal
`web/stub/library.ts` has 252 lines (236 before TSK-078), over the 200 lines of `.claude/rules/clean-code.md` rule 11,
with no marked exception. It holds several concerns (the made-up templates, compose, the description save, the name
rules), so each change to the stub's library side touches one large file. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the stub's library side stays within the file limit
  Given the stub's library modules
  When their lines are counted
  Then each has at most 200 lines, and the Vitest suite passes unchanged
```

## Out of scope
- What the stub answers.

## Release notes
- None (internal clean-up).
