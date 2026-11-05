---
id: TSK-104
title: "Fix (DEF-005): the editor's \"Saving now would be refused\" line wraps a long name at 400 px"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-104-refusal-note-wraps
depends_on: [TSK-085]
scope: [web/src/lib/template-editor/**, web/tests/template-editor*.test.ts, docs/web-ui.md, wiki/pages/web-ui/template-editor/**, wiki/pages/web-ui/screens/wrapping.md]
wiki:
rounds: { review: 0/3, defect: 1/3 }
found_by:
  - final testing 0.4 (tester)
approved_by: within REQ-004 §4 (owner, 2026-11-01: "approved"; readable at 400 px), decided by the Leader 2026-11-05
---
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
