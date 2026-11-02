---
id:
title: "Web tests: web/tests/client.test.ts is over the 200-line limit"
status: done in TSK-095
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-093]
scope: [web/tests/client.test.ts, web/tests/*.test.ts, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-093 worker
approved_by:
---
## Goal
`web/tests/client.test.ts` has 229 lines since TSK-093 (197 before), over the 200 lines of
`.claude/rules/clean-code.md` rule 11; TSK-093's scope held only this test file, so its test of `checkTemplate` went
there with an exception comment. The file mixes the client's own rules (token, origin, errors), the library writes
on the stub and the template editor on the stub, so each new operation grows one large file. Behaviour stays the
same.

## Acceptance criteria
```gherkin
Scenario: the client's tests stay within the file limit
  Given the Vitest files that test the API client
  When their lines are counted
  Then each has at most 200 lines, no exception comment is left for it, and the Vitest suite passes with the same
    tests
```

## Out of scope
- What the client or the stub does.

## Release notes
- None (internal clean-up).
