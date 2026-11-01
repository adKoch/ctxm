---
id: TSK-079
title: "Corrections: the server's template-name check written once; the stub's library file split"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-079-name-check-once-stub-split
depends_on: [TSK-078]
scope: [crates/server/src/api/description.rs, crates/server/src/api/template.rs, web/stub/library.ts, web/stub/*.ts, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/server/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-078 worker
  - TSK-078 reviewer
approved_by: standing approval (corrections)
---
## Must read

## Goal
The server checks a template name in one place for every template operation, so a later change to the rule cannot
miss a copy (proposed `server-template-name-check-twice`); and `web/stub/library.ts` is back under the 200-line
limit, split into files that each do one job (proposed `stub-library-file-size`).

## Acceptance criteria
```gherkin
Scenario: one name check
  Given the server's template operations
  When I look for where a template name is checked
  Then there is one function for it, and every operation answers as before

Scenario: the stub's files are within the limits
  Given web/stub/
  When I count each file's lines
  Then none is over 200, and the stub serves the same answers as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including check-api and the Vitest tests on the stub
```

## Constraints
- Behaviour unchanged: the same answers, refusals and refusal order on the server and the stub.

## Out of scope
- Any new check or answer.

## Testing notes
- The contract tests, the e2e server tests and the Vitest tests on the stub.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-01: written by the Leader from proposed `server-template-name-check-twice` (TSK-078 worker) and
  `stub-library-file-size` (TSK-078 reviewer). Correction, standing approval. Milestone 2, wave 5. Librarian
  references before dispatch.
