---
covers: [web/src/lib/MergeEditor.svelte, web/src/lib/line-endings.ts, web/src/lib/inserted-lines.ts, web/src/views/ConflictScreen.svelte]
reviewed: 2026-10-13
---
# The merge view's result editor

`MergeEditor.svelte` (TSK-020, corrected in TSK-049): CodeMirror's merge view, the result editable on the left. Its
line-ending rule: `line-endings.md`.

## Undo
- The result has `history()` and `historyKeymap` from `@codemirror/commands` (TSK-049): Ctrl+Z, Ctrl+Y and
  Ctrl+Shift+Z (Cmd on a Mac), and the browser's own `historyUndo` input. A chunk taken with the arrow is a
  transaction like any edit (`userEvent: "revert"`), so it is undone the same way. The template's side has none.
- *Back to editing* after a review mounts a new editor from the edited text: its history starts empty.
- `line-endings.ts` forgets a kept line break (an LF line in a CRLF file, or the reverse) once its line is touched.
  The history restores the text only, so each change stores the line breaks it dropped through `invertedEffects`;
  their positions are in the text before the change, which is the text after its undo. Without it, an undone edit of
  an LF marker line in a CRLF file came back as CRLF.
  A change that drops state must map it: typing within `newGroupDelay` joins events, so the effect needs a `map`
  through the earlier changes. Test: several quick edits, then `while (undo(editor)) {}` and the same with `redo`
  (`web/tests/line-endings.test.ts`, "undo").

## Marker shapes
Files marked before TSK-048 have marker lines ending in `\n` also in a CRLF file; from TSK-048 on they end in the file's
line break (`../../core/formats/line-merge/conflict-markers.md`). The editor splits on `\n` and drops a `\r` before it,
so both show one marker per line; an untouched LF marker line keeps its LF, a CRLF one is an ordinary line.

## Multi-line text inserted by the browser
`inserted-lines.ts` takes an `insertText` input holding a line break itself: it cancels the browser's edit and
inserts the text at the page's selection as one change (`\r\n` read as one break, as for a paste). Single-line text
and composition input stay with CodeMirror.

Why: CodeMirror reads the browser's edits back from the page. When `Input.insertText` followed a select-all
before CodeMirror had read the new selection, the read-back went wrong (TSK-049, headless Chrome, CodeMirror
`view` 6.43.14):
- the app, `INSERT=1 REPEAT=10`: an extra empty line after the first line in 20 of 30 (LF and CRLF files);
  with 200 ms between the selection and the insertion, 12 of 12 clean;
- a plain `EditorView` and a plain `MergeView` without ctxm's extensions, same text: the insertion was lost
  (the document unchanged) in 8 of 15 and 5 of 15; with the 200 ms gap, 16 of 16 clean;
- with the handler: the app 30 of 30 and a merge view 15 of 15 clean without the gap; a synthetic paste and the real
  clipboard 15 of 15 each, as before.

The cause is CodeMirror's read-back, not ctxm's line endings; the handler avoids it.

## Styles
A parent can override a child component's scoped style: `h2 :global(.shown)` (0,2,1) beats `.shown.svelte-x` (0,2,0),
which is how `PageHeader` changes `Shown.svelte`'s `white-space: pre` in a title.

## Long paths
The conflict screen's heading wraps a path anywhere (`pre-wrap`, every space kept), so a project path longer than
the page is wide does not widen it. Since TSK-062 `PageHeader` does it for every title; the screen sets nothing
(`../screens/look/README.md`, Where a name wraps).
