---
id: TSK-086
title: "Web UI: variables and their defaults in the template editor"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-086-editor-variables
depends_on: [TSK-085]
scope: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/tests/template-editor*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/description.md   # the description editor the content field reuses (Save, refusals)
  - wiki/pages/web-ui/compose.md   # variable clashes between sources, shown in a review
  - wiki/pages/core/library/flattening.md   # variable precedence (ADR-007) in a flattened template
  - wiki/pages/web-ui/screens/wrapping.md   # long names at 400 px
  - wiki/pages/web-ui/screens/shortcuts.md   # keys never fire while typing
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom tests
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome on a packaged ctxm serve
  - wiki/pages/development/web-gotchas.md   # Svelte and Biome traps
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/template-editor.md   # closest model: the editor this task extends (draft, variables as read, check, save, test lookups)
- wiki/pages/server/template-editor-api.md   # the variables in a save and check: list form, a name twice is bad-request, invalid names refused
- wiki/pages/core/library/template-toml.md   # the variables of a template.toml, their defaults and names
- wiki/pages/web-ui/screens/screens-0-2.md   # where the editor's screens sit

## Goal
In the template editor I can add, change and remove a template's variables and their default values, which a
file with `render` fills in, and they are saved with the template (REQ-004 §3.2).

## Acceptance criteria
```gherkin
Scenario: set variables
  Given the template editor
  When I add a variable with a default, change another's default and remove a third, and Save
  Then the template's variables are exactly those, and applying it fills them in rendered files

Scenario: invalid variables are refused
  Given an invalid or duplicate variable name
  When I Save
  Then the editor shows the reason and keeps what I typed, and nothing is written

Scenario: narrow, dark, keyboard
  Given 400 px, light and dark, keyboard only
  When I edit variables
  Then everything is reachable and readable, and scripts/check.sh passes
```

## Constraints
- ADR-007 (variable precedence) unchanged. REQ-002 §3.

## Out of scope
- The unsaved-changes warning (TSK-087).

## Testing notes
- Vitest on the stub; Chrome on a packaged `ctxm serve`; `ctxm apply` of the saved template.

## Release notes
- The template editor sets variables and their defaults.

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: librarian recheck after TSK-085 merged: Must read now leads with wiki/pages/web-ui/template-editor.md; description.md moved to `wiki:`. Scope covers the editor's files.
- 2026-11-02: librarian recheck 0f9fed5 (template-editor.md first). Dispatched to worker (worktree), milestone 2 wave 6.
