---
id: TSK-085
title: "Web UI: the template editor — New template and Edit"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-085-template-editor
depends_on: [TSK-084]
scope: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/src/lib/routes.ts, web/src/lib/routes-history.ts, web/src/App.svelte, web/src/lib/shell/**, web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/tests/template-editor*.test.ts, web/tests/navigation*.test.ts, web/tests/shell*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read

## Goal
In the web UI I can create a template from scratch and edit a local one. I add, change or remove its files, each
with a target, a merge type, `render`, and content written in an editor with Markdown Preview for `.md`. Files that
can run code are marked before I save, and the save is one library commit (REQ-004 §2.1–2.3, §5; ADR-019).

## Acceptance criteria
```gherkin
Scenario: create a template from scratch
  Given the Library
  When I choose New template, give a name and a description, add two files with targets, merge types and content, and Save
  Then the template is stored as one commit, opens on its screen, and Compose and ctxm apply can use it

Scenario: edit a local template
  Given a local template (hand-made, composed or made here)
  When I choose Edit, change one file's content and target, add one, remove one, and Save
  Then one commit stores exactly that, and the template screen shows it

Scenario: code is marked before saving
  Given a file whose target can run code
  When I set that target
  Then the editor marks it can run code with the reason, before I save

Scenario: refusals keep my work
  Given the library changed since I opened the editor, or a bad name, target or merge type
  When I Save
  Then the refusal is shown with its reason and everything I typed is kept

Scenario: narrow, dark, keyboard, hostile
  Given 400 px, light and dark, keyboard only, and hostile names and content
  When I create and edit a template
  Then everything is reachable and readable, shortcuts never fire while typing, nothing hostile is live, and scripts/check.sh passes
```

## Constraints
- REQ-002 §3, REQ-003 §3, ADR-018 (the Markdown renderer only). Reuse the existing editor, Markdown view and code
  marks. No new runtime dependency without an ADR-012 weighing.

## Out of scope
- Variables (TSK-086). The unsaved-changes warning (TSK-087). Deleting a template.

## Testing notes
- Vitest on the stub; Chrome on a packaged `ctxm serve` at 1280 and 400 px, light and dark, keyboard only.

## Release notes
- New: create and edit templates in the web UI (New template, Edit).

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
