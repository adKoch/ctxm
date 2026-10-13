---
id: TSK-nnn
title: Undo in the merge view's result editor
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-020]
scope: [web/src/lib/MergeEditor.svelte, web/src/lib/editor.ts, web/tests/**, wiki/pages/web-ui/**]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-020 reviewer]
approved_by:
---
## Must read

## Goal
The merge view's result editor has no undo history, so Ctrl+Z does not undo an edit made by mistake or a chunk taken
with the arrow; only leaving the screen brings back the file on disk (TSK-020 review round 3, suggestion 1). The
outcome wanted: the user can undo and redo edits in the result editor, and the resolution sent is still the file's
bytes with only the user's edits.

## Acceptance criteria
```gherkin
Scenario: an edit or a taken chunk can be undone
  Given a conflicted file open in the merge view
  When the user edits it or takes a chunk with the arrow, then undoes
  Then the result editor shows the text before that change, and a resolution reviewed afterwards carries the file's own
    line endings for every untouched line
```

## Testing notes
Component tests against the stub, with a CRLF file.
