---
covers: [crates/core/src/merge/**, crates/core/src/handler.rs, crates/core/src/resolve/markers.rs]
reviewed: 2026-10-12
---
# Conflict markers

Every handler's `merge` falls back to the line-based 3-way merge of `diffy` 0.4.2 (ADR-009) and writes a conflict
diff3 style (`../history/plans/update-plan.md`). `ctxm resolve` refuses a file while a marker is left
(`../history/resolve.md`).

## Shape
```
<<<<<<< ours
b
||||||| original
c
=======
d
>>>>>>> theirs
```
- `<<<<<<< ours` always starts a line.
- `diffy` appends `||||||| original`, `=======` and `>>>>>>> theirs` straight after the previous side's text. When
  that side's last line has no final newline the marker shares its line: `diffy::merge("a\nc", "a\nb", "a\nd")` gives
  `"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`.
- The user's text is then not a clean line any more, and a plain file or a Markdown section reads wrong around it.
  This is a known defect, corrected by TSK-041: the goal is every marker on its own line with each side's bytes
  unchanged.

## What detection relies on
`resolve` finds `<<<<<<< ours` as a whole line and the other two markers as a line **ending** with them. `=======`
is never searched for: a whole line of it is also a Markdown setext underline.

## Probing
Matrix: ours, base and theirs, each with and without a final newline, for every handler (`text-and-whole-file.md`,
`toml.md`, `markdown/update.md`). Check the bytes of each side around the markers, and CRLF files and a BOM
(`handler-pitfalls.md`).
