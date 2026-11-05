---
id: TSK-085
title: "Web UI: the template editor — New template and Edit"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-085-template-editor
depends_on: [TSK-084, TSK-093]
scope: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/src/lib/navigation.ts, web/src/lib/routes.ts, web/src/lib/routes-history.ts, web/src/App.svelte, web/src/lib/shell/**, web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/tests/template-editor*.test.ts, web/tests/navigation*.test.ts, web/tests/shell*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**, wiki/pages/server/template-editor-api.md]
wiki:
  - wiki/pages/web-ui/screens/structure.md   # layout of web/, routes, one screen per file
  - wiki/pages/core/library/writes/authoring.md   # what a plan refuses and how marks are decided, if the answer needs explaining
  - wiki/pages/web-ui/compose.md   # the draft that outlasts Write / Preview; code marks in a review
  - wiki/pages/web-ui/screens/addresses.md   # a new screen's address and routes-history
  - wiki/pages/web-ui/screens/shortcuts.md   # keys never fire while typing
  - wiki/pages/web-ui/screens/shell.md   # sidebar and breadcrumb for a new screen
  - wiki/pages/web-ui/screens/look.md   # building blocks, light and dark
  - wiki/pages/web-ui/screens/wrapping.md   # long names and text at 400 px
  - wiki/pages/web-ui/editor/line-endings.md   # an editable CodeMirror keeps the text's line endings
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom and CodeMirror tests
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub the tests talk to
  - wiki/pages/web-ui/contract.md   # text kinds, token, CSP
  - wiki/pages/development/web-gotchas.md   # Svelte and Biome traps
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/server/template-editor-api.md   # the operations the editor calls: read, check without saving, create, save; refusal words, marks, staleness
- wiki/pages/web-ui/description.md   # the Edit / Save pattern with an editable CodeMirror and refusals that keep the text
- wiki/pages/web-ui/markdown.md   # the Preview of a .md file and its safety limits (ADR-018)

### [worker, reviewer]
- wiki/pages/web-ui/screens/screens-0-2.md   # closest model: the library screens (Template, Fragment, Compose) the editor joins

### [tester]
- wiki/pages/web-ui/checks/browser-check.md   # checking the page in headless Chrome against a packaged ctxm serve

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
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: depends on TSK-093 too (owner: marks before saving come from an API check of the draft).
- 2026-11-02: librarian batch 786b1fb rechecked references (template-editor-api.md first). Dispatched to worker (worktree), milestone 2 wave 5.
- 2026-11-02: Exception (worker, before any code): the `Screen` union in web/src/lib/navigation.ts must gain the editor's kinds so it gets its own address (REQ-002 §2.1), and the file was not in scope. Leader's decision: option 1, web/src/lib/navigation.ts added to scope (within REQ-002 §2.1 and REQ-004 §2.3; no task in flight touches it).
- Wiki: must-read wiki/pages/server/template-editor-api.md — the check runs the save's own steps and answers marks or the refusal, but cannot see `unsaved-changes`, which only the save returns
- Wiki: must-read wiki/pages/web-ui/description.md — `save(text)` throws, the ErrorBox shows the refusal and the editor keeps the text; send the commit from the last read or save as `readAt`
- Wiki: must-read wiki/pages/web-ui/markdown.md — `MarkdownView` / `MarkdownFile` with `isMarkdownPath` give the `.md` Preview within ADR-018
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — a second `{#await}` on one promise needs `p.catch(() => null)`; ComposeScreen moves its parts to `lib/compose/` to stay under 200 lines
- Wiki: read wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/screens/addresses.md, wiki/pages/web-ui/compose.md
- Wiki: saved ~10 min (wiki/pages/web-ui/screens/addresses.md, which lists navigation.ts with the routing files and showed the scope gap at once)
- 2026-11-02: submitted 8c9fc72 (build, lint, test, check-wiki ok; Vitest 306). Worker's own worktree: .claude/worktrees/tsk-085. Not checked in Chrome (400 px, dark, keyboard only): the tester's full tier.
- Wiki: must-read wiki/pages/server/template-editor-api.md — the check runs the save's own steps and answers marks or the refusal, but cannot see `unsaved-changes`, which only the save returns
- Wiki: must-read wiki/pages/web-ui/description.md — a save throws its refusal, the ErrorBox shows it and the editor keeps the text; `DescriptionEditor` keeps line endings and lets Tab leave
- Wiki: must-read wiki/pages/web-ui/markdown.md — `isMarkdownPath` plus `MarkdownView`, with `setMarkdownHeading` per component so a Preview's `#` sits one level below its card heading
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — a screen's actions sit in its PageHeader; the 200-line limit is met by moving parts into `lib/<area>/`
- Wiki: read wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/screens/addresses.md, wiki/pages/web-ui/compose.md, wiki/pages/web-ui/screens/shortcuts.md, wiki/pages/web-ui/checks/ui-testing.md, wiki/pages/core/library/writes/authoring.md, wiki/pages/development/web-gotchas.md, wiki/pages/development/working-in-worktrees.md
- Wiki: created wiki/pages/web-ui/template-editor.md
- Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/screens/addresses.md, wiki/pages/web-ui/screens/screens-0-2.md
- Wiki: missing — Svelte 5's `ownership_invalid_mutation` together with Biome's ban on function bindings (now recorded in template-editor.md, Gotchas; it may belong in development/web-gotchas.md, which is outside this scope)
- Wiki: saved ~15 min (wiki/pages/server/template-editor-api.md, wiki/pages/web-ui/description.md) | cost ~10 min (which stub templates have which entries, and the Svelte prop-ownership warning)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: CHANGES REQUESTED (1 blocking: the content of a file whose fragment sits outside `<name>/` cannot be edited, which breaks AC 2 for hand-made templates, the owner's own `leader` and `worker-reviewer` among them; non-blocking: Edit in the Entries card header, stale marks while a check is refused, two long doc lines).
- Wiki: must-read wiki/pages/server/template-editor-api.md — the check runs the save's own steps, so its answer's entries come back in request order and positional mark matching is sound; `ownPath` is absent for a fragment kept elsewhere
- Wiki: must-read wiki/pages/web-ui/description.md — a save throws its refusal, the ErrorBox shows it and the editor keeps the text (checked in the stale and bad-name tests)
- Wiki: must-read wiki/pages/web-ui/markdown.md — `setMarkdownHeading` sets a Preview's `#` level per component; the editor sets 4 under the description card's h3 and 5 under a file's h4
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — "its actions sit in the header", which finding 2 is about
- Wiki: also used records/design/architecture-management/ADR-019-authoring-templates.md, wiki/pages/core/library/writes/authoring.md, records/discover/business-analysis/REQ-004-create-and-edit-templates.md, .claude/rules/clean-code.md
- Wiki: missing — what the editor does with a hand-made template's fragment outside `<name>/` (only ADR-019 §1 says it; the API page says only how it is sent back unchanged)
- Wiki: cost ~10 min (where the owner's hand-made templates keep their fragments, checked in the real library)
- 2026-11-02: Leader's reading of ADR-019 §1 ("Hand-made templates that keep fragments elsewhere stay readable and editable. An edit leaves their files where they are"): the content of such a file is editable; the original file outside `<name>/` stays where it is. Finding 2: the card placement stands unless the owner asks otherwise (asked 2026-11-02). Back to the worker, review round 2/3.
- 2026-11-02: resubmitted 72bbd42 (review round 2/3; build, lint, test, check-wiki ok; Vitest 307). Scope extended by the Leader: wiki/pages/server/template-editor-api.md (the line the review marked [wiki: caused]).
- Wiki: must-read wiki/pages/server/template-editor-api.md — `ownPath` is null for a fragment kept outside `<name>/`; I corrected this page's line that said the page always sends such a file back as `kept`
- Wiki: must-read wiki/pages/web-ui/description.md — a refused save keeps the editor's text (unchanged by this round)
- Wiki: must-read wiki/pages/web-ui/markdown.md — Preview through `MarkdownView` (unchanged by this round)
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — header actions; Edit template stays in the Entries card for now (finding 2)
- Wiki: also used wiki/pages/core/library/writes/authoring.md — removals are only files under `<name>/`, so the original outside stays
- Wiki: updated wiki/pages/server/template-editor-api.md (the line the reviewer marked [wiki: caused]), wiki/pages/web-ui/template-editor.md
- Wiki: cost ~5 min (the 600-word limit after adding the new fact)
- 2026-11-02: to reviewer, review round 2/3.
- 2026-11-02: review round 2/3: PASS on 72bbd42 (open, non-blocking: Edit in the Entries card, pending the owner; stale marks while a check refuses).
- Wiki: must-read wiki/pages/server/template-editor-api.md — `ownPath` is null for a fragment kept elsewhere; the page now sends it as `kept` while unchanged and `written` below `<name>/` once changed (the corrected line)
- Wiki: must-read wiki/pages/web-ui/description.md — a refused save keeps the editor's text; the stale-save test still checks this
- Wiki: must-read wiki/pages/web-ui/markdown.md — Preview only through `MarkdownView`; this round did not touch it
- Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — "its actions sit in the header": finding 2, pending the owner
- Wiki: also used records/design/architecture-management/ADR-019-authoring-templates.md (§1 and §3), wiki/pages/core/library/writes/authoring.md (removals only under `<name>/`)
- Wiki: saved ~5 min (ADR-019 §1, read in round 1)
- 2026-11-05: owner on the placement: "Keep on Entries card". Settled.
