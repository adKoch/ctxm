---
id: TSK-087
title: "Web UI: ask before dropping unsaved changes"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-087-unsaved-warning
depends_on: [TSK-086]
scope: [web/src/lib/navigation.ts, web/src/App.svelte, web/src/lib/unsaved/**, web/src/views/ComposeScreen.svelte, web/src/lib/compose/**, web/src/lib/description/**, web/src/views/TemplateScreen.svelte, web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/tests/unsaved*.test.ts, web/tests/compose*.test.ts, web/tests/description*.test.ts, web/tests/template-editor*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**, wiki/pages/development/web-gotchas.md]
wiki:
  - wiki/pages/web-ui/screens/structure.md   # navigation.ts and how a screen is chosen
  - wiki/pages/web-ui/compose.md   # Compose's unsaved name, sources and description
  - wiki/pages/web-ui/compose-moving.md   # a drag in progress and its listeners when the screen is left
  - wiki/pages/web-ui/description.md   # Edit and the description's unsaved text
  - wiki/pages/web-ui/screens/shell.md   # sidebar and breadcrumb links
  - wiki/pages/web-ui/contract.md   # CSP: no inline script
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub
  - wiki/pages/development/web-gotchas.md   # Svelte and Biome traps
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/web-ui/template-editor/README.md   # closest model for the third screen: the editor's parts and its draft
- wiki/pages/web-ui/template-editor/sending.md   # Save and how the screen leaves (replaces itself after save)
- wiki/pages/web-ui/screens/addresses.md   # addresses, history entries and popstate: what must keep their shape
- wiki/pages/web-ui/checks/ui-testing.md   # history, reloadApp and goBack in happy-dom

### [worker, reviewer]
- wiki/pages/web-ui/screens/shortcuts.md   # a shortcut must also ask; keys never fire while typing

### [tester]
- wiki/pages/web-ui/checks/browser-check.md   # Chrome on a packaged ctxm serve: back, reload, closing the tab

## Goal
Leaving Compose, a description editor or the template editor with unsaved changes asks before they are dropped,
whether I leave by the sidebar, the breadcrumb, a shortcut, the browser's back button, a reload or closing the tab
(REQ-004 §2.4).

## Acceptance criteria
```gherkin
Scenario: leaving with unsaved changes asks
  Given unsaved changes in Compose, a description editor or the template editor
  When I go elsewhere by the sidebar, the breadcrumb, a shortcut or the browser's back button
  Then I am asked first, and choosing to stay keeps me there with my changes

Scenario: reload or closing the tab warns
  Given unsaved changes
  When I reload or close the tab
  Then the browser asks before leaving

Scenario: no question without changes
  Given no changes, or changes just saved or cancelled
  When I leave
  Then nothing asks, and back, forward and reload work as before

Scenario: keyboard and checks
  Given keyboard only
  When the question shows
  Then it can be answered by keyboard, and scripts/check.sh passes
```

## Constraints
- REQ-002 §3 (addresses, back/forward, CSP: no inline script). Addresses and history entries keep their shape.

## Out of scope
- Saving drafts across reloads.

## Testing notes
- Vitest on the stub (history and popstate); Chrome on a packaged `ctxm serve` for back, reload and closing.

## Release notes
- The web UI asks before you leave a screen with unsaved changes.

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: librarian recheck after TSK-085 merged: Must read now leads with wiki/pages/web-ui/template-editor.md; screens/structure.md moved to `wiki:` (4-page limit). Scope covers the editor's files.
- 2026-11-02: librarian batch 53c0454 repointed Must read to wiki/pages/web-ui/template-editor/ (README, sending). Dispatched to worker (worktree), milestone 2 wave 7, beside TSK-096 (web/stub, web/tests/helpers.ts, client tests). web/src/lib/template-editor/variables.ts is left for TSK-097 after this task.
- 2026-11-04: resumed twice after session ends. Submitted c9df281 (build, lint, test, check-wiki ok; Vitest 33 files, 319 tests). Scope extended by the Leader: wiki/pages/development/web-gotchas.md (two gotchas). App.svelte 213 lines with a marked exception; split proposed.
- Wiki: must-read wiki/pages/web-ui/template-editor/README.md — TemplateForm owns the draft's form and Save, so its unsaved state is decided there
- Wiki: must-read wiki/pages/web-ui/template-editor/sending.md — after a save the screen `replace`s itself with the template's screen, so `replace` must not ask
- Wiki: must-read wiki/pages/web-ui/screens/addresses.md — each history entry keeps only its screen (`entryFor`), so Stay after Back pushes that same entry and adds no field
- Wiki: must-read wiki/pages/web-ui/checks/ui-testing.md — `goBack()` fires popstate and settles; mountApp starts at `/` with no history entry
- Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — shortcuts go through the same `open`, and keys in fields or editors never fire, so the test presses on document.body
- Wiki: also used wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/compose-moving.md, wiki/pages/development/web-gotchas.md
- Wiki: updated wiki/pages/web-ui/screens/addresses.md (new section "Unsaved changes"), wiki/pages/web-ui/screens/structure.md (src/lib/unsaved/ row), wiki/pages/web-ui/compose-moving.md (mid-drag test answers the question), wiki/pages/development/web-gotchas.md (Biome does not see `{@attach}`; `bind:this` resets to null)
- Wiki: missing — no place for a new page: wiki/pages/web-ui/ and web-ui/screens/ both hold 10 items, so the unsaved-changes notes went into addresses.md (now 510 words)
- Wiki: saved ~10 min (screens/addresses.md, checks/ui-testing.md) | cost ~5 min (Biome's unused warning on an `{@attach}` function)
- Proposed: records/build/software-development-and-management/proposed/app-svelte-file-size.md
- 2026-11-04: to reviewer, review round 1/3.
- 2026-11-04: review round 1/3: PASS on c9df281 (non-blocking: shortcuts still act behind the question — `?`, Esc, `f`; no tests for Forward+Stay, Compose after store, editor opened and left unchanged; App.svelte 213 lines, marked exception, split proposed).
- Wiki: must-read wiki/pages/web-ui/template-editor/README.md — TemplateEditorScreen owns the draft and mounts TemplateForm only once it is read, so TemplateForm's `asRead` snapshot taken at setup is the read draft
- Wiki: must-read wiki/pages/web-ui/template-editor/sending.md — after a save the screen `replace`s itself, so Back skips the editor; this is why `replace` must not ask (checked by the test "asks nothing after the template is saved")
- Wiki: must-read wiki/pages/web-ui/screens/addresses.md — a history entry holds only its screen (`entryFor`); Stay's pushState keeps that shape
- Wiki: must-read wiki/pages/web-ui/checks/ui-testing.md — `goBack()` fires popstate and settles; `mountApp` starts at `/` with no history entry
- Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — `f` on a screen without a filter opens its section and then focuses the filter (source of suggestion 1)
- Wiki: read wiki/guidelines.md (600-word page limit; addresses.md is at 511), wiki/pages/development/web-gotchas.md
- Wiki: missing — how a reviewer runs a probe Vitest file without writing in web/ (saved in agents/reviewer/ad-hoc-vitest-probe.md)
- Wiki: cost ~5 min (running a probe Vitest outside web/tests: npx is not on the host PATH, and the stub needs ../docs)
