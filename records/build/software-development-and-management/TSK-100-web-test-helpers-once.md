---
id: TSK-100
title: "Web tests: key-press, name-typing and leave-question helpers written once"
status: completed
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
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-11-05: submitted d57ac26 (build, format, lint, test, check-wiki ok; Vitest 35 files, 331 tests).
- Wiki: must-read wiki/pages/web-ui/checks/ui-testing.md — a key press is a `keydown` sent at `document.activeElement` (bubbling, cancelable), because with a modal dialog shown the focus is in it. That is why the shared `press` sends at the focus when no target is given.
- Wiki: updated wiki/pages/web-ui/checks/ui-testing.md — names `press`, `typeName` and `leaveQuestion` in `helpers.ts` and says test files keep no copy of them
- Wiki: read wiki/pages/web-ui/screens/shortcuts.md, wiki/pages/web-ui/compose.md — nothing in them became untrue (they don't name the moved helpers); no edit needed
- Wiki: missing — docs/scripts.md or the web-ui pages could say that a fresh worktree has no web/node_modules and that scripts/build.sh must run before scripts/test.sh, or the server_ui e2e tests fail (cost ~3 min)
- Wiki: saved ~5 min (ui-testing.md: the focus-target rule settled the shared default)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on d57ac26 (non-blocking: one `press("Escape", …)` spells out the default; template-editor tests keep their own label-based `type` helper, which is not a copy).
- Wiki: must-read wiki/pages/web-ui/checks/ui-testing.md — a key press is a `keydown` at `document.activeElement` (bubbling, cancelable), because with a modal dialog shown the focus is in it. I used this to confirm that the shared default target is right and that unsaved-keys.test.ts behaves as before.
- Wiki: read wiki/guidelines.md (page front matter, word limit, rule lines), .claude/rules/clean-code.md (rule 17)
- Wiki: saved ~3 min (ui-testing.md: the focus-target rule settled the default-target question at once)
