---
id: TSK-097
title: "Fix: the template editor shows a refused variable name escaped"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-097-variable-refusal-shown-escaped
depends_on: [TSK-087]
scope: [web/src/lib/template-editor/variables.ts, web/stub/author-checks.ts, web/tests/template-editor-variables.test.ts, web/tests/client-authoring.test.ts, wiki/pages/web-ui/template-editor/**, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
  - wiki/pages/web-ui/template-editor/checked.md   # the Vitest files and the hostile-name test this task extends
  - wiki/pages/web-ui/screens/wrapping.md   # `Shown`'s `typed` prop and how names wrap
  - wiki/pages/core/library/template-toml.md   # the core names a refused variable escaped
  - wiki/pages/web-ui/description.md   # how the page shows a server-escaped name (`shown`)
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub now refuses names with `problemOf` (TSK-096)
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-086 reviewer
approved_by: within REQ-004 §4 (owner, 2026-11-01: "approved"; hostile names and content shown safely), decided by the Leader 2026-11-02
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/template-editor/sending.md   # closest model: `variables.ts`, the page's refusal `invalid-variable` and what it shows
- wiki/pages/security/README.md   # hostile names shown safely (REQ-002 §3, REQ-004 §4)

## Goal
When the template editor refuses a variable name (`variables.ts` `firstProblem`), its message holds the name as
typed. The core's own refusal names it escaped (wiki/pages/core/library/template-toml.md), and the page shows other
names through `Shown`/`shownOf`. A refused name with bidi or zero-width characters can be invisible or reorder the
line in the ErrorBox. Hostile names must be shown safely (REQ-004 §4, REQ-002 §3).

## Acceptance criteria
```gherkin
Scenario: a hostile refused name is shown escaped
  Given a variable named with a right-to-left override, a zero-width space or a control character
  When the editor refuses it
  Then the field's reason and the refusal name it in the escaped form other names use, and the line reads in order

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- REQ-002 §3 and REQ-004 §4. No change to which names are refused.

## Out of scope
- The name rule itself.

## Testing notes
- Vitest with hostile names.

## Release notes
- None (inside the 0.4 editor).

## Log
- 2026-11-02: triaged by the Leader from TSK-086 review finding 2: a fix within REQ-004 §4. Milestone 2, wave 8 after
  TSK-087 (same files). Librarian references before dispatch.
- 2026-11-02: librarian batch set wiki: and Must read. Wiki pages to update with the fix: template-editor/sending.md (Variables), checked.md.
- 2026-11-02: librarian batch 1409b3c set wiki: and Must read; recheck after TSK-087 merges (librarian flag).
- 2026-11-04: note from the TSK-096 review: the stub now imports `problemOf` from variables.ts, so its refusal text follows that function; splitting the name rule out of `problemOf` (the stub builds a placeholder DraftVariable) fits this task.
- 2026-11-04: librarian recheck 73cfe8d. Scope extended by the Leader (librarian gap): web/stub/author-checks.ts, web/tests/client-authoring.test.ts, wiki/pages/web-ui/checks/stub-and-tests.md (the stub imports `problemOf`). Dispatched to worker (worktree), milestone 2 wave 8, beside TSK-098.
- 2026-11-05: resumed after a session end. Submitted 3c3d5a5 (format, build, lint, test, check-wiki ok; 324 tests). The name is escaped with the page's `typedText` (as `Shown typed`), which unlike the core's `escaped` leaves `"` and `\` as they are.
- Wiki: must-read wiki/pages/web-ui/template-editor/sending.md — a refused variable stops the save with a local ApiError `invalid-variable` shown by ErrorBox, and the stub refuses with the same rule function (TSK-096)
- Wiki: must-read wiki/pages/security/README.md — names from templates must not be able to forge a line in errors (ADR-008); hostile names are shown escaped
- Wiki: also used wiki/pages/web-ui/screens/wrapping.md (`Shown`'s `typed` prop → typedText), wiki/pages/web-ui/template-editor/checked.md, wiki/pages/core/library/template-toml.md (InvalidVariable names it escaped)
- Wiki: updated wiki/pages/web-ui/template-editor/sending.md (nameProblem; refused name shown escaped, and how it differs from the core's `escaped`)
- Wiki: updated wiki/pages/web-ui/template-editor/checked.md (hostile-name tests)
- Wiki: updated wiki/pages/web-ui/template-editor/README.md (variables.ts exports)
- Wiki: updated wiki/pages/web-ui/checks/stub-and-tests.md (the stub's variable refusal: nameProblem + shownOf)
- Wiki: saved ~10 min (wiki/pages/web-ui/screens/wrapping.md pointed straight to the typed-name escaping in visible.ts)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on 3c3d5a5 (non-blocking: a backtick in a refused name closes the quote early; the page's `typedText` and the server's `escaped` read a name slightly differently — both safe, recorded in sending.md).
- Wiki: must-read wiki/pages/web-ui/template-editor/sending.md — a refused variable stops the save with a local `invalid-variable` ApiError shown by ErrorBox, nothing sent; the stub refuses with the same rule function, so changing it changes the stub too
- Wiki: must-read wiki/pages/security/README.md — hostile names (bidi, zero-width, control characters) must be shown escaped so they cannot hide or forge or reorder a line (REQ-004 §4, ADR-008)
- Wiki: also used web/src/lib/visible.ts (comments on `typedText` and `is_hidden`), web/stub/names.ts `shownOf`
- Wiki: read wiki/pages/web-ui/template-editor/checked.md, README.md, wiki/pages/web-ui/checks/stub-and-tests.md (in the diff)
- Wiki: saved ~5 min (sending.md: which function the stub shares with the page)
