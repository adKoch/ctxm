---
id: TSK-086
title: "Web UI: variables and their defaults in the template editor"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-086-editor-variables
depends_on: [TSK-085]
scope: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/tests/template-editor*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**, wiki/pages/server/template-editor-api.md]
wiki:
  - wiki/pages/web-ui/description.md   # the description editor the content field reuses (Save, refusals)
  - wiki/pages/web-ui/compose.md   # variable clashes between sources, shown in a review
  - wiki/pages/core/library/flattening.md   # variable precedence (ADR-007) in a flattened template
  - wiki/pages/web-ui/screens/wrapping.md   # long names at 400 px
  - wiki/pages/web-ui/screens/shortcuts.md   # keys never fire while typing
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom tests
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome on a packaged ctxm serve
  - wiki/pages/development/web-gotchas.md   # Svelte and Biome traps
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-11-02: submitted d668d39 (build, lint, test, check-wiki ok; Vitest 311; Chrome on the stub at 400 px, light and dark, keyboard only). Scope extended by the Leader: wiki/pages/server/template-editor-api.md (one link to the split page). The worker split wiki/pages/web-ui/template-editor.md into the folder web-ui/template-editor/; TSK-087's Must read must follow (librarian).
- Wiki: must-read wiki/pages/web-ui/template-editor.md — the form owns the draft through `bind:draft`, and requestOf sent variables "as read", which this task replaces with editable rows.
- Wiki: must-read wiki/pages/server/template-editor-api.md — variables go as a list, and a name given twice is `bad-request` (the server's `defaults` in api/author/request.rs).
- Wiki: must-read wiki/pages/core/library/template-toml.md — the variable name rule `[A-Za-z_][A-Za-z0-9_]*`, not `project` or a Jinja literal.
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the editor's place and Card layout; names wrap anywhere and nothing scrolls sideways at 400 px.
- Wiki: also used wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md (m1-lib.mjs driver, CONTRAST, Emulation)
- Wiki: updated wiki/pages/web-ui/template-editor.md → created folder wiki/pages/web-ui/template-editor/ (README.md, sending.md, checked.md); updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/screens/screens-0-2.md, wiki/pages/server/template-editor-api.md (links)
- Wiki: missing — Biome's `noGlobalAssign` fires on `{@const name = …}` in Svelte (`name` is a browser global); and over the DevTools protocol, Enter on a button clicks it only when keyDown carries `text: "\r"`. I recorded both in template-editor/checked.md; they may belong in development/web-gotchas.md and checks/browser-drivers.md.
- Wiki: saved ~15 min (web-ui/checks/browser-drivers.md: the ready-made m1-lib.mjs driver for 400 px, dark mode and contrast) | cost ~10 min (whether the stub or server refuses invalid variable names: not documented on template-editor-api.md)
- Proposed: records/build/software-development-and-management/proposed/stub-invalid-variable-names.md
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on d668d39 (non-blocking: a new empty row shows its refusal at once and the background check adds a refused note; the client's variable refusal shows the raw name, not escaped; TSK-087's Must read points at the moved page).
- Wiki: must-read wiki/pages/web-ui/template-editor.md — `requestOf` sent variables "as read" (TSK-086 edits them), and the form owns the draft through `bind:draft`; I checked that VariablesCard follows the same `bind:` ownership.
- Wiki: must-read wiki/pages/server/template-editor-api.md — variables go as a list and a name given twice is `bad-request`; I checked that the wiki's statements about server and stub answers match web/stub/author-request.ts (only names given twice are refused there).
- Wiki: must-read wiki/pages/core/library/template-toml.md — names are `[A-Za-z_][A-Za-z0-9_]*`, not `project` or a Jinja literal, and `InvalidVariable` names the variable escaped; I compared the client's copy against crates/core/src/library/variables.rs.
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — names wrap anywhere and nothing scrolls sideways at 400 px; the card's flex-wrap rows with `min-width: 0` fields fit this.
- Wiki: also used wiki/guidelines.md (split rule, folder limit, finished tasks' `wiki:` paths), .claude/rules/clean-code.md, records/build/software-development-and-management/proposed/README.md
- Wiki: saved ~5 min (wiki/guidelines.md: the split-to-folder rule settled whether the page move was right)
- Proposed: records/build/software-development-and-management/proposed/stub-invalid-variable-names.md (filed by the worker; I checked it: the template format is right, and the gap is real in web/stub/author-request.ts)
