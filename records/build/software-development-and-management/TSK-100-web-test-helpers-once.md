---
id: TSK-100
title: "Web tests: key-press, name-typing and leave-question helpers written once"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-100-web-test-helpers-once
depends_on: [TSK-098]
scope: [web/tests/helpers.ts, web/tests/unsaved*.test.ts, web/tests/shortcuts.test.ts, web/tests/compose*.test.ts, wiki/pages/web-ui/checks/ui-testing.md]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the tests' shared setup
  - wiki/pages/web-ui/screens/shortcuts.md   # what shortcuts.test.ts checks with key presses
  - wiki/pages/web-ui/compose.md   # what the compose tests check when typing a name
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-098 worker
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer]
- wiki/pages/web-ui/checks/ui-testing.md   # in scope: says how a key press is sent and names the helper copies; update it to point at `helpers.ts`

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

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- Behaviour unchanged; no test checks less than before.

## Out of scope
- What any test checks.

## Testing notes
- The Vitest suite; `scripts/check.sh`.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-05: triaged by the Leader from proposed/web-test-key-and-name-helpers.md (TSK-098 worker): a correction
  (behaviour unchanged, one worker session, serves 0.4). Standing approval. Beside TSK-099 (no shared files). Librarian
  references before dispatch.
- 2026-11-05: librarian batch 1f98ae8 set wiki: and Must read. Dispatched to worker (worktree), milestone 2 wave 9.
