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
Every marker is a whole line (TSK-041), for every handler; TOML's per-key block is built whole lines too.
Every marker ends in the file's line ending (TSK-048, ADR-006): the style of the first line break of ours, `\n` when
ours has none. A mixed file whose first break is `\n` keeps `\n` markers.

## The glued-marker trap of `diffy`
`diffy` appends `||||||| original`, `=======` and `>>>>>>> theirs` straight after the previous side's text, so a
side whose last line has no final newline shares its line with the marker: `diffy::merge("a\nc", "a\nb", "a\nd")`
gives `"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`. `diffy` exposes no hook for this.

`diffy` also ends every marker in `\n`. `merge::merge_lines` therefore re-runs a conflicting merge with every line
tagged by one of two private-use characters none of the three texts holds: `kept` before each `\n`, and `added`
plus `\n` after a last line without one. Lines compare equal exactly as before, so the hunks are the same. In the
output a line without a tag is a marker: its `\n` becomes the file's line ending. `kept` goes (the side's own break
stays, `\r` included); `added` before a marker becomes the file's line ending, and `added` ending the whole text (a
shared last line) is dropped, so `"a\nz"`-shaped files keep no final newline. Clean merges are untouched.
- The inserted line break is the file's line ending (`\r\n` in a CRLF file, `\n` after a lone `\r`).
- Each side's text is otherwise byte for byte its own; removing the markers leaves it plus at most that break.
- TOML's per-key block writes its key lines with `\n`; `toml/line_ending.rs` then turns every break into `\r\n` when
  ours holds one anywhere (`toml.md`), markers included.
- Markdown merges section by section, so the style is that of ours' section, not of the whole file: it differs
  only in a mixed file.

## What detection relies on
`resolve` finds `<<<<<<< ours` as a whole line and the other two markers as a line **ending** with them, so files
marked before TSK-041 are still seen. `=======` is never searched for: a whole line of it is also a Markdown setext
underline.

## Probing
Matrix: ours, base and theirs, each with and without a final newline, for every handler
(`crates/core/src/merge/tests/markers_on_own_lines.rs`, every row in LF and in CRLF, plus BOM rows). Check the bytes of each side around
the markers (`handler-pitfalls.md`). Vectors: `tests/vectors/*/update-*without-final-break*`, `*/update-crlf-*`, `text/update-*mixed-file*`.
When reviewing a merge change, check that existing vectors are only added to:
`git diff --name-status main...<ref> -- tests/vectors | grep -v ^A` should be empty.
