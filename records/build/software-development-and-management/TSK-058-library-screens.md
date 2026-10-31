---
id: TSK-058
title: "Web UI: library screens in the new look"
status: working
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-058-library-screens
depends_on: [TSK-057]
scope: [web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/src/views/FragmentScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/browse.test.ts, web/tests/compose.test.ts, web/tests/library*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/contract.md   # text and CSP rules for the contract
  - wiki/pages/web-ui/screens/operations.md   # the API calls kept unchanged
  - wiki/pages/web-ui/checks/browser-check.md   # light, dark and narrow checks in a browser
  - wiki/pages/core/library/templates.md   # what a template, its entries and variables are
  - wiki/pages/server/api-contract.md   # the library calls kept unchanged
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/structure.md   # library-side screens and conventions
- wiki/pages/web-ui/screens/look.md   # Card, Badge, PageHeader, Button and the tokens to use
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub's hostile template names and fragment content

- New wiki content goes in: wiki/pages/web-ui/screens/screens-0-2.md, section "Library" (shared with TSK-059, which writes "Projects"; whoever merges second keeps both sections).

## Goal
The library side (library, template, preview, fragment, compose) uses the look of TSK-055 inside the frame of
TSK-057, so it is pleasant to read and its actions are easy to find (REQ-002 §2.2).

## Acceptance criteria
```gherkin
Scenario: the library as cards
  Given a library with templates, some with descriptions
  When I open Library
  Then each template shows as a card with its name and description, and opening it is one click

Scenario: a template's entries are easy to read
  Given a template with linked templates, merge types, rendered entries and variables
  When I open it
  Then targets, merge types, sources and variables are laid out in the new look, and preview and compose are clear actions

Scenario: compose keeps its behaviour
  Given compose with a name, sources and a refusal from the server
  When I compose
  Then it behaves as in 0.1 and the refusal shows in the new look's error style

Scenario: hostile names and content
  Given the stub's hostile template names and fragment content
  When they show on these screens
  Then they are escaped and marked as in 0.1
```

## Constraints
- REQ-002 §3. Behaviour of 0.1 unchanged: same API calls, same writes.

## Out of scope
- The project side (TSK-059); the filter (TSK-060).

## Testing notes
- Vitest on the stub; the Vite dev server in light and dark and at 400 px.

## Release notes
- The library screens in the new look.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 3, in parallel with TSK-059.
- 2026-10-31: librarian recheck and web-ui restructure 7bd658a updated `wiki:` and Must read and named where new content goes.
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 3.
