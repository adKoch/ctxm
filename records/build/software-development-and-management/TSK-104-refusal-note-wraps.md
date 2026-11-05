---
id: TSK-104
title: "Fix (DEF-005): the editor's \"Saving now would be refused\" line wraps a long name at 400 px"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-104-refusal-note-wraps
depends_on: [TSK-085]
scope: [web/src/lib/template-editor/**, web/src/lib/ErrorBox.svelte, web/tests/template-editor*.test.ts, web/tests/*error*.test.ts, docs/web-ui.md, wiki/pages/web-ui/template-editor/**, wiki/pages/web-ui/screens/wrapping.md]
wiki:
  - wiki/pages/web-ui/template-editor/checked.md   # its browser checks at 400 px and the gotchas met building it
  - wiki/pages/web-ui/template-editor/sending.md   # where the refusal text comes from (check and save)
  - wiki/pages/web-ui/screens/look.md   # building blocks, light and dark
  - wiki/pages/web-ui/checks/browser-drivers.md   # how the 400 px per-element check is driven
rounds: { review: 1/3, defect: 1/3 }
found_by:
  - final testing 0.4 (tester)
approved_by: within REQ-004 §4 (owner, 2026-11-01: "approved"; readable at 400 px), decided by the Leader 2026-11-05
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/wrapping.md   # the one rule for wrapping names (`Shown`'s `wrap`), which the fix must use
- wiki/pages/web-ui/template-editor/README.md   # the form's parts: the check's `role="status"` note vs a save's `ErrorBox`

## Goal
The template editor's note "Saving now would be refused: …" stays readable at 400 px however long the template or
variable name in it is: the text wraps inside the window and nothing is cut off (DEF-005; REQ-004 §4, REQ-002 §3).
Names wrap through the one rule the page has for them (wiki/pages/web-ui/screens/wrapping.md).

## Acceptance criteria
```gherkin
Scenario: a refusal with long names wraps at 400 px
  Given a new template named wide- followed by 70 L, and a variable named bad-name followed by 60 x
  When the editor shows "Saving now would be refused" at 400 px, in light and dark
  Then every line of the note lies inside the window and the whole text is readable

Scenario: other refusal texts in the editor wrap too
  Given a refused save shown in the ErrorBox with the same long names
  When it is shown at 400 px
  Then it wraps inside the window

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- REQ-002 §3 and REQ-004 §4. One wrapping rule for names.

## Out of scope
- What the refusal says.

## Testing notes
- Chrome at 400 px, light and dark (the tester's `m2-flow5.mjs` check "O: no sideways scroll 400").

## Release notes
- None (inside the 0.4 editor).

## Log
- 2026-11-05: written by the Leader from DEF-005 (final testing, verbatim in the defect record), defect round 1/3. Librarian references before dispatch.
- 2026-11-05: librarian batch 5dbb8ff set wiki: and Must read. Scope extended by the Leader (librarian gap): web/src/lib/ErrorBox.svelte and its tests (scenario 2; ErrorBox has no overflow-wrap, and it is shared, so a long name there wraps on every screen). Dispatched to worker (worktree), defect round 1/3.
- 2026-11-05: submitted e29e6b4 (build, lint, test, check-wiki ok; Vitest 36 files, 333 tests; the tester's m2-flow5.mjs passes "no sideways scroll 400" light and dark on this branch).
- Wiki: must-read wiki/pages/web-ui/screens/wrapping.md — names wrap through one place each (`Shown`'s `wrap`, PageHeader for titles); I added the error-message row in the same way
- Wiki: must-read wiki/pages/web-ui/template-editor/README.md — the check's refusal is a `role="status"` note and a save's is an `ErrorBox`; I kept that split and made both show the text through one snippet
- Wiki: read wiki/pages/web-ui/template-editor/checked.md, wiki/pages/development/web-gotchas.md (Biome entries)
- Wiki: updated wiki/pages/web-ui/screens/wrapping.md (error-message row, covers), wiki/pages/web-ui/template-editor/README.md (TemplateForm row), wiki/pages/web-ui/template-editor/checked.md (new test, Biome snippet gotcha)
- Wiki: missing Biome and Svelte snippets (parameters, exported snippets) in development/web-gotchas.md; written to checked.md instead, because web-gotchas.md is out of scope; the librarian may move it
- Wiki: cost ~10 min (finding a Biome suppression for snippet parameters; none works)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on e29e6b4 (notes: the error text wraps through ErrorBox's errorText, not `Shown`, with the same CSS; checked.md `reviewed:` not updated; Biome snippet gotchas belong in web-gotchas.md). Leader's decision: the ErrorBox row in wrapping.md is accepted — a server sentence is not a Label, and the page's own pattern (set once in a shared component, like PageHeader) holds.
- Wiki: must-read wiki/pages/web-ui/screens/wrapping.md — names wrap through one place each, set once and never per screen (`Shown`'s `wrap`, `PageHeader` for titles); I judged the new ErrorBox row against that pattern
- Wiki: must-read wiki/pages/web-ui/template-editor/README.md — the check's refusal is a `role="status"` note and a save's refusal is an `ErrorBox`; the fix keeps that split
- Wiki: also used wiki/guidelines.md (a rule line vs a description; the `reviewed:` front matter)
- Wiki: missing Svelte 5 snippets and Biome (exported snippets, snippet parameters) in development/web-gotchas.md
- Wiki: saved ~5 min (wrapping.md: the PageHeader precedent settled whether a second wrapping place is allowed)
- Dependency: none new
