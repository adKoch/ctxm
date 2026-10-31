---
id: TSK-066
title: "Web UI: the Not found screen shows typed names through the one name rule"
status: submitted
requirement: REQ-002
release: 0.2
milestone: 2
branch: task/TSK-066-not-found-typed-names
depends_on: [TSK-064]
scope: [web/src/App.svelte, web/tests/navigation-names.test.ts, wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/addresses.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-064 reviewer
approved_by: standing approval (corrections)
---
## Must read

## Goal
The "Not found" messages show a name the user typed (in a template, fragment, project or file address) the same way
every other screen does since TSK-064, through the one rule for typed names, so a long name there wraps like it does
in Compose or the filter's no-match message (proposed `not-found-typed-names`, TSK-064 reviewer).

## Acceptance criteria
```gherkin
Scenario: the Not found screen shows typed names as every other screen does
  Given an address naming a template, fragment, project or file that does not exist, with a long name
  When the Not found screen shows it
  Then the name is shown through the one rule for typed names, with no sideways scroll at 400 px

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the navigation tests of TSK-054 still pass
```

## Constraints
- The messages' texts and the escaping of hidden characters stay as they are. REQ-002 §3.
- Wiki: look.md is near the word limit: keep additions to a line.

## Out of scope
- Any other screen.

## Testing notes
- The Vite dev server with the stub at 1280 and 400 px: addresses naming a missing template, fragment, project and
  file, with long and hostile names.

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from proposed `not-found-typed-names` (TSK-064 reviewer, round 1 finding 3).
  Correction, behaviour aligned with REQ-002 §3 (no sideways scroll), standing approval. Milestone 2, wave 8, after
  TSK-064. Librarian references before dispatch.
