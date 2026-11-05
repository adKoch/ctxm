---
id:
title: "Web tests: the same key-press, name-typing and leave-question helpers in several test files"
status: done in TSK-100
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-098]
scope: [web/tests/helpers.ts, web/tests/unsaved*.test.ts, web/tests/shortcuts.test.ts, web/tests/compose*.test.ts]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-098 worker
approved_by:
---
## Goal
Several web test files each define their own copy of the same small helpers: a `keydown` press
(`shortcuts.test.ts`, `unsaved.test.ts`, `unsaved-keys.test.ts`), typing into the `name` field (`unsaved.test.ts`,
`unsaved-unchanged.test.ts`, `unsaved-keys.test.ts`, `compose.test.ts`, `compose-order.test.ts`,
`compose-description.test.ts`) and finding the leave question (all three `unsaved*.test.ts`). TSK-098 split
`unsaved.test.ts` for the 200-line limit and could not move them to `tests/helpers.ts`, outside its scope. Clean-code
rule 17 (don't repeat logic): a change to how a key or a name is entered must be made in each copy. Behaviour stays
the same.

## Acceptance criteria
```gherkin
Scenario: one copy of each test helper
  When the web test files are read
  Then pressing a key, typing a name and finding the leave question are each defined once, and the Vitest suite passes
```

## Out of scope
- What any test checks.

## Release notes
- None (internal clean-up).
