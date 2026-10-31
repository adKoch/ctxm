---
covers: [web/src/lib/line-endings.ts, web/src/lib/MergeEditor.svelte]
reviewed: 2026-10-31
---
# Line endings in an editor

Part of what the contract asks of the UI (`README.md`).

An editor whose text is sent back as content follows the core's rule (`../../core/formats/text-and-whole-file.md`):
untouched lines keep their ending; every other line break (typed, pasted, dropped, or taken from the template's side
by the merge view's arrow) is the file's style, the one of its first line break; a lone `\r` is a character. Marker
lines end in `\n` in files marked before TSK-048, in the file's style after it (`merge-view.md`).
`src/lib/line-endings.ts` says why CodeMirror alone cannot.
