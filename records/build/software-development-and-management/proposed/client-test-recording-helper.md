---
id:
title: "Web tests: the recording API client helper is written twice"
status: done in TSK-096
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-095]
scope: [web/tests/helpers.ts, web/tests/client.test.ts, web/tests/client-authoring.test.ts]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-095 worker
approved_by:
---
## Goal
Since TSK-095 split the client tests, `web/tests/client.test.ts` and `web/tests/client-authoring.test.ts` each hold
the same `recordingClient` (an `ApiClient` on the stub that records every request), against clean-code rule 17;
`web/tests/helpers.ts`, where shared test setup lives, was outside TSK-095's scope, so the second copy carries an
exception comment. A change to how the client is wired for tests would have to be made twice. Behaviour stays the
same.

## Acceptance criteria
```gherkin
Scenario: one recording client for the client tests
  When the web test files are read
  Then the recording API client is defined once, no exception comment is left for it, and the Vitest suite passes
    with the same tests
```

## Out of scope
- What the client or the stub does.

## Release notes
- None (internal clean-up).
