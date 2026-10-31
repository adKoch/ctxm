---
id: TSK-066
title: "Web UI: the Not found screen shows typed names through the one name rule"
status: completed
requirement: REQ-002
release: 0.2
milestone: 2
branch: task/TSK-066-not-found-typed-names
depends_on: [TSK-064]
scope: [web/src/App.svelte, web/tests/navigation-names.test.ts, wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/addresses.md]
wiki:
  - wiki/pages/web-ui/screens/shell.md   # the "Not found" crumb and the section trail while a lookup fails
  - wiki/pages/web-ui/screens/shortcuts.md   # NoMatch.svelte, the model of a typed text through Shown (TSK-064)
  - wiki/pages/web-ui/checks/browser-check.md   # checking at 1280 and 400 px in Chrome
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest conventions for the navigation tests
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-064 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/look.md   # "Where a name wraps": the one rule and `Shown`'s `typed` prop (TSK-064), the model
- wiki/pages/web-ui/screens/addresses.md   # the `Missing` the shell shows as "Not found", its name through `typedText`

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
- 2026-10-31: librarian batch 82cb258 set `wiki:` and Must read (no flags, no gaps). Dispatched to worker (worktree), milestone 2 wave 8.
- 2026-10-31: submission db605a7 (Not found names through `<Shown typed wrap="anywhere" />`; new navigation test;
  checks pass; no browser check at 400 px; look.md unchanged, it would exceed 600 words). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — a name the user typed goes through `Shown`'s `typed` prop with the same `wrap` (TSK-064)
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — the shell shows a `Missing` as "Not found", with its name through `typedText`
  Wiki: also used web/src/lib/shell/NoMatch.svelte (model of `Shown typed wrap="anywhere"`)
  Wiki: updated wiki/pages/web-ui/screens/addresses.md (Not found names now go through `Shown`'s `typed`, `wrap="anywhere"`)
  Wiki: saved ~5 min (look.md "Where a name wraps")
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on db605a7, no findings. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "A name the user typed: `Shown`'s `typed` prop (TSK-064), same `wrap`" (line 37); the change applies exactly this
  Wiki: must-read wiki/pages/web-ui/screens/addresses.md — `screenOf` returns a `Missing` the shell shows as "Not found"; the edited line now names `Shown`'s `typed` with `wrap="anywhere"`
  Wiki: also used web/src/lib/Shown.svelte header comment (the wrap modes and the `typed` branch), web/src/lib/shell/NoMatch.svelte (the model)
  Wiki: saved ~5 min (look.md "Where a name wraps")
- 2026-10-31: merged into main.
